# Terminal Commander dependency inventory

Snapshot for Terminal Commander 0.5.3. The [Cargo lockfile](../../Cargo.lock) has 331 third-party package versions. The workspace declares 29 of those directly and resolves 302 through other crates. Each separately locked version gets its own row.

## Criticality

| Rank | Impact on TC |
| --- | --- |
| **P1 Critical** | Core execution, lifecycle, durable state, protocol, or the default Code Mode surface depends on it. |
| **P2 Feature-critical** | A distinct user-facing or integration feature depends on it. |
| **P3 Supporting** | Supports diagnostics, development ergonomics, or a narrower implementation detail. |
| **P4 Conditional** | Used for a separate build, packaging or verification step, or reached only on another target or feature set. |

Criticality describes the current design. A replacement can change that design if it demonstrates equivalent or better outcomes for the features affected.

## Direct Rust dependencies

The declaring crates are TC workspace crates listed by their short names. `(test)` identifies a crate that declares the dependency only for development or tests. The target column includes both direct and transitive paths, including build tools. See [the workspace manifest](../../Cargo.toml) and the crate manifests for permitted version ranges and feature flags.

| Rank | Locked dependency | TC crates declaring it | Default release targets | What it enables in TC |
| --- | --- | --- | --- | --- |
| P1 | [`libc@0.2.191`](https://docs.rs/crate/libc/0.2.191) | daemon, ipc, probes (Unix declarations) | All three | Unix process and terminal syscalls, process groups, and local peer identity. |
| P1 | [`monty@1.7.0`](https://docs.rs/crate/monty/1.7.0) | codemode | All three | Runs the Python subset for default Code Mode and suspends the interpreter at TC tool calls. |
| P1 | [`monty-types@1.7.0`](https://docs.rs/crate/monty-types/1.7.0) | codemode | All three | Carries values and resource limits between the Code Mode interpreter and TC. |
| P1 | [`parking_lot@0.13.0`](https://docs.rs/crate/parking_lot/0.13.0) | codemode, core, daemon, probes, sifters | All three | Synchronizes shared daemon, job, bucket, probe, and Code Mode state. |
| P1 | [`regex@1.13.2`](https://docs.rs/crate/regex/1.13.2) | core, daemon, sifters, store | All three | Compiles bounded regex rules for capture and filtering, and matches stored and runtime rules. |
| P1 | [`rmcp@3.12.0`](https://docs.rs/crate/rmcp/3.12.0) | mcp | All three | Implements the MCP stdio server and protocol plumbing for the Code, compact, and full surfaces. |
| P1 | [`rusqlite@0.43.0`](https://docs.rs/crate/rusqlite/0.43.0) | daemon (test), store | All three | Persists SQLite job receipts, buckets, audit records, recipes, and rules with a bundled SQLite engine. |
| P1 | [`serde@1.0.229`](https://docs.rs/crate/serde/1.0.229) | codemode, core, daemon, ipc, mcp, store, supervisor | All three | Defines typed serialization and deserialization for configuration, stored state, and wire contracts. |
| P1 | [`serde_json@1.0.154`](https://docs.rs/crate/serde_json/1.0.154) | cli, codemode, core, daemon, ipc, mcp, store, supervisor | All three | Encodes IPC messages, MCP tool data, Code Mode values, and structured CLI output. |
| P1 | [`time@0.3.55`](https://docs.rs/crate/time/0.3.55) | core, daemon, mcp, probes, sifters, store | All three | Represents and serializes event, bucket, and registry timestamps. |
| P1 | [`tokio@1.54.1`](https://docs.rs/crate/tokio/1.54.1) | cli, codemode, core, daemon, ipc, mcp, probes, supervisor | All three | Drives async IPC, jobs, timers, cancellation, process I/O, and task scheduling. |
| P1 | [`toml@1.2.3+spec-1.1.0`](https://docs.rs/crate/toml/1.2.3+spec-1.1.0) | daemon | All three | Parses daemon configuration, including runtime policy settings. |
| P1 | [`uuid@1.29.3`](https://docs.rs/crate/uuid/1.29.3) | core, daemon, mcp (test), sifters | All three | Provides typed runtime identifiers for TC resources and deterministic identifiers for rules. |
| P1 | [`windows@0.101.0`](https://docs.rs/crate/windows/0.101.0) | cli, daemon, ipc, supervisor | Win x64 | Supplies Win32 bindings for named pipes, process supervision, and Windows identity and credentials. |
| P1 | [`windows-sys@0.101.0`](https://docs.rs/crate/windows-sys/0.101.0) | probes | Win x64 | Exposes low-level Windows process and job-object APIs used by probes and lifecycle controls. |
| P2 | [`clap@4.6.10`](https://docs.rs/crate/clap/4.6.10) | cli, daemon, mcp | All three | Parses flags and subcommands for the admin CLI, MCP adapter, and daemon. |
| P2 | [`indexmap@2.14.2`](https://docs.rs/crate/indexmap/2.14.2) | core, sifters, store (test) | All three | Preserves capture insertion order for predictable sifter output. |
| P2 | [`notify@9.0.0`](https://docs.rs/crate/notify/9.0.0) | probes | All three | Wakes file probes on native filesystem events. TC handles polling fallback. |
| P2 | [`portable-pty@0.9.0`](https://docs.rs/crate/portable-pty/0.9.0) | probes | Win x64 | Provides the Windows ConPTY backend for interactive shell sessions. |
| P2 | [`pty-process@0.5.4`](https://docs.rs/crate/pty-process/0.5.4) | probes | Linux x64, Linux arm64 | Provides asynchronous Unix pseudoterminal support for interactive shell sessions. |
| P2 | [`schemars@1.2.3`](https://docs.rs/crate/schemars/1.2.3) | mcp | All three | Derives JSON Schema for MCP tool parameters and command facades. |
| P2 | [`serde_ignored@0.1.14`](https://docs.rs/crate/serde_ignored/0.1.14) | codemode | All three | Detects unconsumed keyword arguments when decoding Code Mode tool calls. |
| P2 | [`tempfile@3.27.0`](https://docs.rs/crate/tempfile/3.27.0) | codemode, daemon (test), mcp (test), supervisor (test) | All three | Stages oversized Code Mode output before publishing a spill file and isolates test fixtures. |
| P2 | [`vte@0.15.0`](https://docs.rs/crate/vte/0.15.0) | probes | All three | Parses VT escape sequences so noisy terminal control bytes do not pollute captured text. |
| P3 | [`aho-corasick@1.1.5`](https://docs.rs/crate/aho-corasick/1.1.5) | sifters | All three | Supplies multiple-pattern string matching. The sifters manifest declares it and the source search found no direct call. |
| P3 | [`thiserror@2.0.21`](https://docs.rs/crate/thiserror/2.0.21) | core, daemon, mcp, probes, sifters, store, supervisor | All three | Derives structured Rust errors and their display text across workspace crates. |
| P3 | [`tracing@0.1.44`](https://docs.rs/crate/tracing/0.1.44) | daemon, supervisor | All three | Emits structured daemon and supervisor diagnostics. |
| P3 | [`tracing-appender@0.2.5`](https://docs.rs/crate/tracing-appender/0.2.5) | daemon | All three | Writes daemon diagnostics through a nonblocking file log worker. |
| P3 | [`tracing-subscriber@0.3.23`](https://docs.rs/crate/tracing-subscriber/0.3.23) | daemon | All three | Configures daemon log formatting, filters, and subscribers. |

## Default release graphs

The graphs combine the daemon, MCP adapter, and admin CLI. Each count is a count of unique third-party package versions. A normal edge can lead to host tooling such as a procedural macro, so the normal graph alone cannot establish what runs in a shipped binary.

| Target | Normal graph | Normal and build graphs |
| --- | ---: | ---: |
| Win x64 | 268 | 292 |
| Linux x64 | 244 | 268 |
| Linux arm64 | 243 | 267 |

The inventory uses locked all-features `cargo metadata` for declarations and `cargo tree` with normal and build edges for `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu`. These are resolved dependency graphs. They describe reachability, including host and platform support crates selected by Cargo.

## TC workspace crates

| Rank | Crate | What it owns |
| --- | --- | --- |
| P1 | [daemon](../../crates/daemon/Cargo.toml) | Process ownership, policy, jobs, buckets, operations, and the local API. |
| P1 | [core](../../crates/core/Cargo.toml) | Shared types, configuration, identifiers, and runtime contracts. |
| P1 | [ipc](../../crates/ipc/Cargo.toml) | Daemon wire messages over Unix sockets or Windows named pipes. |
| P1 | [supervisor](../../crates/supervisor/Cargo.toml) | Daemon startup, IPC readiness, and peer identity. |
| P1 | [store](../../crates/store/Cargo.toml) | SQLite schema, persistence, and durable records. |
| P1 | [probes](../../crates/probes/Cargo.toml) | Process, file, and terminal observation. |
| P1 | [sifters](../../crates/sifters/Cargo.toml) | Output filtering, structured signals, and bounded capture. |
| P1 | [codemode](../../crates/codemode/Cargo.toml) | Embedded Code Mode interpreter, parameter bridge, and operation dispatcher. |
| P1 | [mcp](../../crates/mcp/Cargo.toml) | MCP stdio adapter and tool surfaces. |
| P2 | [cli](../../crates/cli/Cargo.toml) | Install and admin commands, diagnostics, and structured CLI output. |

## Distribution, build, and verification tooling

| Rank | Scope | Dependency | What it enables |
| --- | --- | --- | --- |
| P1 | Native runtime | Platform process APIs, IPC, and requested shell | Provides subprocess supervision and shell behavior. Windows uses Win32 APIs and named pipes. Unix targets use POSIX APIs and Unix sockets. |
| P2 | npm distribution | Node.js >=18 and npm >=8 | Runs the npm launcher and selects the platform payload. |
| P2 | npm distribution | `@terminal-commander/windows-x64`, `@terminal-commander/linux-x64`, `@terminal-commander/linux-arm64`, each at 0.5.3 | Supplies the three native binaries for the matching platform via optional dependencies. |
| P4 | Native build | Rust and Cargo 1.100.1, platform compiler and linker | Compiles native binaries and bundled C dependencies, including SQLite. |
| P4 | Cross-build | Zig and cargo-zigbuild | Links Linux release binaries with the configured target and libc baseline. |
| P4 | Verification | rustfmt, Clippy, cargo-nextest, cargo-deny | Checks format, lints, tests, and dependency policy. |
| P4 | Scripts | Bash, PowerShell, Python 3, jq | Runs the repository's build, smoke, packaging, and measurement scripts and processes JSON in CI. |
| P4 | GitHub Actions | `actions/checkout@v7`, `dtolnay/rust-toolchain@master`, `actions/setup-node@v7`, `actions/setup-node@v4`, `mlugg/setup-zig@v2` | Checks out source and provisions compilers and scripting runtimes. |
| P4 | GitHub Actions | `taiki-e/install-action@nextest`, `taiki-e/install-action@cargo-deny`, `taiki-e/install-action@cargo-zigbuild`, `Swatinem/rust-cache@v2` | Installs verification and cross-build tools and caches Rust build outputs. |
| P4 | GitHub Actions | `actions/upload-artifact@v7`, `actions/download-artifact@v8` | Transfers packed platform builds between CI jobs. |
| P4 | GitHub Actions | `googleapis/release-please-action@5c625bfb5d1ff62eadeeb3772007f7f66fdcf071` | Opens version-bump PRs, generates release notes, and creates release tags. |

The [npm wrapper manifest](../../packages/terminal-commander/package.json) declares no third-party JS dependencies. TC builds and publishes with Rust 1.100.1. Each crate's `rust-version` gives its minimum supported compiler. See the [toolchain pin](../../rust-toolchain.toml), [testing guide](../../TESTING.md), [platform build workflow](../../.github/workflows/_build-platform-binary.yml), and [release workflow](../../.github/workflows/release-please.yml).

The [dependency policy](../../deny.toml) records the exact-version license exceptions for Monty and xxhash-rust. All three native npm packages include the [third-party notices](../../THIRD_PARTY_NOTICES.txt).

## Transitive Rust dependencies

Rank on a default-build row is inherited from the most critical direct dependency that reaches the package in the all-features metadata graph. P4 indicates no path was selected by any inspected default release graph. The `Via` column names up to three direct ancestor crates and counts any others. An upstream role describes the crate's contribution to its dependency chain. That description can cover features TC does not activate.

<details>
<summary>Show all 302 transitive package versions</summary>

| Rank | Locked dependency | Default release targets or other scope | Cargo role | Via | Upstream role |
| --- | --- | --- | --- | --- | --- |
| P1 | [`ahash@0.8.15`](https://docs.rs/crate/ahash/0.8.15) | All three | Normal graph | monty | A non-cryptographic hash function using AES-NI for high performance |
| P1 | [`allocator-api2@0.2.22`](https://docs.rs/crate/allocator-api2/0.2.22) | All three | Normal graph | monty, rmcp, rusqlite + 2 | Mirror of Rust's allocator API |
| P1 | [`ar_archive_writer@0.5.5`](https://docs.rs/crate/ar_archive_writer/0.5.5) | All three | Build only | monty | A writer for object file ar archives |
| P1 | [`arrayvec@0.7.9`](https://docs.rs/crate/arrayvec/0.7.9) | All three | Normal graph | monty, vte | A vector with fixed capacity, backed by an array (it can be stored on the stack too). Implements fixed capacity ArrayVec and ArrayString. |
| P1 | [`attribute-derive@0.11.0`](https://docs.rs/crate/attribute-derive/0.11.0) | All three | Normal graph | monty | Clap like parsing for attributes in proc-macros |
| P1 | [`attribute-derive-macro@0.11.0`](https://docs.rs/crate/attribute-derive-macro/0.11.0) | All three | Proc macro | monty | Clap for proc macro attributes |
| P1 | [`autocfg@1.5.1`](https://docs.rs/crate/autocfg/1.5.1) | All three | Build only | monty, monty-types | Automatic cfg for Rust compiler features |
| P1 | [`base64@0.23.1`](https://docs.rs/crate/base64/0.23.1) | All three | Normal graph | rmcp | encodes and decodes base64 as bytes or utf8 |
| P1 | [`bit-set@0.8.0`](https://docs.rs/crate/bit-set/0.8.0) | All three | Normal graph | monty | A set of bits |
| P1 | [`bit-vec@0.8.0`](https://docs.rs/crate/bit-vec/0.8.0) | All three | Normal graph | monty | A vector of bits |
| P1 | [`bitflags@2.13.2`](https://docs.rs/crate/bitflags/2.13.2) | All three | Normal graph | monty, monty-types, parking_lot + 5 | A macro to generate structures which behave like bitflags. |
| P1 | [`bitvec@1.1.1`](https://docs.rs/crate/bitvec/1.1.1) | All three | Normal graph | monty | Addresses memory by bits, for packed collections and bitfields |
| P1 | [`block-buffer@0.12.1`](https://docs.rs/crate/block-buffer/0.12.1) | All three | Normal graph | monty, rmcp | Buffer types for block processing of data |
| P1 | [`bstr@1.14.0`](https://docs.rs/crate/bstr/1.14.0) | All three | Normal graph | monty | A string type that is not required to be valid UTF-8. |
| P1 | [`bytecount@0.6.9`](https://docs.rs/crate/bytecount/0.6.9) | All three | Normal graph | monty | count occurrences of a given byte, or the number of UTF-8 code points, in a byte slice, fast |
| P1 | [`bytemuck@1.25.2`](https://docs.rs/crate/bytemuck/1.25.2) | All three | Normal graph | monty | A crate for mucking around with piles of bytes. |
| P1 | [`bytes@1.12.2`](https://docs.rs/crate/bytes/1.12.2) | All three | Normal graph | rmcp, tokio, pty-process | Types and traits for working with bytes |
| P1 | [`castaway@0.2.4`](https://docs.rs/crate/castaway/0.2.4) | All three | Normal graph | monty | Safe, zero-cost downcasting for limited compile-time specialization. |
| P1 | [`cc@1.12.0`](https://docs.rs/crate/cc/1.12.0) | All three | Build only | monty, rusqlite | A build-time dependency for Cargo build scripts to assist in invoking the native C compiler to compile native C code into a static archive to be linked into Rust code. |
| P1 | [`cfg-if@1.0.5`](https://docs.rs/crate/cfg-if/1.0.5) | All three | Normal graph | monty, monty-types, rmcp + 5 | A macro to ergonomically define an item depending on a large number of #[cfg] parameters. Structured like an if-else chain, the first matching branch is the item that gets emitted. |
| P1 | [`cfg_aliases@0.2.2`](https://docs.rs/crate/cfg_aliases/0.2.2) | Linux x64, Linux arm64 | Build only | monty, monty-types | A tiny utility to help save you a lot of effort with long winded `#[cfg()]` checks. |
| P1 | [`chacha20@0.10.2`](https://docs.rs/crate/chacha20/0.10.2) | All three | Build only | monty | The ChaCha20 stream cipher (RFC 8439) implemented in pure Rust using traits from the RustCrypto `cipher` crate, with optional architecture-specific hardware acceleration (AVX2, SSE2). Additionally provides the ChaCha8, ChaCha12, XChaCha20, XChaCha12 and XChaCha8 stream ciphers, and also optional rand_core-compatible RNGs based on those ciphers. |
| P1 | [`char_str@0.0.4`](https://docs.rs/crate/char_str/0.0.4) | All three | Normal graph | monty | Compact owned string types forked from lean_string for Ruff and ty. |
| P1 | [`collection_literals@1.0.3`](https://docs.rs/crate/collection_literals/1.0.3) | All three | Normal graph | monty | Easy-to-use macros for initializing any collection |
| P1 | [`compact_str@0.10.0`](https://docs.rs/crate/compact_str/0.10.0) | All three | Normal graph | monty | A memory efficient string type that transparently stores strings on the stack, when possible |
| P1 | [`const-oid@0.10.3`](https://docs.rs/crate/const-oid/0.10.3) | All three | Normal graph | monty, rmcp | Const-friendly implementation of the ISO/IEC Object Identifier (OID) standard as defined in ITU X.660, with support for BER/DER encoding/decoding as well as no_std + no_alloc (i.e. embedded) support |
| P1 | [`cpufeatures@0.3.1`](https://docs.rs/crate/cpufeatures/0.3.1) | All three | Normal graph | monty, rmcp | Lightweight runtime CPU feature detection for aarch64, loongarch64, and x86/x86_64 targets, with no_std support and support for mobile targets including Android and iOS |
| P1 | [`crypto-common@0.2.2`](https://docs.rs/crate/crypto-common/0.2.2) | All three | Normal graph | monty, rmcp | Common traits used by cryptographic algorithms |
| P1 | [`darling@0.24.1`](https://docs.rs/crate/darling/0.24.1) | All three | Normal graph | rmcp | A proc-macro library for reading attributes into structs when implementing custom derives. |
| P1 | [`darling_core@0.24.1`](https://docs.rs/crate/darling_core/0.24.1) | All three | Normal graph | rmcp | Helper crate for proc-macro library for reading attributes into structs when implementing custom derives. Use https://crates.io/crates/darling in your code. |
| P1 | [`darling_macro@0.24.1`](https://docs.rs/crate/darling_macro/0.24.1) | All three | Proc macro | rmcp | Internal support for a proc-macro library for reading attributes into structs when implementing custom derives. Use https://crates.io/crates/darling in your code. |
| P1 | [`deranged@0.5.9`](https://docs.rs/crate/deranged/0.5.9) | All three | Normal graph | time, tracing-appender | Ranged integers |
| P1 | [`digest@0.11.3`](https://docs.rs/crate/digest/0.11.3) | All three | Normal graph | monty, rmcp | Traits for cryptographic hash functions and message authentication codes |
| P1 | [`displaydoc@0.2.7`](https://docs.rs/crate/displaydoc/0.2.7) | All three | Proc macro | monty | A derive macro for implementing the display Trait via a doc comment and string interpolation |
| P1 | [`drop_bomb@0.1.5`](https://docs.rs/crate/drop_bomb/0.1.5) | All three | Normal graph | monty | A runtime guard for implementing linear types. |
| P1 | [`dyn-clone@1.0.20`](https://docs.rs/crate/dyn-clone/1.0.20) | All three | Normal graph | rmcp, schemars | Clone trait that is dyn-compatible |
| P1 | [`either@1.19.0`](https://docs.rs/crate/either/1.19.0) | All three | Normal graph | monty | The enum `Either` with variants `Left` and `Right` is a general purpose sum type with two cases. |
| P1 | [`equivalent@1.0.3`](https://docs.rs/crate/equivalent/1.0.3) | All three | Normal graph | monty, rmcp, rusqlite + 2 | Traits for key comparison in maps. |
| P1 | [`errno@0.3.15`](https://docs.rs/crate/errno/0.3.15) | Linux x64, Linux arm64 | Normal graph | rmcp, tokio, pty-process + 1 | Cross-platform interface to the `errno` variable. |
| P1 | [`fallible-iterator@0.3.0`](https://docs.rs/crate/fallible-iterator/0.3.0) | All three | Normal graph | rusqlite | Fallible iterator traits |
| P1 | [`fallible-streaming-iterator@0.1.9`](https://docs.rs/crate/fallible-streaming-iterator/0.1.9) | All three | Normal graph | rusqlite | Fallible streaming iteration |
| P1 | [`fancy-regex@0.20.2`](https://docs.rs/crate/fancy-regex/0.20.2) | All three | Normal graph | monty | An implementation of regexes, supporting a relatively rich set of features, including backreferences and look-around. Aims to be compatible with Oniguruma syntax when the relevant flag is set. |
| P1 | [`fastrand@2.5.0`](https://docs.rs/crate/fastrand/2.5.0) | All three | Normal graph | monty, monty-types, tempfile | A simple and fast random number generator |
| P1 | [`find-msvc-tools@0.1.16`](https://docs.rs/crate/find-msvc-tools/0.1.16) | All three | Build only | monty, rusqlite | Find windows-specific tools, read MSVC versions from the registry and from COM interfaces |
| P1 | [`foldhash@0.2.0`](https://docs.rs/crate/foldhash/0.2.0) | All three | Normal graph | monty, rmcp, rusqlite + 2 | A fast, non-cryptographic, minimally DoS-resistant hashing algorithm. |
| P1 | [`funty@2.0.0`](https://docs.rs/crate/funty/2.0.0) | All three | Normal graph | monty | Trait generalization over the primitive types |
| P1 | [`futures@0.3.34`](https://docs.rs/crate/futures/0.3.34) | All three | Normal graph | rmcp | An implementation of futures and streams featuring zero allocations, composability, and iterator-like interfaces. |
| P1 | [`futures-channel@0.3.34`](https://docs.rs/crate/futures-channel/0.3.34) | All three | Normal graph | monty, monty-types, rmcp + 2 | Channels for asynchronous communication using futures-rs. |
| P1 | [`futures-core@0.3.34`](https://docs.rs/crate/futures-core/0.3.34) | All three | Normal graph | monty, monty-types, rmcp + 2 | The core traits and types in for the `futures` library. |
| P1 | [`futures-executor@0.3.34`](https://docs.rs/crate/futures-executor/0.3.34) | All three | Normal graph | rmcp | Executors for asynchronous tasks based on the futures-rs library. |
| P1 | [`futures-io@0.3.34`](https://docs.rs/crate/futures-io/0.3.34) | All three | Normal graph | monty, monty-types, rmcp + 2 | The `AsyncRead`, `AsyncWrite`, `AsyncSeek`, and `AsyncBufRead` traits for the futures-rs library. |
| P1 | [`futures-macro@0.3.34`](https://docs.rs/crate/futures-macro/0.3.34) | All three | Proc macro | monty, monty-types, rmcp + 2 | The futures-rs procedural macro implementations. |
| P1 | [`futures-sink@0.3.34`](https://docs.rs/crate/futures-sink/0.3.34) | All three | Normal graph | monty, monty-types, rmcp + 2 | The asynchronous `Sink` trait for the futures-rs library. |
| P1 | [`futures-task@0.3.34`](https://docs.rs/crate/futures-task/0.3.34) | All three | Normal graph | monty, monty-types, rmcp + 2 | Tools for working with tasks. |
| P1 | [`futures-util@0.3.34`](https://docs.rs/crate/futures-util/0.3.34) | All three | Normal graph | monty, monty-types, rmcp + 2 | Common utilities and extension traits for the futures-rs library. |
| P1 | [`get-size-derive2@0.11.1`](https://docs.rs/crate/get-size-derive2/0.11.1) | All three | Proc macro | monty | Derives the GetSize trait. |
| P1 | [`get-size2@0.11.1`](https://docs.rs/crate/get-size2/0.11.1) | All three | Normal graph | monty | Determine the size in bytes an object occupies inside RAM. |
| P1 | [`getrandom@0.2.17`](https://docs.rs/crate/getrandom/0.2.17) | All three | Build only | monty | A small cross-platform library for retrieving random data from system source |
| P1 | [`getrandom@0.4.3`](https://docs.rs/crate/getrandom/0.4.3) | All three | Normal graph | monty, rmcp, uuid + 1 | A small cross-platform library for retrieving random data from system source |
| P1 | [`hashbrown@0.17.2`](https://docs.rs/crate/hashbrown/0.17.2) | All three | Normal graph | monty, rmcp, rusqlite + 2 | A Rust port of Google's SwissTable hash map |
| P1 | [`hashlink@0.12.2`](https://docs.rs/crate/hashlink/0.12.2) | All three | Normal graph | rusqlite | HashMap-like containers that hold their key-value pairs in a user controllable order |
| P1 | [`heck@0.5.0`](https://docs.rs/crate/heck/0.5.0) | All three | Normal graph | monty, monty-types, clap | heck is a case conversion library. |
| P1 | [`hybrid-array@0.4.15`](https://docs.rs/crate/hybrid-array/0.4.15) | All three | Normal graph | monty, rmcp | Hybrid typenum-based and const generic array types designed to provide the flexibility of typenum-based expressions while also allowing interoperability and a transition path to const generics |
| P1 | [`icu_collections@2.4.0`](https://docs.rs/crate/icu_collections/2.4.0) | All three | Normal graph | monty | Collection of API for use in ICU libraries. |
| P1 | [`icu_locale_core@2.4.0`](https://docs.rs/crate/icu_locale_core/2.4.0) | All three | Normal graph | monty | API for managing Unicode Language and Locale Identifiers |
| P1 | [`icu_normalizer@2.4.0`](https://docs.rs/crate/icu_normalizer/2.4.0) | All three | Normal graph | monty | API for normalizing text into Unicode Normalization Forms |
| P1 | [`icu_normalizer_data@2.4.0`](https://docs.rs/crate/icu_normalizer_data/2.4.0) | All three | Normal graph | monty | Data for the icu_normalizer crate |
| P1 | [`icu_properties@2.4.0`](https://docs.rs/crate/icu_properties/2.4.0) | All three | Normal graph | monty | Definitions for Unicode properties |
| P1 | [`icu_properties_data@2.4.0`](https://docs.rs/crate/icu_properties_data/2.4.0) | All three | Normal graph | monty | Data for the icu_properties crate |
| P1 | [`icu_provider@2.4.0`](https://docs.rs/crate/icu_provider/2.4.0) | All three | Normal graph | monty | Trait and struct definitions for the ICU data provider |
| P1 | [`ident_case@1.0.1`](https://docs.rs/crate/ident_case/1.0.1) | All three | Normal graph | rmcp | Utility for applying case rules to Rust identifiers. |
| P1 | [`interpolator@0.5.0`](https://docs.rs/crate/interpolator/0.5.0) | All three | Normal graph | monty | runtime format strings, fully compatible with std's macros |
| P1 | [`is-macro@0.3.8`](https://docs.rs/crate/is-macro/0.3.8) | All three | Proc macro | monty | Derive methods for using custom enums like Option / Result |
| P1 | [`itertools@0.15.0`](https://docs.rs/crate/itertools/0.15.0) | All three | Normal graph | monty | Extra iterator adaptors, iterator methods, free functions, and macros. |
| P1 | [`itoa@1.0.19`](https://docs.rs/crate/itoa/1.0.19) | All three | Normal graph | monty, rmcp, serde_json + 1 | Fast integer primitive to string conversion |
| P1 | [`jiff@1.1.0`](https://docs.rs/crate/jiff/1.1.0) | All three | Normal graph | monty, monty-types, rmcp | A date-time library that encourages you to jump into the pit of success. This library is heavily inspired by the Temporal project. |
| P1 | [`jiff-core@1.1.0`](https://docs.rs/crate/jiff-core/1.1.0) | All three | Normal graph | monty, monty-types, rmcp | Low level datetime primitives for the Jiff library. |
| P1 | [`jiter@0.19.0`](https://docs.rs/crate/jiter/0.19.0) | All three | Normal graph | monty | Fast Iterable JSON parser |
| P1 | [`lexical-parse-float@1.0.6`](https://docs.rs/crate/lexical-parse-float/1.0.6) | All three | Normal graph | monty | Efficient parsing of floats from strings. |
| P1 | [`lexical-parse-integer@1.0.6`](https://docs.rs/crate/lexical-parse-integer/1.0.6) | All three | Normal graph | monty | Efficient parsing of integers from strings. |
| P1 | [`lexical-util@1.0.7`](https://docs.rs/crate/lexical-util/1.0.7) | All three | Normal graph | monty | Shared utilities for lexical creates. |
| P1 | [`libm@0.2.16`](https://docs.rs/crate/libm/0.2.16) | All three | Normal graph | monty | libm in pure Rust |
| P1 | [`libsqlite3-sys@0.40.0`](https://docs.rs/crate/libsqlite3-sys/0.40.0) | All three | Normal graph | rusqlite | Native bindings to the libsqlite3 library |
| P1 | [`litemap@0.8.3`](https://docs.rs/crate/litemap/0.8.3) | All three | Normal graph | monty | A key-value Map implementation based on a flat, sorted Vec. |
| P1 | [`lock_api@0.5.0`](https://docs.rs/crate/lock_api/0.5.0) | All three | Normal graph | parking_lot | Wrappers to create fully-featured Mutex and RwLock types. Compatible with no_std. |
| P1 | [`log@0.4.35`](https://docs.rs/crate/log/0.4.35) | All three | Normal graph | monty, monty-types, rmcp + 6 | A lightweight logging facade for Rust |
| P1 | [`manyhow@0.14.1`](https://docs.rs/crate/manyhow/0.14.1) | All three | Normal graph | monty | proc macro error handling à la anyhow x proc-macro-error |
| P1 | [`manyhow-macros@0.14.1`](https://docs.rs/crate/manyhow-macros/0.14.1) | All three | Proc macro | monty | Macro for manyhow |
| P1 | [`memchr@2.8.3`](https://docs.rs/crate/memchr/2.8.3) | All three | Normal graph | monty, monty-types, regex + 9 | Provides extremely fast (uses SIMD on x86_64, aarch64 and wasm32) routines for 1, 2 or 3 byte search and single substring search. |
| P1 | [`minicbor@2.3.1`](https://docs.rs/crate/minicbor/2.3.1) | All three | Normal graph | monty | A small CBOR codec suitable for no_std environments. |
| P1 | [`minicbor-serde@0.7.2`](https://docs.rs/crate/minicbor-serde/0.7.2) | All three | Normal graph | monty | Integrates minicbor with serde. |
| P1 | [`mio@1.2.5`](https://docs.rs/crate/mio/1.2.5) | All three | Normal graph | rmcp, tokio, notify + 1 | Lightweight non-blocking I/O. |
| P1 | [`monty-macros@1.7.0`](https://docs.rs/crate/monty-macros/1.7.0) | All three | Proc macro | monty, monty-types | Procedural macros for the monty Python interpreter. |
| P1 | [`nix@0.31.4`](https://docs.rs/crate/nix/0.31.4) | Linux x64, Linux arm64 | Normal graph | monty, monty-types | Rust friendly bindings to *nix APIs |
| P1 | [`num-bigint@0.4.8`](https://docs.rs/crate/num-bigint/0.4.8) | All three | Normal graph | monty, monty-types | Big integer implementation for Rust |
| P1 | [`num-conv@0.2.2`](https://docs.rs/crate/num-conv/0.2.2) | All three | Normal graph | time, tracing-appender | `num_conv` is a crate to convert between integer types without using `as` casts. This provides better certainty when refactoring, makes the exact behavior of code more explicit, and allows using turbofish syntax. |
| P1 | [`num-integer@0.1.47`](https://docs.rs/crate/num-integer/0.1.47) | All three | Normal graph | monty, monty-types | Integer traits and functions |
| P1 | [`num-traits@0.2.19`](https://docs.rs/crate/num-traits/0.2.19) | All three | Normal graph | monty, monty-types | Numeric traits for generic mathematics |
| P1 | [`object@0.39.1`](https://docs.rs/crate/object/0.39.1) | All three | Build only | monty | A unified interface for reading and writing object file formats. |
| P1 | [`once_cell@1.21.4`](https://docs.rs/crate/once_cell/1.21.4) | All three | Normal graph | monty, rmcp, tempfile + 3 | Single assignment cells and lazy values. |
| P1 | [`ordermap@1.2.2`](https://docs.rs/crate/ordermap/1.2.2) | All three | Normal graph | monty | A hash table with consistent order and fast iteration. |
| P1 | [`parking_lot_core@0.10.0`](https://docs.rs/crate/parking_lot_core/0.10.0) | All three | Normal graph | parking_lot | An advanced API for creating custom synchronization primitives. |
| P1 | [`pastey@0.2.3`](https://docs.rs/crate/pastey/0.2.3) | All three | Proc macro | rmcp | Macros for all your token pasting needs. Successor of paste. |
| P1 | [`percent-encoding@2.3.2`](https://docs.rs/crate/percent-encoding/2.3.2) | All three | Normal graph | rmcp | Percent encoding and decoding |
| P1 | [`phf@0.11.3`](https://docs.rs/crate/phf/0.11.3) | All three | Normal graph | monty | Runtime support for perfect hash function data structures |
| P1 | [`phf@0.13.1`](https://docs.rs/crate/phf/0.13.1) | All three | Normal graph | monty, monty-types | Runtime support for perfect hash function data structures |
| P1 | [`phf@0.14.0`](https://docs.rs/crate/phf/0.14.0) | All three | Normal graph | monty | Runtime support for perfect hash function data structures |
| P1 | [`phf_codegen@0.11.3`](https://docs.rs/crate/phf_codegen/0.11.3) | All three | Build only | monty | Codegen library for PHF types |
| P1 | [`phf_codegen@0.14.0`](https://docs.rs/crate/phf_codegen/0.14.0) | All three | Build only | monty | Codegen library for PHF types |
| P1 | [`phf_generator@0.11.3`](https://docs.rs/crate/phf_generator/0.11.3) | All three | Build only | monty | PHF generation logic |
| P1 | [`phf_generator@0.13.1`](https://docs.rs/crate/phf_generator/0.13.1) | All three | Normal graph | monty, monty-types | PHF generation logic |
| P1 | [`phf_generator@0.14.0`](https://docs.rs/crate/phf_generator/0.14.0) | All three | Build only | monty | PHF generation logic |
| P1 | [`phf_macros@0.13.1`](https://docs.rs/crate/phf_macros/0.13.1) | All three | Proc macro | monty, monty-types | Macros to generate types in the phf crate |
| P1 | [`phf_shared@0.11.3`](https://docs.rs/crate/phf_shared/0.11.3) | All three | Normal graph | monty | Support code shared by PHF libraries |
| P1 | [`phf_shared@0.13.1`](https://docs.rs/crate/phf_shared/0.13.1) | All three | Normal graph | monty, monty-types | Support code shared by PHF libraries |
| P1 | [`phf_shared@0.14.0`](https://docs.rs/crate/phf_shared/0.14.0) | All three | Normal graph | monty | Support code shared by PHF libraries |
| P1 | [`pin-project-lite@0.2.18`](https://docs.rs/crate/pin-project-lite/0.2.18) | All three | Normal graph | monty, monty-types, rmcp + 7 | A lightweight version of pin-project written with declarative macros. |
| P1 | [`pkg-config@0.3.34`](https://docs.rs/crate/pkg-config/0.3.34) | All three | Build only | rusqlite | A library to run the pkg-config system tool at build time in order to be used in Cargo build scripts. |
| P1 | [`potential_utf@0.1.6`](https://docs.rs/crate/potential_utf/0.1.6) | All three | Normal graph | monty | Unvalidated string and character types |
| P1 | [`powerfmt@0.2.1`](https://docs.rs/crate/powerfmt/0.2.1) | All three | Normal graph | time, tracing-appender | `powerfmt` is a library that provides utilities for formatting values. This crate makes it significantly easier to support filling to a minimum width with alignment, avoid heap allocation, and avoid repetitive calculations. |
| P1 | [`ppv-lite86@0.2.21`](https://docs.rs/crate/ppv-lite86/0.2.21) | All three | Build only | monty | Cross-platform cryptography-oriented low-level SIMD library. |
| P1 | [`proc-macro-utils@0.10.0`](https://docs.rs/crate/proc-macro-utils/0.10.0) | All three | Normal graph | monty | low-level utilities on proc-macro and proc-macro2 types |
| P1 | [`proc-macro2@1.0.107`](https://docs.rs/crate/proc-macro2/1.0.107) | All three | Normal graph | monty, monty-types, parking_lot + 20 | A substitute implementation of the compiler's `proc_macro` API to decouple token-based libraries from the procedural macro use case. |
| P1 | [`psm@0.1.32`](https://docs.rs/crate/psm/0.1.32) | All three | Normal graph | monty | Portable Stack Manipulation. stack manipulation and introspection routines |
| P1 | [`quote@1.0.47`](https://docs.rs/crate/quote/1.0.47) | All three | Normal graph | monty, monty-types, parking_lot + 20 | Quasi-quoting macro quote!(...) |
| P1 | [`quote-use@0.9.0`](https://docs.rs/crate/quote-use/0.9.0) | All three | Normal graph | monty | Support `use` in procmacros hygienically |
| P1 | [`quote-use-macros@0.9.0`](https://docs.rs/crate/quote-use-macros/0.9.0) | All three | Proc macro | monty | Support `use` in procmacros hygienically |
| P1 | [`radium@0.7.0`](https://docs.rs/crate/radium/0.7.0) | All three | Normal graph | monty | Portable interfaces for maybe-atomic types |
| P1 | [`rand@0.10.4`](https://docs.rs/crate/rand/0.10.4) | All three | Build only | monty | Random number generators and other randomness functionality. |
| P1 | [`rand@0.8.8`](https://docs.rs/crate/rand/0.8.8) | All three | Build only | monty | Random number generators and other randomness functionality. |
| P1 | [`rand_chacha@0.3.1`](https://docs.rs/crate/rand_chacha/0.3.1) | All three | Build only | monty | ChaCha random number generator |
| P1 | [`rand_core@0.10.1`](https://docs.rs/crate/rand_core/0.10.1) | All three | Build only | monty | Core random number generation traits and tools for implementation. |
| P1 | [`rand_core@0.6.4`](https://docs.rs/crate/rand_core/0.6.4) | All three | Build only | monty | Core random number generator traits and tools for implementation. |
| P1 | [`ref-cast@1.0.27`](https://docs.rs/crate/ref-cast/1.0.27) | All three | Normal graph | rmcp, schemars | Safely cast &T to &U where the struct U contains a single field of type T. |
| P1 | [`ref-cast-impl@1.0.27`](https://docs.rs/crate/ref-cast-impl/1.0.27) | All three | Proc macro | rmcp, schemars | Derive implementation for ref_cast::RefCast. |
| P1 | [`regex-automata@0.4.19`](https://docs.rs/crate/regex-automata/0.4.19) | All three | Normal graph | monty, regex, tracing-appender + 1 | Automata construction and matching using regular expressions. |
| P1 | [`regex-syntax@0.8.12`](https://docs.rs/crate/regex-syntax/0.8.12) | All three | Normal graph | monty, regex, tracing-appender + 1 | A regular expression parser. |
| P1 | [`rmcp-macros@3.12.0`](https://docs.rs/crate/rmcp-macros/3.12.0) | All three | Proc macro | rmcp | Rust SDK for Model Context Protocol macros library |
| P1 | [`ruff_python_ast@0.0.21`](https://docs.rs/crate/ruff_python_ast/0.0.21) | All three | Normal graph | monty | This is an internal component crate of Ruff |
| P1 | [`ruff_python_codegen@0.0.21`](https://docs.rs/crate/ruff_python_codegen/0.0.21) | All three | Normal graph | monty | This is an internal component crate of Ruff |
| P1 | [`ruff_python_literal@0.0.21`](https://docs.rs/crate/ruff_python_literal/0.0.21) | All three | Normal graph | monty | This is an internal component crate of Ruff |
| P1 | [`ruff_python_parser@0.0.21`](https://docs.rs/crate/ruff_python_parser/0.0.21) | All three | Normal graph | monty | This is an internal component crate of Ruff |
| P1 | [`ruff_python_stdlib@0.0.21`](https://docs.rs/crate/ruff_python_stdlib/0.0.21) | All three | Normal graph | monty, monty-types | This is an internal component crate of Ruff |
| P1 | [`ruff_python_trivia@0.0.21`](https://docs.rs/crate/ruff_python_trivia/0.0.21) | All three | Normal graph | monty | This is an internal component crate of Ruff |
| P1 | [`ruff_source_file@0.0.21`](https://docs.rs/crate/ruff_source_file/0.0.21) | All three | Normal graph | monty | This is an internal component crate of Ruff |
| P1 | [`ruff_text_size@0.0.21`](https://docs.rs/crate/ruff_text_size/0.0.21) | All three | Normal graph | monty | This is an internal component crate of Ruff |
| P1 | [`ruff_unicode_names2@0.0.21`](https://docs.rs/crate/ruff_unicode_names2/0.0.21) | All three | Normal graph | monty | This is an internal component crate of Ruff |
| P1 | [`ruff_unicode_names2_generator@0.0.21`](https://docs.rs/crate/ruff_unicode_names2_generator/0.0.21) | All three | Build only | monty | This is an internal component crate of Ruff |
| P1 | [`rustc-hash@2.1.3`](https://docs.rs/crate/rustc-hash/2.1.3) | All three | Normal graph | monty | A speedy, non-cryptographic hashing algorithm used by rustc |
| P1 | [`rustversion@1.0.23`](https://docs.rs/crate/rustversion/1.0.23) | All three | Proc macro | monty, monty-types, rmcp + 2 | Conditional compilation according to rustc compiler version |
| P1 | [`ryu@1.0.23`](https://docs.rs/crate/ryu/1.0.23) | All three | Normal graph | monty | Fast floating point to string conversion |
| P1 | [`safe_arch@1.2.0`](https://docs.rs/crate/safe_arch/1.2.0) | Win x64, Linux x64 | Normal graph | monty | Crate that exposes `core::arch` safely via `#[cfg()]`. |
| P1 | [`schemars_derive@1.2.3`](https://docs.rs/crate/schemars_derive/1.2.3) | All three | Proc macro | rmcp, schemars | Macros for #[derive(JsonSchema)], for use with schemars |
| P1 | [`scopeguard@1.2.0`](https://docs.rs/crate/scopeguard/1.2.0) | All three | Normal graph | parking_lot | A RAII scope guard that will run a given closure when it goes out of scope, even if the code between panics (assuming unwinding panic). Defines the macros `defer!`, `defer_on_unwind!`, `defer_on_success!` as shorthands for guards with one of the implemented strategies. |
| P1 | [`serde_bytes@0.11.19`](https://docs.rs/crate/serde_bytes/0.11.19) | All three | Normal graph | monty, monty-types | Optimized handling of `&[u8]` and `Vec&lt.u8&gt.` for Serde |
| P1 | [`serde_core@1.0.229`](https://docs.rs/crate/serde_core/1.0.229) | All three | Normal graph | monty, monty-types, parking_lot + 12 | Serde traits only, with no support for derive -- use the `serde` crate instead |
| P1 | [`serde_derive@1.0.229`](https://docs.rs/crate/serde_derive/1.0.229) | All three | Proc macro | monty, monty-types, parking_lot + 12 | Macros 1.1 implementation of #[derive(Serialize, Deserialize)] |
| P1 | [`serde_derive_internals@0.30.0`](https://docs.rs/crate/serde_derive_internals/0.30.0) | All three | Normal graph | rmcp, schemars | AST representation used by Serde derive macros. Unstable. |
| P1 | [`serde_spanned@1.1.3`](https://docs.rs/crate/serde_spanned/1.1.3) | All three | Normal graph | toml | Serde-compatible spanned Value |
| P1 | [`sha1@0.11.0`](https://docs.rs/crate/sha1/0.11.0) | All three | Normal graph | monty | SHA-1 hash function |
| P1 | [`sha1_smol@1.0.1`](https://docs.rs/crate/sha1_smol/1.0.1) | All three | Normal graph | rmcp, uuid | Minimal dependency-free implementation of SHA1 for Rust. |
| P1 | [`sha2@0.11.3`](https://docs.rs/crate/sha2/0.11.3) | All three | Normal graph | monty, rmcp | Pure Rust implementation of the SHA-2 hash function family including SHA-224, SHA-256, SHA-384, and SHA-512. |
| P1 | [`shlex@2.0.1`](https://docs.rs/crate/shlex/2.0.1) | All three | Build only | monty, rusqlite | Split a string into shell words, like Python's shlex. |
| P1 | [`signal-hook-registry@1.4.8`](https://docs.rs/crate/signal-hook-registry/1.4.8) | Linux x64, Linux arm64 | Normal graph | rmcp, tokio, pty-process | Backend crate for signal-hook |
| P1 | [`siphasher@1.0.4`](https://docs.rs/crate/siphasher/1.0.4) | All three | Normal graph | monty, monty-types | SipHash-2-4 and SipHash-1-3 keyed hash functions in pure Rust, with 64-bit and 128-bit output and no_std support |
| P1 | [`slab@0.4.12`](https://docs.rs/crate/slab/0.4.12) | All three | Normal graph | monty, monty-types, rmcp + 2 | Pre-allocated storage for a uniform data type |
| P1 | [`smallvec@1.16.6`](https://docs.rs/crate/smallvec/1.16.6) | All three | Normal graph | monty, parking_lot, rusqlite + 2 | 'Small vector' optimization. store up to a small number of items on the stack |
| P1 | [`socket2@0.6.5`](https://docs.rs/crate/socket2/0.6.5) | All three | Normal graph | rmcp, tokio, pty-process | Utilities for handling networking sockets with a maximal amount of configuration possible intended. |
| P1 | [`speedate@0.18.0`](https://docs.rs/crate/speedate/0.18.0) | All three | Normal graph | monty | Fast and simple datetime, date, time and duration parsing |
| P1 | [`stable_deref_trait@1.2.1`](https://docs.rs/crate/stable_deref_trait/1.2.1) | All three | Normal graph | monty | An unsafe marker trait for types like Box and Rc that dereference to a stable address even when moved, and hence can be used with libraries such as owning_ref and rental. |
| P1 | [`stacker@0.1.25`](https://docs.rs/crate/stacker/0.1.25) | All three | Normal graph | monty | A stack growth library useful when implementing deeply recursive algorithms that may accidentally blow the stack. |
| P1 | [`static_assertions@1.1.0`](https://docs.rs/crate/static_assertions/1.1.0) | All three | Normal graph | monty | Compile-time assertions to ensure that invariants are met. |
| P1 | [`strsim@0.11.1`](https://docs.rs/crate/strsim/0.11.1) | All three | Normal graph | rmcp, clap | Implementations of string similarity metrics. Includes Hamming, Levenshtein, OSA, Damerau-Levenshtein, Jaro, Jaro-Winkler, and Sørensen-Dice. |
| P1 | [`strum@0.28.0`](https://docs.rs/crate/strum/0.28.0) | All three | Normal graph | monty, monty-types | Helpful macros for working with enums and strings |
| P1 | [`strum_macros@0.28.0`](https://docs.rs/crate/strum_macros/0.28.0) | All three | Proc macro | monty, monty-types | Helpful macros for working with enums and strings |
| P1 | [`syn@2.0.119`](https://docs.rs/crate/syn/2.0.119) | All three | Normal graph | monty, monty-types, rmcp + 5 | Parser for Rust source code |
| P1 | [`syn@3.0.10`](https://docs.rs/crate/syn/3.0.10) | All three | Normal graph | monty, monty-types, parking_lot + 17 | Parser for Rust source code |
| P1 | [`synstructure@0.14.0`](https://docs.rs/crate/synstructure/0.14.0) | All three | Normal graph | monty | Helper methods and macros for custom derives |
| P1 | [`tap@1.0.1`](https://docs.rs/crate/tap/1.0.1) | All three | Normal graph | monty | Generic extensions for tapping values in Rust |
| P1 | [`thin-vec@0.2.21`](https://docs.rs/crate/thin-vec/0.2.21) | All three | Normal graph | monty | A Vec that takes up less space on the stack. |
| P1 | [`thiserror-impl@2.0.21`](https://docs.rs/crate/thiserror-impl/2.0.21) | All three | Proc macro | monty, rmcp, rusqlite + 2 | Implementation detail of the `thiserror` crate |
| P1 | [`time-core@0.1.9`](https://docs.rs/crate/time-core/0.1.9) | All three | Normal graph | time, tracing-appender | This crate is an implementation detail and should not be relied upon directly. |
| P1 | [`time-macros@0.2.32`](https://docs.rs/crate/time-macros/0.2.32) | All three | Proc macro | time, tracing-appender | Procedural macros for the time crate. This crate is an implementation detail and should not be relied upon directly. |
| P1 | [`tinystr@0.8.5`](https://docs.rs/crate/tinystr/0.8.5) | All three | Normal graph | monty | A small ASCII-only bounded length string representation. |
| P1 | [`tinyvec@1.13.3`](https://docs.rs/crate/tinyvec/1.13.3) | All three | Normal graph | monty, rmcp | `tinyvec` provides 100% safe vec-like data structures. |
| P1 | [`tokio-macros@2.7.2`](https://docs.rs/crate/tokio-macros/2.7.2) | All three | Proc macro | rmcp, tokio, pty-process | Tokio's proc macros. |
| P1 | [`tokio-util@0.7.20`](https://docs.rs/crate/tokio-util/0.7.20) | All three | Normal graph | rmcp | Additional utilities for working with Tokio. |
| P1 | [`toml_datetime@1.1.3+spec-1.1.0`](https://docs.rs/crate/toml_datetime/1.1.3+spec-1.1.0) | All three | Normal graph | toml | A TOML-compatible datetime type |
| P1 | [`toml_parser@1.1.7+spec-1.1.0`](https://docs.rs/crate/toml_parser/1.1.7+spec-1.1.0) | All three | Normal graph | toml | Yet another format-preserving TOML parser. |
| P1 | [`toml_writer@1.2.0+spec-1.1.0`](https://docs.rs/crate/toml_writer/1.2.0+spec-1.1.0) | All three | Normal graph | toml | A low-level interface for writing out TOML |
| P1 | [`tracing-attributes@0.1.31`](https://docs.rs/crate/tracing-attributes/0.1.31) | All three | Proc macro | rmcp, tracing, tracing-appender + 1 | Procedural macro attributes for automatically instrumenting functions. |
| P1 | [`tracing-core@0.1.36`](https://docs.rs/crate/tracing-core/0.1.36) | All three | Normal graph | rmcp, tracing, tracing-appender + 1 | Core primitives for application-level tracing. |
| P1 | [`typenum@1.20.1`](https://docs.rs/crate/typenum/1.20.1) | All three | Normal graph | monty, rmcp | Typenum is a Rust library for type-level numbers evaluated at compile time. It currently supports bits, unsigned integers, and signed integers. It also provides a type-level array of type-level numbers, but its implementation is incomplete. |
| P1 | [`unicode-general-category@1.1.0`](https://docs.rs/crate/unicode-general-category/1.1.0) | All three | Normal graph | monty, monty-types, rmcp | Fast lookup of the Unicode General Category property for char |
| P1 | [`unicode-ident@1.0.27`](https://docs.rs/crate/unicode-ident/1.0.27) | All three | Normal graph | monty, monty-types, parking_lot + 20 | Determine whether characters have the XID_Start or XID_Continue properties according to Unicode Standard Annex #31 |
| P1 | [`unicode-normalization@0.1.26`](https://docs.rs/crate/unicode-normalization/0.1.26) | All three | Normal graph | monty, rmcp | This crate provides functions for normalization of Unicode strings, including Canonical and Compatible Decomposition and Recomposition, as described in Unicode Standard Annex #15. |
| P1 | [`unicode_names2@4.0.0`](https://docs.rs/crate/unicode_names2/4.0.0) | All three | Normal graph | monty | Map characters to and from their name given in the Unicode standard. This goes to great lengths to be as efficient as possible in both time and space, with the full bidirectional tables weighing barely 500 KB but still offering O(1)* look-up in both directions. (*more precisely, O(length of name).) |
| P1 | [`unicode_names2_generator@4.0.0`](https://docs.rs/crate/unicode_names2_generator/4.0.0) | All three | Build only | monty | Generates the perfect-hash function used by `unicode_names2`. |
| P1 | [`utf8_iter@1.1.0`](https://docs.rs/crate/utf8_iter/1.1.0) | All three | Normal graph | monty | Iterator by char over potentially-invalid UTF-8 in &[u8] |
| P1 | [`utf_types@1.0.0`](https://docs.rs/crate/utf_types/1.0.0) | All three | Normal graph | monty | Types for UTF-8 and UTF-16 code units and code unit sequences |
| P1 | [`vcpkg@0.2.15`](https://docs.rs/crate/vcpkg/0.2.15) | All three | Build only | rusqlite | A library to find native dependencies in a vcpkg tree at build time in order to be used in Cargo build scripts. |
| P1 | [`version_check@0.9.5`](https://docs.rs/crate/version_check/0.9.5) | All three | Build only | monty | Tiny crate to check the version of the installed/running rustc. |
| P1 | [`wide@1.7.1`](https://docs.rs/crate/wide/1.7.1) | All three | Normal graph | monty | A crate to help you go wide. |
| P1 | [`windows-collections@0.101.0`](https://docs.rs/crate/windows-collections/0.101.0) | Win x64 | Normal graph | windows | Windows collection types |
| P1 | [`windows-core@0.101.0`](https://docs.rs/crate/windows-core/0.101.0) | Win x64 | Normal graph | windows | Core type support for COM and Windows |
| P1 | [`windows-future@0.101.0`](https://docs.rs/crate/windows-future/0.101.0) | Win x64 | Normal graph | windows | Windows async types |
| P1 | [`windows-implement@0.101.0`](https://docs.rs/crate/windows-implement/0.101.0) | Win x64 | Proc macro | windows | The implement macro for the Windows crates |
| P1 | [`windows-interface@0.101.0`](https://docs.rs/crate/windows-interface/0.101.0) | Win x64 | Proc macro | windows | The interface macro for the Windows crates |
| P1 | [`windows-link@0.101.0`](https://docs.rs/crate/windows-link/0.101.0) | Win x64 | Normal graph | windows, windows-sys | Linking for Windows |
| P1 | [`windows-link@0.2.1`](https://docs.rs/crate/windows-link/0.2.1) | Win x64 | Normal graph | monty, parking_lot, rmcp + 8 | Linking for Windows |
| P1 | [`windows-numerics@0.101.0`](https://docs.rs/crate/windows-numerics/0.101.0) | Win x64 | Normal graph | windows | Windows numeric types |
| P1 | [`windows-reference@0.101.0`](https://docs.rs/crate/windows-reference/0.101.0) | Win x64 | Normal graph | windows | Windows reference type |
| P1 | [`windows-result@0.101.0`](https://docs.rs/crate/windows-result/0.101.0) | Win x64 | Normal graph | windows | Windows error handling |
| P1 | [`windows-strings@0.101.0`](https://docs.rs/crate/windows-strings/0.101.0) | Win x64 | Normal graph | windows | Windows string types |
| P1 | [`windows-sys@0.61.2`](https://docs.rs/crate/windows-sys/0.61.2) | Win x64 | Normal graph | monty, rmcp, tokio + 7 | Rust for Windows |
| P1 | [`windows-threading@0.101.0`](https://docs.rs/crate/windows-threading/0.101.0) | Win x64 | Normal graph | windows | Windows threading |
| P1 | [`windows-time@0.101.0`](https://docs.rs/crate/windows-time/0.101.0) | Win x64 | Normal graph | windows | Windows time types |
| P1 | [`winnow@1.0.5`](https://docs.rs/crate/winnow/1.0.5) | All three | Normal graph | toml | A byte-oriented, zero-copy, parser combinators library |
| P1 | [`writeable@0.6.4`](https://docs.rs/crate/writeable/0.6.4) | All three | Normal graph | monty | A more efficient alternative to fmt::Display |
| P1 | [`wyz@0.5.1`](https://docs.rs/crate/wyz/0.5.1) | All three | Normal graph | monty | myrrlyn’s utility collection |
| P1 | [`yoke@0.8.4`](https://docs.rs/crate/yoke/0.8.4) | All three | Normal graph | monty | Abstraction allowing borrowed data to be carried along with the backing data it borrows from |
| P1 | [`yoke-derive@0.8.4`](https://docs.rs/crate/yoke-derive/0.8.4) | All three | Proc macro | monty | Custom derive for the yoke crate |
| P1 | [`zerocopy@0.8.66`](https://docs.rs/crate/zerocopy/0.8.66) | All three | Normal graph | monty | Zerocopy makes zero-cost memory manipulation effortless. We write "unsafe" so you don't have to. |
| P1 | [`zerofrom@0.1.8`](https://docs.rs/crate/zerofrom/0.1.8) | All three | Normal graph | monty | ZeroFrom trait for constructing |
| P1 | [`zerofrom-derive@0.1.8`](https://docs.rs/crate/zerofrom-derive/0.1.8) | All three | Proc macro | monty | Custom derive for the zerofrom crate |
| P1 | [`zerotrie@0.2.5`](https://docs.rs/crate/zerotrie/0.2.5) | All three | Normal graph | monty | A data structure that efficiently maps strings to integers |
| P1 | [`zerovec@0.11.9`](https://docs.rs/crate/zerovec/0.11.9) | All three | Normal graph | monty | Zero-copy vector backed by a byte array |
| P1 | [`zerovec-derive@0.11.7`](https://docs.rs/crate/zerovec-derive/0.11.7) | All three | Proc macro | monty | Custom derive for the zerovec crate |
| P1 | [`zmij@1.0.23`](https://docs.rs/crate/zmij/1.0.23) | All three | Normal graph | monty, rmcp, serde_json + 1 | A double-to-string conversion algorithm based on Schubfach and xjb |
| P2 | [`anstream@1.0.0`](https://docs.rs/crate/anstream/1.0.0) | All three | Normal graph | clap | IO stream adapters for writing colored text that will gracefully degrade according to your terminal's capabilities. |
| P2 | [`anstyle@1.0.14`](https://docs.rs/crate/anstyle/1.0.14) | All three | Normal graph | clap | ANSI text styling |
| P2 | [`anstyle-parse@1.0.0`](https://docs.rs/crate/anstyle-parse/1.0.0) | All three | Normal graph | clap | Parse ANSI Style Escapes |
| P2 | [`anstyle-query@1.1.5`](https://docs.rs/crate/anstyle-query/1.1.5) | All three | Normal graph | clap | Look up colored console capabilities |
| P2 | [`anstyle-wincon@3.0.11`](https://docs.rs/crate/anstyle-wincon/3.0.11) | Win x64 | Normal graph | clap | Styling legacy Windows terminals |
| P2 | [`anyhow@1.0.105`](https://docs.rs/crate/anyhow/1.0.105) | Win x64 | Normal graph | portable-pty | Flexible concrete Error type built on std::error::Error |
| P2 | [`bitflags@1.3.2`](https://docs.rs/crate/bitflags/1.3.2) | Win x64 | Normal graph | portable-pty | A macro to generate structures which behave like bitflags. |
| P2 | [`cfg_aliases@0.1.1`](https://docs.rs/crate/cfg_aliases/0.1.1) | Win x64 | Build only | portable-pty | A tiny utility to help save you a lot of effort with long winded `#[cfg()]` checks. |
| P2 | [`clap_builder@4.6.10`](https://docs.rs/crate/clap_builder/4.6.10) | All three | Normal graph | clap | A simple to use, efficient, and full-featured Command Line Argument Parser |
| P2 | [`clap_derive@4.6.9`](https://docs.rs/crate/clap_derive/4.6.9) | All three | Proc macro | clap | Parse command line argument by defining a struct, derive crate. |
| P2 | [`clap_lex@1.1.2`](https://docs.rs/crate/clap_lex/1.1.2) | All three | Normal graph | clap | Minimal, flexible command line parser |
| P2 | [`colorchoice@1.0.5`](https://docs.rs/crate/colorchoice/1.0.5) | All three | Normal graph | clap | Global override of color control |
| P2 | [`downcast-rs@1.2.1`](https://docs.rs/crate/downcast-rs/1.2.1) | Win x64 | Normal graph | portable-pty | Trait object downcasting support using only safe Rust. It supports type parameters, associated types, and type constraints. |
| P2 | [`filedescriptor@0.8.3`](https://docs.rs/crate/filedescriptor/0.8.3) | Win x64 | Normal graph | portable-pty | More ergonomic wrappers around RawFd and RawHandle |
| P2 | [`inotify@0.11.5`](https://docs.rs/crate/inotify/0.11.5) | Linux x64, Linux arm64 | Normal graph | notify | Idiomatic wrapper for inotify |
| P2 | [`inotify-sys@0.1.8`](https://docs.rs/crate/inotify-sys/0.1.8) | Linux x64, Linux arm64 | Normal graph | notify | inotify bindings for the Rust programming language |
| P2 | [`is_terminal_polyfill@1.70.2`](https://docs.rs/crate/is_terminal_polyfill/1.70.2) | All three | Normal graph | clap | Polyfill for `is_terminal` stdlib feature for use with older MSRVs |
| P2 | [`lazy_static@1.5.1`](https://docs.rs/crate/lazy_static/1.5.1) | All three | Normal graph | portable-pty, tracing-appender, tracing-subscriber | A macro for declaring lazily evaluated statics in Rust. |
| P2 | [`linux-raw-sys@0.12.1`](https://docs.rs/crate/linux-raw-sys/0.12.1) | Linux x64, Linux arm64 | Normal graph | pty-process, tempfile | Generated bindings for Linux's userspace API |
| P2 | [`nix@0.28.0`](https://docs.rs/crate/nix/0.28.0) | Win x64 | Normal graph | portable-pty | Rust friendly bindings to *nix APIs |
| P2 | [`notify-types@2.3.1`](https://docs.rs/crate/notify-types/2.3.1) | All three | Normal graph | notify | Types used by the notify crate |
| P2 | [`once_cell_polyfill@1.70.2`](https://docs.rs/crate/once_cell_polyfill/1.70.2) | Win x64 | Normal graph | clap | Polyfill for `OnceCell` stdlib feature for use with older MSRVs |
| P2 | [`rustix@1.1.6`](https://docs.rs/crate/rustix/1.1.6) | Linux x64, Linux arm64 | Normal graph | pty-process, tempfile | Safe Rust bindings to POSIX/Unix/Linux/Winsock-like syscalls |
| P2 | [`same-file@1.0.6`](https://docs.rs/crate/same-file/1.0.6) | All three | Normal graph | notify | A simple crate for determining whether two file paths point to the same file. |
| P2 | [`serial2@0.2.39`](https://docs.rs/crate/serial2/0.2.39) | Win x64 | Normal graph | portable-pty | Cross platform serial ports |
| P2 | [`shared_library@0.1.9`](https://docs.rs/crate/shared_library/0.1.9) | Win x64 | Normal graph | portable-pty | Easily bind to and load shared libraries |
| P2 | [`shell-words@1.1.1`](https://docs.rs/crate/shell-words/1.1.1) | Win x64 | Normal graph | portable-pty | Process command line according to parsing rules of UNIX shell |
| P2 | [`thiserror@1.0.69`](https://docs.rs/crate/thiserror/1.0.69) | Win x64 | Normal graph | portable-pty | derive(Error) |
| P2 | [`thiserror-impl@1.0.69`](https://docs.rs/crate/thiserror-impl/1.0.69) | Win x64 | Proc macro | portable-pty | Implementation detail of the `thiserror` crate |
| P2 | [`utf8parse@0.2.2`](https://docs.rs/crate/utf8parse/0.2.2) | All three | Normal graph | clap | Table-driven UTF-8 parser |
| P2 | [`walkdir@2.5.1`](https://docs.rs/crate/walkdir/2.5.1) | All three | Normal graph | notify | Recursively walk a directory. |
| P2 | [`winapi@0.3.9`](https://docs.rs/crate/winapi/0.3.9) | Win x64 | Normal graph | portable-pty | Raw FFI bindings for all of Windows API. |
| P2 | [`winapi-util@0.1.11`](https://docs.rs/crate/winapi-util/0.1.11) | Win x64 | Normal graph | notify | A dumping ground for high level safe wrappers over windows-sys. |
| P2 | [`winreg@0.10.1`](https://docs.rs/crate/winreg/0.10.1) | Win x64 | Normal graph | portable-pty | Rust bindings to MS Windows Registry API |
| P2 | [`xxhash-rust@0.8.21`](https://docs.rs/crate/xxhash-rust/0.8.21) | All three | Normal graph | notify | Hashes file contents for Notify's polling watcher. TC uses the native watcher and its own polling fallback. |
| P3 | [`crossbeam-channel@0.5.17`](https://docs.rs/crate/crossbeam-channel/0.5.17) | All three | Normal graph | tracing-appender | Multi-producer multi-consumer channels for message passing |
| P3 | [`crossbeam-utils@0.8.23`](https://docs.rs/crate/crossbeam-utils/0.8.23) | All three | Normal graph | tracing-appender | Utilities for concurrent programming |
| P3 | [`matchers@0.2.0`](https://docs.rs/crate/matchers/0.2.0) | All three | Normal graph | tracing-appender, tracing-subscriber | Regex matching on character and byte streams. |
| P3 | [`nu-ansi-term@0.50.3`](https://docs.rs/crate/nu-ansi-term/0.50.3) | All three | Normal graph | tracing-appender, tracing-subscriber | Library for ANSI terminal colors and styles (bold, underline) |
| P3 | [`sharded-slab@0.1.7`](https://docs.rs/crate/sharded-slab/0.1.7) | All three | Normal graph | tracing-appender, tracing-subscriber | A lock-free concurrent slab. |
| P3 | [`symlink@0.1.0`](https://docs.rs/crate/symlink/0.1.0) | All three | Normal graph | tracing-appender | Create symlinks in a cross-platform manner |
| P3 | [`thread_local@1.1.10`](https://docs.rs/crate/thread_local/1.1.10) | All three | Normal graph | tracing-appender, tracing-subscriber | Per-object thread-local storage |
| P3 | [`tracing-log@0.2.0`](https://docs.rs/crate/tracing-log/0.2.0) | All three | Normal graph | tracing-appender, tracing-subscriber | Provides compatibility between `tracing` and the `log` crate. |
| P4 | [`bumpalo@3.20.4`](https://docs.rs/crate/bumpalo/3.20.4) | Other targets or features | Outside default builds | monty, monty-types, rmcp + 2 | A fast bump allocation arena for Rust. |
| P4 | [`jiff-static@1.1.0`](https://docs.rs/crate/jiff-static/1.1.0) | Other targets or features | Proc macro | monty, monty-types, rmcp | Create static TimeZone values for Jiff (useful in core-only environments). |
| P4 | [`js-sys@0.3.107`](https://docs.rs/crate/js-sys/0.3.107) | Other targets or features | Outside default builds | monty, monty-types, rmcp + 2 | Bindings for all JS global objects and functions in all JS environments like Node.js and browsers, built on `#[wasm_bindgen]` using the `wasm-bindgen` crate. |
| P4 | [`kqueue@1.2.1`](https://docs.rs/crate/kqueue/1.2.1) | Other targets or features | Outside default builds | notify | kqueue interface for BSDs |
| P4 | [`kqueue-sys@1.1.2`](https://docs.rs/crate/kqueue-sys/1.1.2) | Other targets or features | Outside default builds | notify | Low-level kqueue interface for BSDs |
| P4 | [`objc2-core-foundation@0.3.2`](https://docs.rs/crate/objc2-core-foundation/0.3.2) | Other targets or features | Outside default builds | notify | Bindings to the CoreFoundation framework |
| P4 | [`objc2-core-services@0.3.2`](https://docs.rs/crate/objc2-core-services/0.3.2) | Other targets or features | Outside default builds | notify | Bindings to the CoreServices framework |
| P4 | [`portable-atomic@1.15.0`](https://docs.rs/crate/portable-atomic/1.15.0) | Other targets or features | Outside default builds | monty, monty-types, rmcp | Portable atomic types including support for 128-bit atomics, atomic float, etc. |
| P4 | [`portable-atomic-util@0.2.8`](https://docs.rs/crate/portable-atomic-util/0.2.8) | Other targets or features | Outside default builds | monty, monty-types, rmcp | Synchronization primitives built with portable-atomic. |
| P4 | [`pyo3@0.30.1`](https://docs.rs/crate/pyo3/0.30.1) | Other targets or features | Outside default builds | monty | Bindings to Python interpreter |
| P4 | [`pyo3-build-config@0.30.1`](https://docs.rs/crate/pyo3-build-config/0.30.1) | Other targets or features | Outside default builds | monty | Build configuration for the PyO3 ecosystem |
| P4 | [`pyo3-ffi@0.30.1`](https://docs.rs/crate/pyo3-ffi/0.30.1) | Other targets or features | Outside default builds | monty | Python-API bindings for the PyO3 ecosystem |
| P4 | [`pyo3-macros@0.30.1`](https://docs.rs/crate/pyo3-macros/0.30.1) | Other targets or features | Proc macro | monty | Proc macros for PyO3 package |
| P4 | [`pyo3-macros-backend@0.30.1`](https://docs.rs/crate/pyo3-macros-backend/0.30.1) | Other targets or features | Outside default builds | monty | Code generation for PyO3 package |
| P4 | [`r-efi@6.0.0`](https://docs.rs/crate/r-efi/6.0.0) | Other targets or features | Outside default builds | monty, rmcp, uuid + 1 | UEFI Reference Specification Protocol Constants and Definitions |
| P4 | [`redox_syscall@0.9.5`](https://docs.rs/crate/redox_syscall/0.9.5) | Other targets or features | Outside default builds | parking_lot | A Rust library to access raw Redox system calls |
| P4 | [`rsqlite-vfs@0.2.0`](https://docs.rs/crate/rsqlite-vfs/0.2.0) | Other targets or features | Outside default builds | rusqlite | Helping to implement SQLite VFS. |
| P4 | [`sqlite-wasm-rs@0.6.3`](https://docs.rs/crate/sqlite-wasm-rs/0.6.3) | Other targets or features | Outside default builds | rusqlite | `wasm32-unknown-unknown` bindings to the libsqlite3 library. |
| P4 | [`target-lexicon@0.13.6`](https://docs.rs/crate/target-lexicon/0.13.6) | Other targets or features | Outside default builds | monty | LLVM target triple types |
| P4 | [`tokio-stream@0.1.19`](https://docs.rs/crate/tokio-stream/0.1.19) | Other targets or features | Outside default builds | rmcp | Utilities to work with `Stream` and `tokio`. |
| P4 | [`valuable@0.1.1`](https://docs.rs/crate/valuable/0.1.1) | Other targets or features | Outside default builds | rmcp, tracing, tracing-appender + 1 | Object-safe value inspection, used to pass un-typed structured data across trait-object boundaries. |
| P4 | [`wasi@0.11.1+wasi-snapshot-preview1`](https://docs.rs/crate/wasi/0.11.1+wasi-snapshot-preview1) | Other targets or features | Outside default builds | monty, rmcp, tokio + 2 | Experimental WASI API bindings for Rust |
| P4 | [`wasm-bindgen@0.2.130`](https://docs.rs/crate/wasm-bindgen/0.2.130) | Other targets or features | Outside default builds | monty, monty-types, rmcp + 2 | Easy support for interacting between JS and Rust. |
| P4 | [`wasm-bindgen-macro@0.2.130`](https://docs.rs/crate/wasm-bindgen-macro/0.2.130) | Other targets or features | Proc macro | monty, monty-types, rmcp + 2 | Definition of the `#[wasm_bindgen]` attribute, an internal dependency |
| P4 | [`wasm-bindgen-macro-support@0.2.130`](https://docs.rs/crate/wasm-bindgen-macro-support/0.2.130) | Other targets or features | Outside default builds | monty, monty-types, rmcp + 2 | Implementation APIs for the `#[wasm_bindgen]` attribute |
| P4 | [`wasm-bindgen-shared@0.2.130`](https://docs.rs/crate/wasm-bindgen-shared/0.2.130) | Other targets or features | Outside default builds | monty, monty-types, rmcp + 2 | Shared support between wasm-bindgen and wasm-bindgen cli, an internal dependency. |
| P4 | [`web-time@1.1.0`](https://docs.rs/crate/web-time/1.1.0) | Other targets or features | Outside default builds | monty, monty-types | Drop-in replacement for std::time for Wasm in browsers |
| P4 | [`winapi-i686-pc-windows-gnu@0.4.0`](https://docs.rs/crate/winapi-i686-pc-windows-gnu/0.4.0) | Other targets or features | Outside default builds | portable-pty | Import libraries for the i686-pc-windows-gnu target. Please don't use this crate directly, depend on winapi instead. |
| P4 | [`winapi-x86_64-pc-windows-gnu@0.4.0`](https://docs.rs/crate/winapi-x86_64-pc-windows-gnu/0.4.0) | Other targets or features | Outside default builds | portable-pty | Import libraries for the x86_64-pc-windows-gnu target. Please don't use this crate directly, depend on winapi instead. |
| P4 | [`zerocopy-derive@0.8.66`](https://docs.rs/crate/zerocopy-derive/0.8.66) | Other targets or features | Proc macro | monty | Custom derive for traits from the zerocopy crate |

</details>
