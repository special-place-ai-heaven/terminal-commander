// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright 2026 The Terminal Commander Authors

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{BufRead as _, Read as _};
use std::path::Path;
use std::sync::Arc;

use terminal_commander_store::AuditEntry;

use super::common::{
    require_regular_file, resolve_and_authorize_file, resolve_and_authorize_file_write,
};
use crate::audit::AuditSink;
use crate::ipc::protocol::{
    DEFAULT_FILE_LIST_ENTRIES, DEFAULT_FILE_READ_BYTES, DEFAULT_FILE_READ_LINES,
    DEFAULT_FILE_SEARCH_MATCHES, DEFAULT_FILE_SEARCH_SNIPPET_BYTES, DirEntry, DirEntryKind,
    FileLine, FileListDirParams, FileListDirResponse, FileReadWindowParams, FileReadWindowResponse,
    FileSearchMatch, FileSearchParams, FileSearchResponse, FileWatchListEntry,
    FileWatchListResponse, FileWatchStartParams, FileWatchStartResponse, FileWatchStopParams,
    FileWatchStopResponse, FileWriteParams, FileWriteResponse, IpcError, IpcErrorCode, IpcResponse,
    MAX_COMMAND_INLINE_RULES, MAX_FILE_LIST_ENTRIES, MAX_FILE_READ_BYTES, MAX_FILE_READ_LINES,
    MAX_FILE_SEARCH_ENTRIES, MAX_FILE_SEARCH_MATCHES, MAX_FILE_SEARCH_SCAN_BYTES,
    MAX_FILE_SEARCH_SNIPPET_BYTES, MAX_FILE_WRITE_BYTES,
};
use crate::state::DaemonState;

/// Emit a dedicated `file_write` domain audit row through the persistent
/// audit sink (constitution V). This is SEPARATE from the dispatch-level
/// `ipc_file_write` row: the domain row is emitted by the handler itself so
/// it can land BEFORE the write (the `allow` row precedes any filesystem
/// mutation) and so a denied write is recorded under the `file_write` action,
/// mirroring `WatchRuntime`'s `file_watch_start` audit pattern.
fn emit_file_write_audit(
    state: &Arc<DaemonState>,
    subject: &str,
    decision: &str,
    reason: Option<String>,
    bytes: Option<u64>,
    append: bool,
) {
    let mut entry = AuditEntry::new("file_write", subject, decision)
        .with_actor("file_runtime")
        .with_profile(format!("{:?}", state.policy.profile));
    if let Some(r) = reason {
        entry = entry.with_reason(r);
    }
    // Metadata JSON: `bytes_written` when known (the allow row) plus `append`
    // when this is an append-mode write (US6/FR-022). A full-write row with
    // `append == false` serializes byte-identically to before.
    match (bytes, append) {
        (Some(b), true) => {
            entry = entry.with_metadata_json(format!(r#"{{"bytes_written":{b},"append":true}}"#));
        }
        (Some(b), false) => {
            entry = entry.with_metadata_json(format!(r#"{{"bytes_written":{b}}}"#));
        }
        (None, true) => {
            entry = entry.with_metadata_json(r#"{"append":true}"#.to_owned());
        }
        (None, false) => {}
    }
    let sink: Arc<dyn AuditSink> = Arc::clone(&state.audit) as Arc<dyn AuditSink>;
    let _ = sink.emit(&entry);
}

pub(in crate::ipc::server) fn handle_file_read_window(
    state: &Arc<DaemonState>,
    params: &FileReadWindowParams,
) -> Result<IpcResponse, IpcError> {
    use std::io::{BufRead, BufReader};

    // Resolve to a canonical, policy-authorized path (absolute-only +
    // symlink-safe default-deny), then open THAT exact path so a symlink
    // to a denied target cannot slip through between check and open.
    let resolved = resolve_and_authorize_file(state, &params.path, false)?;
    let meta = require_regular_file(&resolved)?;
    let file_bytes = meta.len();

    let start_line = params.start_line.unwrap_or(1).max(1);
    let max_lines = params
        .max_lines
        .unwrap_or(DEFAULT_FILE_READ_LINES)
        .min(MAX_FILE_READ_LINES);
    let max_bytes = params
        .max_bytes
        .unwrap_or(DEFAULT_FILE_READ_BYTES)
        .min(MAX_FILE_READ_BYTES)
        .min(state.config.limits.file_window_bytes);

    let f = std::fs::File::open(&resolved)
        .map_err(|e| IpcError::new(IpcErrorCode::Internal, format!("open: {e}")))?;
    let mut reader = BufReader::new(f);
    let mut byte_offset: u64 = 0;
    let mut line_no: u64 = 0;
    let mut out_lines: Vec<FileLine> = Vec::new();
    let mut total_bytes: usize = 0;
    let mut truncated = false;
    let mut buf = String::new();
    let next_byte_offset: u64;

    loop {
        buf.clear();
        let read = reader.read_line(&mut buf).map_err(|e| {
            if matches!(e.kind(), std::io::ErrorKind::InvalidData) {
                IpcError::new(
                    IpcErrorCode::FileBinary,
                    format!("'{}' contains non-UTF-8 bytes", params.path.display()),
                )
            } else {
                IpcError::new(IpcErrorCode::Internal, format!("read_line: {e}"))
            }
        })?;
        if read == 0 {
            next_byte_offset = byte_offset;
            break;
        }
        line_no = line_no.saturating_add(1);
        let line_start = byte_offset;
        byte_offset = byte_offset.saturating_add(read as u64);
        if line_no < start_line {
            continue;
        }
        let trimmed = buf.trim_end_matches('\n').trim_end_matches('\r').to_owned();
        let line_size = trimmed.len();
        if total_bytes.saturating_add(line_size) > max_bytes {
            truncated = true;
            next_byte_offset = line_start;
            break;
        }
        total_bytes = total_bytes.saturating_add(line_size);
        out_lines.push(FileLine {
            line: line_no,
            byte_offset: line_start,
            text: trimmed,
        });
        if u32::try_from(out_lines.len()).unwrap_or(u32::MAX) >= max_lines {
            truncated = true;
            next_byte_offset = byte_offset;
            break;
        }
    }

    Ok(IpcResponse::FileReadWindow(FileReadWindowResponse {
        path: params.path.clone(),
        lines: out_lines,
        file_bytes,
        truncated,
        next_byte_offset,
    }))
}

/// Build a bounded snippet that CONTAINS the match at byte offset `col`
/// within `line`.
///
/// The window is centered on the match rather than always taken from column 0
/// (F12): a match sitting past `max_snippet` bytes into a long line must still
/// appear in the returned snippet. We aim to start roughly `max_snippet / 2`
/// before `col`, then clamp so the window never starts before 0 nor runs past
/// the end of the line; when the match is near the end the window slides left
/// so it still fills `max_snippet` bytes. Both window edges are snapped DOWN to
/// UTF-8 char boundaries so the slice can never split a multi-byte character.
///
/// Invariant: `start <= col` always holds for this formula, so the BEGINNING of
/// the match is always visible -- even when the matched term is itself longer
/// than `max_snippet` (a huge query), in which case only the head of the match
/// fits, which is the best we can do without growing the snippet budget.
fn center_snippet(line: &str, col: usize, max_snippet: usize) -> String {
    if line.len() <= max_snippet {
        return line.to_owned();
    }
    // Center the window on the match, then clamp into [0, line.len()] while
    // keeping it `max_snippet` wide. `start <= col` is preserved: the left edge
    // is at most `col`, so the match start is never clipped off.
    let half = max_snippet / 2;
    let centered_start = col.saturating_sub(half);
    let mut end = (centered_start + max_snippet).min(line.len());
    let mut start = end.saturating_sub(max_snippet);

    // Snap BOTH edges DOWN to char boundaries so we never slice through a
    // multi-byte char. Walking down keeps `start <= col` (col is a boundary)
    // and can only shrink the window.
    while start > 0 && !line.is_char_boundary(start) {
        start -= 1;
    }
    while end > start && !line.is_char_boundary(end) {
        end -= 1;
    }
    // Defensive: boundary walking can only move `end` toward `start`, so this
    // clamp is belt-and-suspenders, never a real slice-order violation.
    if end < start {
        end = start;
    }
    line[start..end].to_owned()
}

struct SearchNeedle<'a> {
    query: &'a str,
    lower: String,
    case_insensitive: bool,
    max_snippet: usize,
}

/// A failed scan and the bytes the scanner consumed before it failed. The
/// directory walk charges only `bytes_read` to the scan budget (RG-T2), never
/// the whole file size.
struct ScanFailure {
    error: IpcError,
    bytes_read: u64,
}

#[derive(Clone, Copy)]
struct SearchBudget {
    max_matches: u32,
    max_bytes: u64,
}

fn search_regular_file(
    path: &Path,
    needle: &SearchNeedle<'_>,
    budget: SearchBudget,
    include_match_path: bool,
) -> Result<(Vec<FileSearchMatch>, u64, bool), ScanFailure> {
    let unread = |error: IpcError| ScanFailure {
        error,
        bytes_read: 0,
    };
    let file = std::fs::File::open(path)
        .map_err(|e| unread(IpcError::new(IpcErrorCode::Internal, format!("open: {e}"))))?;
    let file_bytes = file
        .metadata()
        .map_err(|e| {
            unread(IpcError::new(
                IpcErrorCode::Internal,
                format!("metadata: {e}"),
            ))
        })?
        .len();
    let mut reader = std::io::BufReader::new(file).take(budget.max_bytes);
    let mut matches = Vec::new();
    let mut bytes_scanned = 0_u64;
    let mut line_no = 0_u64;
    let mut buf = Vec::new();

    loop {
        buf.clear();
        let read = reader
            .read_until(b'\n', &mut buf)
            .map_err(|e| ScanFailure {
                error: IpcError::new(IpcErrorCode::Internal, format!("read_line: {e}")),
                bytes_read: bytes_scanned,
            })?;
        if read == 0 {
            break;
        }
        line_no = line_no.saturating_add(1);
        let line_start = bytes_scanned;
        bytes_scanned = bytes_scanned.saturating_add(read as u64);

        while matches!(buf.last(), Some(b'\n' | b'\r')) {
            buf.pop();
        }
        let line = match std::str::from_utf8(&buf) {
            Ok(line) => line,
            // A byte cap can split the last UTF-8 scalar. Preserve the valid
            // prefix and report truncation rather than misclassifying the file
            // as binary. Any interior invalid byte remains a typed binary skip.
            Err(error) if file_bytes > bytes_scanned && error.error_len().is_none() => {
                std::str::from_utf8(&buf[..error.valid_up_to()]).unwrap_or_default()
            }
            Err(_) => {
                return Err(ScanFailure {
                    error: IpcError::new(
                        IpcErrorCode::FileBinary,
                        format!("'{}' contains non-UTF-8 bytes", path.display()),
                    ),
                    bytes_read: bytes_scanned,
                });
            }
        };
        let pos = if needle.case_insensitive {
            line.to_ascii_lowercase().find(&needle.lower)
        } else {
            line.find(needle.query)
        };
        if let Some(col) = pos {
            matches.push(FileSearchMatch {
                path: include_match_path.then(|| path.to_path_buf()),
                line: line_no,
                byte_offset: line_start.saturating_add(col as u64),
                snippet: center_snippet(line, col, needle.max_snippet),
            });
            if u32::try_from(matches.len()).unwrap_or(u32::MAX) >= budget.max_matches {
                return Ok((matches, bytes_scanned, true));
            }
        }
    }

    Ok((matches, bytes_scanned, file_bytes > bytes_scanned))
}

fn is_version_control_metadata_dir(path: &Path) -> bool {
    path.file_name().is_some_and(|name| {
        name == std::ffi::OsStr::new(".git")
            || name == std::ffi::OsStr::new(".hg")
            || name == std::ffi::OsStr::new(".svn")
    })
}

/// Build and dependency directory names `file_search` does not descend into
/// (RG-T1), unless git tracks something inside them or the caller's own path
/// is inside one. The requested root itself is never pruned.
const PRUNE_CANDIDATE_DIRS: [&str; 8] = [
    "node_modules",
    "target",
    "dist",
    "build",
    ".venv",
    "__pycache__",
    ".next",
    "vendor",
];

/// Upper bound on a git index read to decide pruning. A larger index is
/// treated as unknown, which disables pruning for that work tree.
const MAX_GIT_INDEX_BYTES: u64 = 64 * 1024 * 1024;

fn is_prune_candidate(name: &std::ffi::OsStr) -> bool {
    PRUNE_CANDIDATE_DIRS
        .iter()
        .any(|candidate| name == std::ffi::OsStr::new(candidate))
}

fn is_prune_candidate_ignore_case(name: &str) -> bool {
    PRUNE_CANDIDATE_DIRS
        .iter()
        .any(|candidate| name.eq_ignore_ascii_case(candidate))
}

fn has_git_entry(dir: &Path) -> bool {
    std::fs::symlink_metadata(dir.join(".git")).is_ok()
}

/// `true` when the search root, or an ancestor up to its git work tree root,
/// is itself a build/vendor directory: the caller deliberately searches inside
/// dependencies, so nothing below it is pruned.
fn root_is_inside_prune_candidate(root: &Path) -> bool {
    for dir in root.ancestors() {
        if dir
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(is_prune_candidate_ignore_case)
        {
            return true;
        }
        if has_git_entry(dir) {
            return false;
        }
    }
    false
}

/// ASCII-lowercased, '/'-joined form of a path relative to a work tree.
/// `None` for anything that cannot be compared with a git index path.
fn relative_index_key(relative: &Path) -> Option<String> {
    let mut key = String::new();
    for component in relative.components() {
        let std::path::Component::Normal(part) = component else {
            return None;
        };
        if !key.is_empty() {
            key.push('/');
        }
        key.push_str(&part.to_str()?.to_ascii_lowercase());
    }
    (!key.is_empty()).then_some(key)
}

/// Opens a regular file for reading, or `None`. A FIFO, socket or device is
/// rejected before `open`; on Unix the open uses `O_NONBLOCK | O_NOFOLLOW`
/// and the opened handle is re-checked, so a path swapped to a FIFO or a
/// symlink between the check and the open can neither block nor be read.
fn open_regular_nonblocking(path: &Path) -> Option<std::fs::File> {
    let before = std::fs::symlink_metadata(path).ok()?;
    if is_link_or_reparse_point(&before) || !before.file_type().is_file() {
        return None;
    }
    #[cfg(unix)]
    let file = {
        use std::os::unix::fs::OpenOptionsExt as _;
        std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(path)
    };
    #[cfg(not(unix))]
    let file = std::fs::File::open(path);
    let file = file.ok()?;
    file.metadata().ok()?.file_type().is_file().then_some(file)
}

fn read_bounded(path: &Path, max_bytes: u64) -> Option<Vec<u8>> {
    let file = open_regular_nonblocking(path)?;
    if file.metadata().ok()?.len() > max_bytes {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .ok()?;
    (u64::try_from(bytes.len()).ok()? <= max_bytes).then_some(bytes)
}

/// Tracked build/vendor directory keys of the git work tree `worktree`, or
/// `None` when that cannot be known (no readable index, policy denial, split
/// index, parse failure). `None` disables pruning in that tree. Every file
/// read here goes through `resolve_and_authorize_file`; no git process runs.
fn load_tracked_candidate_dirs(
    state: &Arc<DaemonState>,
    worktree: &Path,
) -> Option<HashSet<String>> {
    let dot_git = worktree.join(".git");
    let metadata = std::fs::symlink_metadata(&dot_git).ok()?;
    let index_path = if metadata.is_dir() {
        dot_git.join("index")
    } else if metadata.is_file() {
        // Linked worktree or submodule: `.git` is a `gitdir: <path>` pointer.
        let pointer = resolve_and_authorize_file(state, &dot_git, false).ok()?;
        let text = read_bounded(&pointer, 4096)?;
        let gitdir = std::str::from_utf8(&text)
            .ok()?
            .lines()
            .next()?
            .strip_prefix("gitdir:")?
            .trim();
        if gitdir.is_empty() {
            return None;
        }
        worktree.join(gitdir).join("index")
    } else {
        return None;
    };
    let index_path = resolve_and_authorize_file(state, &index_path, false).ok()?;
    parse_git_index_candidate_dirs(&read_bounded(&index_path, MAX_GIT_INDEX_BYTES)?)
}

/// Keys (ASCII-lowercased, '/'-joined) of every tracked path prefix whose last
/// component is a prune candidate. Tries SHA-1, then SHA-256 hash widths.
fn parse_git_index_candidate_dirs(bytes: &[u8]) -> Option<HashSet<String>> {
    let mut work = 0_usize;
    parse_git_index(bytes, 20, &mut work).or_else(|| parse_git_index(bytes, 32, &mut work))
}

fn be_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

/// Index v4 offset varint: 7 bits per byte, high bit = more, and each
/// continuation adds one before shifting. Returns (value, bytes used).
fn read_offset_varint(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut used = 0_usize;
    let mut byte = *bytes.first()?;
    let mut value = usize::from(byte & 0x7f);
    while byte & 0x80 != 0 {
        used += 1;
        byte = *bytes.get(used)?;
        value = value
            .checked_add(1)?
            .checked_mul(128)?
            .checked_add(usize::from(byte & 0x7f))?;
    }
    Some((value, used + 1))
}

/// Longest git index entry path accepted; longer paths make the index
/// unknown (no pruning), bounding per-entry work and key length.
const MAX_GIT_INDEX_PATH_BYTES: usize = 4096;
/// Caps on the tracked candidate-dir set kept from one index.
const MAX_TRACKED_CANDIDATE_KEYS: usize = 65_536;
const MAX_TRACKED_CANDIDATE_KEY_BYTES: usize = 8 * 1024 * 1024;
/// Cap on bytes examined while parsing one index (reconstructed path bytes
/// plus scanned suffix bytes, summed over entries and both hash widths).
const MAX_GIT_INDEX_PARSE_WORK: usize = 512 * 1024 * 1024;

#[derive(Default)]
struct TrackedCandidates {
    keys: HashSet<String>,
    key_bytes: usize,
}

/// Records every prefix of `path` ending in a candidate segment. Returns
/// `None` when a key cap would be exceeded.
fn record_candidate_prefixes(path: &str, out: &mut TrackedCandidates) -> Option<()> {
    let mut end = 0_usize;
    for segment in path.split('/') {
        let segment_end = end + segment.len();
        if !segment.is_empty() && is_prune_candidate_ignore_case(segment) {
            let key = path[..segment_end].to_ascii_lowercase();
            let key_len = key.len();
            if out.keys.insert(key) {
                // The set is discarded whenever a cap is exceeded (None), so
                // inserting before the cap check cannot leak a partial set.
                out.key_bytes = out.key_bytes.checked_add(key_len)?;
                if out.keys.len() > MAX_TRACKED_CANDIDATE_KEYS
                    || out.key_bytes > MAX_TRACKED_CANDIDATE_KEY_BYTES
                {
                    return None;
                }
            }
        }
        end = segment_end + 1;
    }
    Some(())
}

/// Strict parse of a git index (versions 2-4). Any inconsistency yields
/// `None` (unknown), never a partial set.
fn parse_git_index(bytes: &[u8], hash_len: usize, work: &mut usize) -> Option<HashSet<String>> {
    const STAT_BYTES: usize = 40;
    if bytes.get(..4)? != b"DIRC" {
        return None;
    }
    let version = be_u32(bytes, 4)?;
    if !(2..=4).contains(&version) {
        return None;
    }
    let count = be_u32(bytes, 8)?;
    let body_end = bytes.len().checked_sub(hash_len)?;
    let mut pos = 12_usize;
    let mut previous: Vec<u8> = Vec::new();
    let mut tracked = TrackedCandidates::default();
    for _ in 0..count {
        let start = pos;
        let flags_at = start.checked_add(STAT_BYTES + hash_len)?;
        let flags = u16::from_be_bytes(bytes.get(flags_at..flags_at + 2)?.try_into().ok()?);
        pos = flags_at + 2;
        if flags & 0x4000 != 0 {
            if version < 3 {
                return None;
            }
            pos += 2;
        }
        let rest = bytes.get(pos..body_end)?;
        if version == 4 {
            let (strip, used) = read_offset_varint(rest)?;
            let suffix = rest.get(used..)?;
            let nul = suffix.iter().position(|&b| b == 0)?;
            let keep = previous.len().checked_sub(strip)?;
            // Mutate the previous path in place: no per-entry copy of the
            // shared prefix beyond the truncation itself.
            *work = work.checked_add(used + nul)?;
            previous.truncate(keep);
            previous.extend_from_slice(&suffix[..nul]);
            pos += used + nul + 1;
        } else {
            let name_len = usize::from(flags & 0x0fff);
            let nul = if name_len < 0x0fff {
                (rest.get(name_len) == Some(&0)).then_some(name_len)?
            } else {
                rest.iter().position(|&b| b == 0)?
            };
            let unpadded = pos - start + nul;
            let end = start.checked_add((unpadded + 8) & !7)?;
            if end > body_end || bytes[start + unpadded..end].iter().any(|&b| b != 0) {
                return None;
            }
            pos = end;
            previous.clear();
            previous.extend_from_slice(&rest[..nul]);
        }
        if previous.is_empty() || previous.len() > MAX_GIT_INDEX_PATH_BYTES || previous.contains(&0)
        {
            return None;
        }
        *work = work.checked_add(previous.len())?;
        if *work > MAX_GIT_INDEX_PARSE_WORK {
            return None;
        }
        record_candidate_prefixes(std::str::from_utf8(&previous).ok()?, &mut tracked)?;
    }
    while pos < body_end {
        // A split index keeps entries in a shared index file: unknown.
        if bytes.get(pos..pos + 4)? == b"link" {
            return None;
        }
        let size = usize::try_from(be_u32(bytes, pos + 4)?).ok()?;
        pos = pos.checked_add(8)?.checked_add(size)?;
    }
    (pos == body_end).then_some(tracked.keys)
}

#[cfg(windows)]
const fn windows_attributes_mark_reparse_point(attributes: u32) -> bool {
    // FILE_ATTRIBUTE_REPARSE_POINT. Use the stable MetadataExt attribute
    // surface instead of following the entry to discover what it targets.
    attributes & 0x0400 != 0
}

fn is_link_or_reparse_point(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        metadata.file_type().is_symlink()
            || windows_attributes_mark_reparse_point(metadata.file_attributes())
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

struct DirectorySearch<'a> {
    state: &'a Arc<DaemonState>,
    needle: &'a SearchNeedle<'a>,
    max_matches: u32,
    matches: Vec<FileSearchMatch>,
    bytes_scanned: u64,
    files_scanned: u64,
    entries_visited: u64,
    entries_skipped: u64,
    truncated: bool,
    prune_enabled: bool,
    pruned_dirs: u64,
    /// Per-request cache: git work tree root -> tracked candidate dir keys,
    /// `None` when unknown (prune nothing there). Filled lazily.
    tracked_by_worktree: HashMap<std::path::PathBuf, Option<HashSet<String>>>,
}

impl<'a> DirectorySearch<'a> {
    fn new(
        state: &'a Arc<DaemonState>,
        needle: &'a SearchNeedle<'a>,
        max_matches: u32,
        prune_enabled: bool,
    ) -> Self {
        Self {
            state,
            needle,
            max_matches,
            matches: Vec::new(),
            bytes_scanned: 0,
            files_scanned: 0,
            entries_visited: 0,
            entries_skipped: 0,
            truncated: false,
            prune_enabled,
            pruned_dirs: 0,
            tracked_by_worktree: HashMap::new(),
        }
    }

    /// RG-T1: `true` when `dir` (a child of the walk, never the root) is a
    /// build/vendor directory holding nothing git tracks.
    fn should_prune(&mut self, dir: &Path) -> bool {
        if !self.prune_enabled {
            return false;
        }
        if !dir.file_name().is_some_and(is_prune_candidate) || has_git_entry(dir) {
            return false;
        }
        let Some(parent) = dir.parent() else {
            return false;
        };
        let Some(worktree) = parent.ancestors().find(|ancestor| has_git_entry(ancestor)) else {
            // Not inside any git work tree: nothing here can be tracked.
            return true;
        };
        let state = self.state;
        let tracked = self
            .tracked_by_worktree
            .entry(worktree.to_path_buf())
            .or_insert_with(|| load_tracked_candidate_dirs(state, worktree));
        let Some(tracked) = tracked else {
            return false;
        };
        let Some(key) = dir.strip_prefix(worktree).ok().and_then(relative_index_key) else {
            return false;
        };
        !tracked.contains(&key)
    }

    fn process_entry(
        &mut self,
        entry: &std::fs::DirEntry,
        child_dirs: &mut Vec<std::path::PathBuf>,
    ) -> bool {
        self.entries_visited = self.entries_visited.saturating_add(1);
        if self.entries_visited > MAX_FILE_SEARCH_ENTRIES {
            self.truncated = true;
            return true;
        }

        let entry_path = entry.path();
        let Ok(metadata) = std::fs::symlink_metadata(&entry_path) else {
            self.entries_skipped = self.entries_skipped.saturating_add(1);
            return false;
        };
        let file_type = metadata.file_type();
        if is_link_or_reparse_point(&metadata) {
            self.entries_skipped = self.entries_skipped.saturating_add(1);
        } else if file_type.is_dir() {
            if is_version_control_metadata_dir(&entry_path) {
                self.entries_skipped = self.entries_skipped.saturating_add(1);
            } else if self.should_prune(&entry_path) {
                self.pruned_dirs = self.pruned_dirs.saturating_add(1);
            } else {
                child_dirs.push(entry_path);
            }
        } else if file_type.is_file() {
            return self.process_file(&entry_path);
        } else {
            self.entries_skipped = self.entries_skipped.saturating_add(1);
        }
        false
    }

    fn process_file(&mut self, entry_path: &Path) -> bool {
        let remaining_matches = self
            .max_matches
            .saturating_sub(u32::try_from(self.matches.len()).unwrap_or(u32::MAX));
        let remaining_bytes = MAX_FILE_SEARCH_SCAN_BYTES.saturating_sub(self.bytes_scanned);
        if remaining_matches == 0 || remaining_bytes == 0 {
            self.truncated = true;
            return true;
        }
        let Ok(candidate) = resolve_and_authorize_file(self.state, entry_path, false) else {
            self.entries_skipped = self.entries_skipped.saturating_add(1);
            return false;
        };
        match search_regular_file(
            &candidate,
            self.needle,
            SearchBudget {
                max_matches: remaining_matches,
                max_bytes: remaining_bytes,
            },
            true,
        ) {
            Ok((mut file_matches, scanned, file_truncated)) => {
                self.files_scanned = self.files_scanned.saturating_add(1);
                self.bytes_scanned = self.bytes_scanned.saturating_add(scanned);
                self.matches.append(&mut file_matches);
                if file_truncated {
                    self.truncated = true;
                    return true;
                }
            }
            Err(failure) => {
                // RG-T2: charge only the bytes actually read before the
                // failure, not the whole file size.
                self.entries_skipped = self.entries_skipped.saturating_add(1);
                self.bytes_scanned = self
                    .bytes_scanned
                    .saturating_add(failure.bytes_read.min(remaining_bytes));
                if self.bytes_scanned >= MAX_FILE_SEARCH_SCAN_BYTES {
                    self.truncated = true;
                    return true;
                }
            }
        }
        false
    }

    fn finish(self, requested_path: std::path::PathBuf) -> FileSearchResponse {
        FileSearchResponse {
            path: requested_path,
            matches: self.matches,
            truncated: self.truncated,
            bytes_scanned: self.bytes_scanned,
            files_scanned: Some(self.files_scanned),
            entries_skipped: Some(self.entries_skipped),
            pruned_dirs: Some(self.pruned_dirs),
        }
    }
}

fn search_directory_tree(
    state: &Arc<DaemonState>,
    root: &Path,
    requested_path: std::path::PathBuf,
    needle: &SearchNeedle<'_>,
    max_matches: u32,
) -> Result<FileSearchResponse, IpcError> {
    let mut search = DirectorySearch::new(
        state,
        needle,
        max_matches,
        !root_is_inside_prune_candidate(root),
    );
    let mut pending = VecDeque::from([root.to_path_buf()]);
    'walk: while let Some(dir) = pending.pop_front() {
        let read_dir = match std::fs::read_dir(&dir) {
            Ok(read_dir) => read_dir,
            Err(error) if dir == root => {
                return Err(IpcError::new(
                    IpcErrorCode::Internal,
                    format!("read_dir '{}': {error}", dir.display()),
                ));
            }
            Err(_) => {
                search.entries_skipped = search.entries_skipped.saturating_add(1);
                continue;
            }
        };
        let mut entries = Vec::new();
        for entry in read_dir {
            if let Ok(entry) = entry {
                entries.push(entry);
            } else {
                search.entries_skipped = search.entries_skipped.saturating_add(1);
            }
        }
        entries.sort_by_key(std::fs::DirEntry::file_name);
        let mut child_dirs = Vec::new();
        for entry in entries {
            if search.process_entry(&entry, &mut child_dirs) {
                break 'walk;
            }
        }
        pending.extend(child_dirs);
    }
    Ok(search.finish(requested_path))
}

pub(in crate::ipc::server) fn handle_file_search(
    state: &Arc<DaemonState>,
    params: &FileSearchParams,
) -> Result<IpcResponse, IpcError> {
    if params.query.is_empty() {
        return Err(IpcError::new(
            IpcErrorCode::OversizedRequest,
            "query must be non-empty",
        ));
    }
    let resolved = resolve_and_authorize_file(state, &params.path, false)?;
    let max_matches = params
        .max_matches
        .unwrap_or(DEFAULT_FILE_SEARCH_MATCHES)
        .min(MAX_FILE_SEARCH_MATCHES);
    let max_snippet = params
        .max_snippet_bytes
        .unwrap_or(DEFAULT_FILE_SEARCH_SNIPPET_BYTES)
        .min(MAX_FILE_SEARCH_SNIPPET_BYTES);
    let case_insensitive = params.case_insensitive.unwrap_or(false);
    let needle = SearchNeedle {
        query: &params.query,
        lower: params.query.to_ascii_lowercase(),
        case_insensitive,
        max_snippet,
    };

    if !resolved.is_dir() {
        require_regular_file(&resolved)?;
        let (matches, bytes_scanned, truncated) = search_regular_file(
            &resolved,
            &needle,
            SearchBudget {
                max_matches,
                max_bytes: MAX_FILE_SEARCH_SCAN_BYTES,
            },
            false,
        )
        .map_err(|failure| failure.error)?;
        return Ok(IpcResponse::FileSearch(FileSearchResponse {
            path: params.path.clone(),
            matches,
            truncated,
            bytes_scanned,
            files_scanned: None,
            entries_skipped: None,
            pruned_dirs: None,
        }));
    }

    search_directory_tree(state, &resolved, params.path.clone(), &needle, max_matches)
        .map(IpcResponse::FileSearch)
}

/// Map a filesystem [`std::fs::FileType`] to the wire [`DirEntryKind`]. A
/// symlink is reported as `symlink` REGARDLESS of its target: the caller stat'd
/// with `symlink_metadata`, so the link is never followed.
fn dir_entry_kind(ft: std::fs::FileType) -> DirEntryKind {
    if ft.is_symlink() {
        DirEntryKind::Symlink
    } else if ft.is_dir() {
        DirEntryKind::Dir
    } else {
        DirEntryKind::File
    }
}

/// Convert a `SystemTime` to milliseconds since the Unix epoch. A time before
/// the epoch yields a negative value; an out-of-`i64`-range value yields `None`.
fn system_time_to_millis(t: std::time::SystemTime) -> Option<i64> {
    match t.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_millis()).ok(),
        Err(e) => i64::try_from(e.duration().as_millis()).ok().map(|v| -v),
    }
}

/// `file_list_dir` (US3 FR-020/021): bounded, single-level directory listing.
///
/// Uses the IDENTICAL read gate as `file_read_window`
/// (`resolve_and_authorize_file` -> absolute-only + canonicalize +
/// `PolicyAction::FileRead`), so a policy-denied path returns the SAME denial
/// shape (FR-021) by construction, and a relative path / missing directory
/// reuse the existing typed errors. The listing is single level: entries are
/// stat'd with `symlink_metadata` (a symlink/reparse point is reported by kind
/// and NEVER followed), sorted dirs-first then files/symlinks (each group
/// lexicographic by name), and capped with a truthful `total_entries` +
/// `truncated` flag (Constitution III). An entry that vanishes between
/// enumeration and stat is returned with partial metadata (or omitted when even
/// its readdir file-type is gone) -- never a whole-listing error. The dispatch
/// layer emits the `ipc_file_list_dir` audit row (consistent with read/search).
pub(in crate::ipc::server) fn handle_file_list_dir(
    state: &Arc<DaemonState>,
    params: &FileListDirParams,
) -> Result<IpcResponse, IpcError> {
    // Same read gate as file_read_window: absolute-only, canonicalize (resolving
    // symlinks), then PolicyAction::FileRead on the canonical target. A denied
    // path yields the identical PathDenied shape file_read produces (FR-021).
    let resolved = resolve_and_authorize_file(state, std::path::Path::new(&params.path), false)?;

    // The target must be a directory. A regular-file (or special-file) target
    // teaches the `read` action rather than returning an odd/empty listing.
    if !resolved.is_dir() {
        return Err(IpcError::new(
            IpcErrorCode::FileNotFound,
            format!(
                "'{}' is not a directory; use the files `read` action (file_read_window) \
                 to read a file",
                resolved.display()
            ),
        ));
    }

    // Clamp the entry cap into [1, MAX_FILE_LIST_ENTRIES]; omitted = default.
    let cap = params
        .max_entries
        .map_or(DEFAULT_FILE_LIST_ENTRIES, |n| (n as usize).max(1))
        .min(MAX_FILE_LIST_ENTRIES);

    let rd = std::fs::read_dir(&resolved).map_err(|e| {
        IpcError::new(
            IpcErrorCode::Internal,
            format!("read_dir '{}': {e}", resolved.display()),
        )
    })?;

    let mut collected: Vec<DirEntry> = Vec::new();
    for ent in rd {
        // A per-entry readdir error (rare) is skipped, not a whole-listing fault.
        let Ok(ent) = ent else { continue };
        let name = ent.file_name().to_string_lossy().into_owned();
        // `symlink_metadata`: NEVER follow symlinks / reparse points.
        if let Ok(meta) = std::fs::symlink_metadata(ent.path()) {
            let kind = dir_entry_kind(meta.file_type());
            let size_bytes = if kind == DirEntryKind::File {
                Some(meta.len())
            } else {
                None
            };
            let mtime_ms = meta.modified().ok().and_then(system_time_to_millis);
            collected.push(DirEntry {
                name,
                kind,
                size_bytes,
                mtime_ms,
            });
        } else if let Ok(ft) = ent.file_type() {
            // Race: the entry vanished between enumeration and stat. Fall back to
            // the cheap readdir file-type (captured without a separate stat and
            // NOT symlink-following) with metadata absent. If even that is gone,
            // omit the entry entirely (never counted).
            collected.push(DirEntry {
                name,
                kind: dir_entry_kind(ft),
                size_bytes: None,
                mtime_ms: None,
            });
        }
    }

    // Deterministic order: dirs first, then files/symlinks together; each group
    // lexicographic by name.
    collected.sort_by(|a, b| {
        let a_dir = matches!(a.kind, DirEntryKind::Dir);
        let b_dir = matches!(b.kind, DirEntryKind::Dir);
        b_dir.cmp(&a_dir).then_with(|| a.name.cmp(&b.name))
    });

    let total_entries = collected.len() as u64;
    let truncated = collected.len() > cap;
    collected.truncate(cap);

    Ok(IpcResponse::FileListDir(FileListDirResponse {
        path: resolved.display().to_string(),
        entries: collected,
        total_entries,
        truncated,
    }))
}

/// `file_write` (TC22 A3): write UTF-8 `content` to a single regular file
/// under the `paths.write_allow` policy gate. Audit-before-write, bounded
/// size, atomic (temp file + rename) for a full write. MUTATING +
/// non-idempotent.
///
/// `params.append` (US6/FR-022) selects APPEND instead of full replace: the
/// same steps 1-3 (size cap, policy gate, allow-audit) run unchanged, then
/// step 4 opens with append+create and does a single `write_all` + `sync_all`.
/// Append is honestly NOT all-or-nothing (see step 4a); the full-write
/// temp+rename path below is untouched.
///
/// Order of operations (security-critical, do not reorder):
///  1. BOUND the content size BEFORE any filesystem touch (oversize ->
///     `OversizedRequest`, no write). The refusal lands a `file_write` DENY
///     audit row so the domain stream is self-complete (never an audit-allow).
///  2. RESOLVE + AUTHORIZE the canonical target via
///     `resolve_and_authorize_file_write` (absolute-only, no `..`, symlink-safe
///     via canonical-parent, gated against `write_allow` deny-first). EVERY
///     refusal (PathDenied, FileNotFound, the not-a-regular-file refusal, or a
///     server-fault Internal) emits a `file_write` audit row (`deny`, or `error`
///     for Internal) and returns with NO write performed.
///  3. AUDIT the allow decision BEFORE the write (constitution V): the
///     `allow` row is emitted, then the bytes are written. A crash between
///     the two leaves an audited intent with no file -- never an unaudited
///     write.
///  4. WRITE ATOMICALLY: content goes to a temp file in the SAME directory,
///     which is then renamed over the target. A reader never observes a
///     partial/torn write, and the rename is atomic on the same filesystem.
///     (Append mode instead does open-append + `write_all` + `sync_all`.)
#[allow(clippy::too_many_lines)] // ordered do-not-reorder security pipeline; splitting hurts clarity
pub(in crate::ipc::server) fn handle_file_write(
    state: &Arc<DaemonState>,
    params: &FileWriteParams,
) -> Result<IpcResponse, IpcError> {
    use std::io::Write as _;

    // (1) Bound the content size BEFORE touching the filesystem. A write
    // larger than the cap is rejected outright; mirrors the read-window /
    // search-scan byte budgets.
    let content_len = params.content.len();
    if content_len > MAX_FILE_WRITE_BYTES {
        let msg = format!(
            "content is {content_len} bytes; file_write cap is {MAX_FILE_WRITE_BYTES} bytes"
        );
        // Record the refusal under the `file_write` action so the domain audit
        // stream is self-complete (not just the dispatch-level `ipc_file_write`
        // row). Audit-before-any-write is preserved: no byte is written here.
        emit_file_write_audit(
            state,
            &params.path.display().to_string(),
            "deny",
            Some(msg.clone()),
            None,
            params.append,
        );
        return Err(IpcError::new(IpcErrorCode::OversizedRequest, msg));
    }

    // (2) Resolve + authorize the canonical target. On a policy deny, record
    // a `file_write` deny audit row (mirrors WatchRuntime) and return the
    // error WITHOUT writing.
    let resolved = match resolve_and_authorize_file_write(state, &params.path, params.create_dirs) {
        Ok(p) => p,
        Err(e) => {
            // Record EVERY resolve refusal under the `file_write` action so the
            // domain audit stream is self-complete: a policy deny (PathDenied),
            // a missing-parent (FileNotFound), and a server-fault (Internal) all
            // land a row. `Internal` is logged as `error` (server fault); every
            // caller-facing refusal as `deny`. No byte is written on any path.
            let decision = if e.code == IpcErrorCode::Internal {
                "error"
            } else {
                "deny"
            };
            emit_file_write_audit(
                state,
                &params.path.display().to_string(),
                decision,
                Some(e.message.clone()),
                None,
                params.append,
            );
            return Err(e);
        }
    };

    // If the target exists, it must be a regular file -- refuse to clobber a
    // directory or special file (the atomic rename would fail anyway, but a
    // typed error is clearer than an opaque IO error).
    if let Ok(meta) = std::fs::symlink_metadata(&resolved)
        && !meta.file_type().is_file()
    {
        let msg = format!(
            "'{}' exists and is not a regular file; refusing to overwrite",
            resolved.display()
        );
        // Record this refusal under the `file_write` action too (self-complete
        // stream). No byte is written.
        emit_file_write_audit(
            state,
            &resolved.display().to_string(),
            "deny",
            Some(msg.clone()),
            None,
            params.append,
        );
        return Err(IpcError::new(IpcErrorCode::PathDenied, msg));
    }

    // (3) Audit-before-write (constitution V): the `allow` row precedes the
    // mutation, so an audited intent always exists before any byte lands.
    emit_file_write_audit(
        state,
        &resolved.display().to_string(),
        "allow",
        None,
        Some(content_len as u64),
        params.append,
    );

    // (4a) APPEND mode (US6/FR-022): open with append + create and do a single
    // `write_all` + `sync_all`. The original content is never modified and the
    // OS append-mode offset serializes racing appenders (no interleave). This
    // is honestly NOT all-or-nothing: a mid-write I/O failure can leave a
    // partial append and surfaces as an error -- the temp-file+rename atomicity
    // of a full write does not apply here (append cannot stage a rename). A
    // missing file is created, matching full-write parity.
    if params.append {
        let append_result = (|| -> std::io::Result<()> {
            let mut f = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(&resolved)?;
            f.write_all(params.content.as_bytes())?;
            f.sync_all()?;
            Ok(())
        })();
        if let Err(e) = append_result {
            return Err(IpcError::new(
                IpcErrorCode::Internal,
                format!("append '{}': {e}", resolved.display()),
            ));
        }
        return Ok(IpcResponse::FileWrite(FileWriteResponse {
            path: resolved,
            bytes_written: content_len as u64,
        }));
    }

    // (4) Atomic write: stage in a temp file in the SAME directory, then
    // rename over the target. `persist`-style temp+rename avoids a torn
    // write and is atomic on the same filesystem. We build a unique temp
    // name from pid + nanos + the target file name.
    let parent = resolved.parent().ok_or_else(|| {
        IpcError::new(
            IpcErrorCode::Internal,
            format!("resolved target '{}' has no parent", resolved.display()),
        )
    })?;
    let tmp_name = {
        let pid = std::process::id();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let stem = resolved
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file_write");
        format!(".{stem}.tc-write-{pid}-{nanos}.tmp")
    };
    let tmp_path = parent.join(tmp_name);

    // Write the temp file, flush + sync, then rename. On any IO error we best-
    // effort remove the temp file so a failed write leaves no debris.
    let write_result = (|| -> std::io::Result<()> {
        let mut f = std::fs::File::create(&tmp_path)?;
        f.write_all(params.content.as_bytes())?;
        f.flush()?;
        f.sync_all()?;
        // Atomic replace. On Unix `rename` over an existing file is atomic.
        std::fs::rename(&tmp_path, &resolved)?;
        Ok(())
    })();
    if let Err(e) = write_result {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(IpcError::new(
            IpcErrorCode::Internal,
            format!("write '{}': {e}", resolved.display()),
        ));
    }

    Ok(IpcResponse::FileWrite(FileWriteResponse {
        path: resolved,
        bytes_written: content_len as u64,
    }))
}

pub(in crate::ipc::server) fn handle_file_watch_start(
    state: &Arc<DaemonState>,
    params: &FileWatchStartParams,
) -> Result<IpcResponse, IpcError> {
    if params.rules.len() > MAX_COMMAND_INLINE_RULES {
        return Err(IpcError::new(
            IpcErrorCode::OversizedRequest,
            format!(
                "rules has {} items; cap is {MAX_COMMAND_INLINE_RULES}",
                params.rules.len()
            ),
        ));
    }
    // Resolve to a canonical, policy-authorized path (absolute-only +
    // symlink-safe default-deny) before starting the watch, so the probe
    // follows the exact target that policy authorized.
    let resolved = resolve_and_authorize_file(state, &params.path, true)?;
    let bucket_cfg = params.bucket_config.clone().unwrap_or_default();
    let follow_from_beginning = params.follow_from_beginning.unwrap_or(false);
    match state.watch.start(
        resolved,
        bucket_cfg,
        params.rules.clone(),
        follow_from_beginning,
        params.tag.clone(),
    ) {
        Ok((watch_id, bucket_id, probe_id)) => {
            Ok(IpcResponse::FileWatchStart(FileWatchStartResponse {
                watch_id,
                bucket_id,
                probe_id,
                cursor: 0,
            }))
        }
        Err(crate::file_watch::WatchError::PolicyDenied(reason)) => {
            Err(IpcError::new(IpcErrorCode::PathDenied, reason))
        }
        Err(crate::file_watch::WatchError::NotFound(p)) => Err(IpcError::new(
            IpcErrorCode::FileNotFound,
            format!("'{}' is not a regular file", p.display()),
        )),
        Err(crate::file_watch::WatchError::Sifter(e)) => {
            Err(IpcError::new(IpcErrorCode::RuleInvalid, e))
        }
        Err(other) => Err(IpcError::new(
            IpcErrorCode::Internal,
            format!("file_watch_start: {other}"),
        )),
    }
}

pub(in crate::ipc::server) fn handle_file_watch_stop(
    state: &Arc<DaemonState>,
    params: &FileWatchStopParams,
) -> Result<IpcResponse, IpcError> {
    match state.watch.stop(params.watch_id) {
        Ok((bucket_id, m)) => Ok(IpcResponse::FileWatchStop(FileWatchStopResponse {
            watch_id: params.watch_id,
            bucket_id,
            frames_total: m.frames_total,
            events_emitted: m.events_emitted,
            bytes_total: m.bytes_total,
        })),
        Err(crate::file_watch::WatchError::UnknownWatch(id)) => Err(IpcError::new(
            IpcErrorCode::UnknownWatch,
            format!("watch id '{}' is not live", id.to_wire_string()),
        )),
        Err(other) => Err(IpcError::new(
            IpcErrorCode::Internal,
            format!("file_watch_stop: {other}"),
        )),
    }
}
pub(in crate::ipc::server) fn handle_file_watch_list(state: &Arc<DaemonState>) -> IpcResponse {
    let entries: Vec<FileWatchListEntry> = state
        .watch
        .list()
        .into_iter()
        .map(
            |(watch_id, bucket_id, probe_id, path, m)| FileWatchListEntry {
                watch_id,
                bucket_id,
                probe_id,
                path,
                frames_total: m.frames_total,
                events_emitted: m.events_emitted,
                bytes_total: m.bytes_total,
            },
        )
        .collect();
    IpcResponse::FileWatchList(FileWatchListResponse { entries })
}

#[cfg(test)]
mod tests {
    use super::center_snippet;

    #[test]
    fn git_index_parser_keeps_tracked_candidate_prefixes() {
        fn entry_v2(out: &mut Vec<u8>, path: &str, flags_extra: u16) {
            let start = out.len();
            out.extend([0_u8; 60]);
            out.extend((u16::try_from(path.len()).unwrap() | flags_extra).to_be_bytes());
            out.extend(path.as_bytes());
            let unpadded = out.len() - start;
            out.resize(start + ((unpadded + 8) & !7), 0);
        }
        let paths = [
            "a/Vendor/b/c.rs",
            "frontend/dist/app.js",
            "sub",
            "x/node_modules/",
        ];
        let mut v2 = b"DIRC\0\0\0\x02\0\0\0\x04".to_vec();
        for path in paths {
            entry_v2(&mut v2, path, 0);
        }
        let mut with_ext = v2.clone();
        v2.extend([0_u8; 20]);
        let tracked = super::parse_git_index_candidate_dirs(&v2).expect("v2 parses");
        let mut keys: Vec<_> = tracked.into_iter().collect();
        keys.sort();
        assert_eq!(keys, ["a/vendor", "frontend/dist", "x/node_modules"]);

        // Split index ("link" extension) is unknown.
        with_ext.extend(b"link\0\0\0\0");
        with_ext.extend([0_u8; 20]);
        assert!(super::parse_git_index_candidate_dirs(&with_ext).is_none());

        // v4 prefix compression: "vendor/a.rs" then strip 4 ("a.rs") + "b/c.rs".
        let mut v4 = b"DIRC\0\0\0\x04\0\0\0\x02".to_vec();
        for (strip, suffix) in [(0_u8, "vendor/a.rs"), (4, "b/c.rs")] {
            v4.extend([0_u8; 60]);
            v4.extend(u16::try_from(suffix.len()).unwrap().to_be_bytes());
            v4.push(strip);
            v4.extend(suffix.as_bytes());
            v4.push(0);
        }
        v4.extend([0_u8; 20]);
        let tracked = super::parse_git_index_candidate_dirs(&v4).expect("v4 parses");
        assert!(tracked.contains("vendor"));

        // Truncated or garbage input is unknown, never a partial set.
        assert!(super::parse_git_index_candidate_dirs(&v2[..v2.len() - 30]).is_none());
        assert!(super::parse_git_index_candidate_dirs(b"DIRC").is_none());
    }

    /// BRUCE F1 (PR #323): hostile index shapes are bounded; any cap breach is
    /// unknown (no pruning), and a path at the length cap still parses.
    #[test]
    fn git_index_parser_bounds_hostile_amplification() {
        fn v2(paths: &[String]) -> Vec<u8> {
            let mut out = b"DIRC\0\0\0\x02".to_vec();
            out.extend(u32::try_from(paths.len()).unwrap().to_be_bytes());
            for path in paths {
                let start = out.len();
                out.extend([0_u8; 60]);
                let len = u16::try_from(path.len().min(0x0fff)).unwrap();
                out.extend(len.to_be_bytes());
                out.extend(path.as_bytes());
                let unpadded = out.len() - start;
                out.resize(start + ((unpadded + 8) & !7), 0);
            }
            out.extend([0_u8; 20]);
            out
        }
        // Oversized path entry.
        let at_cap = format!("vendor/{}", "a".repeat(4096 - 7));
        assert!(
            super::parse_git_index_candidate_dirs(&v2(std::slice::from_ref(&at_cap))).is_some()
        );
        assert!(super::parse_git_index_candidate_dirs(&v2(&[format!("{at_cap}a")])).is_none());

        // Repeated node_modules segments across distinct top-level dirs.
        let repeated = "node_modules/".repeat(300);
        let ok: Vec<String> = (0..10).map(|i| format!("p{i}/{repeated}f")).collect();
        assert!(super::parse_git_index_candidate_dirs(&v2(&ok)).is_some());
        let over: Vec<String> = (0..20).map(|i| format!("p{i}/{repeated}f")).collect();
        assert!(super::parse_git_index_candidate_dirs(&v2(&over)).is_none());

        // v4 strip-0 amplification: long shared prefix repeated by many entries.
        let long = format!("vendor/{}", "b".repeat(4000));
        let mut v4 = b"DIRC\0\0\0\x04".to_vec();
        let entries = 140_000_u32;
        v4.extend(entries.to_be_bytes());
        for i in 0..entries {
            v4.extend([0_u8; 60]);
            v4.extend(0_u16.to_be_bytes());
            if i == 0 {
                v4.push(0);
                v4.extend(long.as_bytes());
            } else {
                v4.push(1);
                v4.push(b'c');
            }
            v4.push(0);
        }
        v4.extend([0_u8; 20]);
        let started = std::time::Instant::now();
        assert!(super::parse_git_index_candidate_dirs(&v4).is_none());
        assert!(started.elapsed() < std::time::Duration::from_secs(10));
    }

    #[cfg(windows)]
    #[test]
    fn windows_reparse_attribute_is_never_treated_as_a_walkable_directory() {
        assert!(super::windows_attributes_mark_reparse_point(0x0400));
        assert!(super::windows_attributes_mark_reparse_point(0x0410));
        assert!(!super::windows_attributes_mark_reparse_point(0x0010));
    }

    /// F12 regression: when the match sits far past `max_snippet` bytes from
    /// column 0, the centered window must still CONTAIN the matched substring.
    /// The old code always sliced `line[..max_snippet]`, so a match deep in a
    /// long line was invisible in the returned snippet.
    #[test]
    fn center_snippet_contains_match_far_from_column_zero() {
        let max = 20;
        let prefix = "x".repeat(200);
        let needle = "NEEDLE";
        let line = format!("{prefix}{needle}{}", "y".repeat(200));
        let col = line.find(needle).expect("needle present");
        assert!(
            col > max,
            "match must be past the snippet budget to exercise F12"
        );

        let snippet = center_snippet(&line, col, max);
        assert!(
            snippet.contains(needle),
            "centered snippet must contain the match; got {snippet:?}"
        );
        assert!(
            snippet.len() <= max,
            "snippet must stay within the byte budget"
        );
    }

    /// A match near column 0 still works: the window starts at 0 and the match
    /// is visible at the head of the snippet.
    #[test]
    fn center_snippet_match_near_column_zero() {
        let max = 20;
        let needle = "HIT";
        let line = format!("{needle}{}", "z".repeat(200));
        let col = line.find(needle).expect("needle present");
        assert_eq!(col, 0);

        let snippet = center_snippet(&line, col, max);
        assert!(snippet.starts_with(needle), "got {snippet:?}");
        assert!(snippet.len() <= max);
    }

    /// A short line (<= max_snippet) is returned whole and unchanged.
    #[test]
    fn center_snippet_short_line_unchanged() {
        let max = 240;
        let line = "a short line with the WORD in it";
        let col = line.find("WORD").expect("needle present");
        let snippet = center_snippet(line, col, max);
        assert_eq!(snippet, line);
    }

    /// A multi-byte UTF-8 line whose RAW window edges land MID-CHARACTER. This
    /// fixture is built so the unclamped centering math puts both edges inside
    /// a multi-byte char, forcing BOTH boundary-snapping `while` loops to walk
    /// down -- a regression that broke the snapping would panic here (mid-char
    /// slice) instead of silently passing. We assert no panic, the result still
    /// sits on char boundaries (valid UTF-8 + recoverable as a substring), and
    /// the match is inside the window.
    ///
    /// Fixture math (prefix 'é' = 2 bytes, suffix 'り' = 3 bytes):
    ///   prefix = "é"*80  -> bytes [0, 160), boundaries on every EVEN offset.
    ///   needle = "TARGET" (ASCII) at col = 160, occupying [160, 166).
    ///   suffix = "り"*40  -> boundaries at 166, 169, 172, 175, 178, 181, ...
    ///   max_snippet = 43 -> half = 21. Unclamped: start = col - 21 = 139 (ODD
    ///   -> mid-'é'), end = 139 + 43 = 182 (16 bytes into the suffix, between
    ///   181 and 184 -> mid-'り'). Both `while` loops MUST run: 139->138 and
    ///   182->181, yielding the on-boundary window [138, 181).
    #[test]
    fn center_snippet_utf8_snaps_offboundary_edges() {
        let prefix = "é".repeat(80); // 160 bytes
        let needle = "TARGET";
        let suffix = "り".repeat(40); // 120 bytes, 3-byte chars
        let line = format!("{prefix}{needle}{suffix}");
        let col = line.find(needle).expect("needle present");
        assert_eq!(col, 160, "fixture assumes the match sits at byte 160");

        let max = 43;
        // Sanity-check the fixture itself: the RAW (unsnapped) edges this helper
        // computes must both be mid-character, or the test would be vacuous.
        let raw_start = col - max / 2; // 139
        let raw_end = raw_start + max; // 182
        assert!(
            !line.is_char_boundary(raw_start),
            "fixture must put the raw start edge mid-char to exercise the snap loop"
        );
        assert!(
            !line.is_char_boundary(raw_end),
            "fixture must put the raw end edge mid-char to exercise the snap loop"
        );

        // No panic on a mid-char raw window == the snap loops did their job.
        let snippet = center_snippet(&line, col, max);
        // The result is valid UTF-8 (String guarantees it only because we sliced
        // on boundaries) and must be locatable back in the line on boundaries.
        let snip_start = line
            .find(snippet.as_str())
            .expect("snippet is a substring of line");
        let snip_end = snip_start + snippet.len();
        assert!(
            line.is_char_boundary(snip_start),
            "result start must be on a char boundary"
        );
        assert!(
            line.is_char_boundary(snip_end),
            "result end must be on a char boundary"
        );
        // Edges were snapped DOWN from the mid-char raw edges.
        assert_eq!(snip_start, 138, "start should snap 139 -> 138");
        assert_eq!(snip_end, 181, "end should snap 182 -> 181");
        assert!(
            snippet.len() <= max,
            "got len {} for {snippet:?}",
            snippet.len()
        );
        assert!(
            snippet.contains(needle),
            "centered snippet should hold the match"
        );
    }

    /// Huge-query edge: the matched term itself is longer than `max_snippet`.
    /// We cannot show the whole match, but the invariant `start <= col` must
    /// hold so the FIRST byte of the match falls inside the window (the head of
    /// the match is visible) -- and we must not panic on the slice.
    #[test]
    fn center_snippet_query_longer_than_budget() {
        let max = 8;
        let needle = "A_VERY_LONG_QUERY_STRING";
        assert!(needle.len() > max);
        let pad = "p".repeat(50);
        let line = format!("{pad}{needle}{}", "q".repeat(50));
        let col = line.find(needle).expect("needle present");

        let snippet = center_snippet(&line, col, max);
        assert!(snippet.len() <= max);
        // The match's first byte is inside the returned window: the snippet
        // contains the slice [col, col+1), i.e. the head of the match. Confirm
        // by locating the snippet back in the line and checking it spans `col`.
        let snip_start = line
            .find(snippet.as_str())
            .expect("snippet is a substring of line");
        let snip_end = snip_start + snippet.len();
        assert!(
            snip_start <= col && col < snip_end,
            "window [{snip_start}, {snip_end}) must contain match at {col}; got {snippet:?}"
        );
    }
}
