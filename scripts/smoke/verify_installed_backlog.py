# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
import argparse
import ctypes
import json
import os
import queue
import shutil
import socket
import subprocess
import tempfile
import threading
import time
from contextlib import ExitStack, contextmanager
from pathlib import Path


WINDOWS = os.name == "nt"
NODE = shutil.which("node")
MCP_REVISION = "2026-07-28"
TOOLS = {"code_execute", "code_search", "status"}
MARKER = """
const fs = require('node:fs');
const [file, run, delay, output] = process.argv.slice(1);
fs.appendFileSync(file, JSON.stringify({run, pid: process.pid, start_ms: Date.now()}) + '\\n');
setTimeout(() => {
    if (Number(delay) > 0) {
        fs.appendFileSync(file, JSON.stringify({run, final_ms: Date.now()}) + '\\n');
    }
    console.log(output);
}, Number(delay));
"""


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


class Package:
    def __init__(self, root, version):
        self.version = version
        prefix = root / version
        native = f"@terminal-commander/{'windows' if WINDOWS else 'linux'}-x64"
        lock = read_json(prefix / "package-lock.json")["packages"]
        self.artifacts = {}
        self.bin = prefix / "node_modules" / native / "bin"
        wrapper = prefix / "node_modules" / "terminal-commander"
        for name in ("terminal-commander", native):
            entry = lock[f"node_modules/{name}"]
            manifest = read_json(prefix / "node_modules" / name / "package.json")
            check(manifest["version"] == entry["version"] == version, f"wrong version: {name}")
            check(entry["resolved"].startswith("https://registry.npmjs.org/"), f"unexpected source: {name}")
            self.artifacts[name] = {key: entry[key] for key in ("version", "resolved", "integrity")}
        launcher = wrapper / read_json(wrapper / "package.json")["bin"]["terminal-commander"]
        commands = ([NODE, str(launcher)], *([self.binary(name)] for name in (
            "terminal-commander", "terminal-commanderd", "terminal-commander-mcp"
        )))
        for argv in commands:
            output = subprocess.check_output([*argv, "--version"], text=True, timeout=5).strip()
            check(output.splitlines()[0].rsplit(maxsplit=1)[-1] == version, f"{argv} returned {output}")

    def binary(self, name):
        return str(self.bin / (name + (".exe" if WINDOWS else "")))


def elapsed_ms(start):
    return round((time.monotonic() - start) * 1000, 3)


def stop_owned(child):
    if child.poll() is None:
        child.kill()
    child.wait(timeout=5)


def wait_child_exit(pid):
    if WINDOWS:
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = (ctypes.c_ulong, ctypes.c_int, ctypes.c_ulong)
        kernel.OpenProcess.restype = ctypes.c_void_p
        kernel.WaitForSingleObject.argtypes = (ctypes.c_void_p, ctypes.c_ulong)
        kernel.CloseHandle.argtypes = (ctypes.c_void_p,)
        handle = kernel.OpenProcess(0x00100000, False, pid)
        if not handle:
            check(ctypes.get_last_error() == 87, f"could not verify child exit: {pid}")
            return
        try:
            check(kernel.WaitForSingleObject(handle, 7000) == 0, f"owned child still running: {pid}")
        finally:
            kernel.CloseHandle(handle)
        return
    status = Path(f"/proc/{pid}/stat")
    deadline = time.monotonic() + 7
    while time.monotonic() < deadline:
        try:
            if status.read_text().rsplit(")", 1)[1].split()[0] in ("Z", "X"):
                return
        except FileNotFoundError:
            return
        time.sleep(0.05)
    raise RuntimeError(f"owned child still running: {pid}")


def endpoint_accepts(endpoint):
    try:
        if WINDOWS:
            os.close(os.open(endpoint, os.O_RDWR | os.O_BINARY))
        else:
            with socket.socket(socket.AF_UNIX) as probe:
                probe.settimeout(0.1)
                probe.connect(endpoint)
        return True
    except OSError:
        return False


class Mcp:
    def __init__(self, child, revision):
        self.child = child
        self.revision = revision
        self.lines = queue.Queue()
        self.request_id = 0
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.child.stdout:
            self.lines.put(line)
        self.lines.put(None)

    def rpc(self, method, params):
        self.request_id += 1
        metadata = {
            "io.modelcontextprotocol/protocolVersion": self.revision,
            "io.modelcontextprotocol/clientCapabilities": {},
            "io.modelcontextprotocol/clientInfo": {"name": "installed-backlog-fixture", "version": "1"},
        }
        message = {
            "jsonrpc": "2.0", "method": method, "id": self.request_id,
            "params": {**params, "_meta": metadata},
        }
        self.child.stdin.write(json.dumps(message) + "\n")
        self.child.stdin.flush()
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            try:
                line = self.lines.get(timeout=deadline - time.monotonic())
            except queue.Empty:
                break
            check(line is not None, f"MCP disconnected during {method}")
            message = json.loads(line)
            if message.get("id") == self.request_id:
                return message
        raise RuntimeError(f"MCP timed out during {method}")

    def discover(self):
        response = self.rpc("server/discover", {})
        result = response["result"]
        check(result["resultType"] == "complete" and self.revision in result["supportedVersions"],
              f"revision not advertised: {self.revision}")
        return {
            "request_revision": self.revision,
            "supported_versions": result["supportedVersions"],
            "server_info": result["_meta"]["io.modelcontextprotocol/serverInfo"],
        }

    def code(self, operation, **kwargs):
        source = f"{operation}({', '.join(f'{key}={value!r}' for key, value in kwargs.items())})"
        response = self.rpc("tools/call", {"name": "code_execute", "arguments": {"code": source}})
        result = response["result"]
        check(not result.get("isError"), f"MCP tool error: {result}")
        return json.loads(result["content"][0]["text"])


def value(envelope):
    check(envelope["status"] == "ok", f"Code Mode error: {envelope}")
    return envelope["value"]


class Fixture:
    def __init__(self, directory, scope):
        self.scope = scope
        self.directory = directory
        self.state = directory / "state"
        self.endpoint = str(directory / "tc.sock")
        if WINDOWS:
            self.endpoint = rf"\\.\pipe\tc-installed-{directory.name}"
        self.env = {key: val for key, val in os.environ.items() if not key.upper().startswith("TC_")}
        self.env.update(TC_SOCKET=self.endpoint, TC_DATA=str(self.state), TC_IDLE_TTL_SECS="0")
        if not WINDOWS:
            self.env.update(HOME=str(directory), XDG_CONFIG_HOME=str(directory / "config"),
                            XDG_DATA_HOME=str(directory / "data"), XDG_STATE_HOME=str(directory / "xdg-state"))

    def spawn(self, argv, **kwargs):
        child = subprocess.Popen(
            argv, env=self.env, encoding="utf-8", stderr=subprocess.DEVNULL, **kwargs
        )
        self.scope.callback(stop_owned, child)
        return child

    def daemon(self, package):
        started = time.monotonic()
        child = self.spawn(
            [package.binary("terminal-commanderd"), "start", "--data-dir", str(self.state)],
            stdout=subprocess.DEVNULL,
        )
        deadline = started + 10
        while time.monotonic() < deadline:
            check(child.poll() is None, f"daemon exited during startup: {child.returncode}")
            if endpoint_accepts(self.endpoint):
                health = json.loads(subprocess.check_output(
                    [package.binary("terminal-commander"), "q", "health"], env=self.env,
                    text=True, timeout=3,
                ))
                check(health.get("version") == package.version, f"wrong daemon on endpoint: {health}")
                return child, {"pid": child.pid, "startup_ms": elapsed_ms(started), "health": health}
            time.sleep(0.05)
        raise RuntimeError("daemon never served the isolated endpoint")

    def adapter(self, package, revision=MCP_REVISION):
        started = time.monotonic()
        child = self.spawn(
            [package.binary("terminal-commander-mcp"), "--socket", self.endpoint,
             "--state-dir", str(self.state), "--daemon-binary", package.binary("terminal-commanderd")],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        )
        mcp = Mcp(child, revision)
        discovery = mcp.discover()
        check(discovery["server_info"]["version"] == package.version, f"unexpected adapter identity: {discovery}")
        return mcp, {"pid": child.pid, "startup_ms": elapsed_ms(started), "discovery": discovery}


@contextmanager
def isolated_fixture():
    with tempfile.TemporaryDirectory(prefix="tcbacklog-") as directory, ExitStack() as scope:
        yield Fixture(Path(directory), scope)
    check(not Path(directory).exists(), f"could not remove fixture directory: {directory}")


def start(adapter, file, run, delay, wait_ms, output="tc-ok"):
    return adapter.code(
        "run_and_watch", argv=[NODE, "-e", MARKER, str(file), run, str(delay), output],
        wait_ms=wait_ms, rules=[{"pattern": f"^{output}$"}], max_signals=10, wait_until="exit",
    )


def marker_rows(file):
    if not file.exists():
        return []
    return [json.loads(line) for line in file.read_text(encoding="utf-8").splitlines()]


def terminal(body):
    check(body["state"] == "exited" and body["exit_code"] == 0
          and body["outcome_trust"] == "observed" and not body.get("pipeline_exit_masked"),
          f"missing observed unmasked exit 0: {body}")


def restart(before, after):
    with isolated_fixture() as fixture:
        stop, first = fixture.daemon(before)
        adapter, original = fixture.adapter(before)
        names = {tool["name"] for tool in adapter.rpc("tools/list", {})["result"]["tools"]}
        check(names == TOOLS, f"fixture must exercise default Code Mode: {names}")
        pre = value(start(adapter, fixture.directory / "finished", "pre", 0, 5000))
        terminal(pre)
        live_file = fixture.directory / "interrupted"
        interrupted = value(start(adapter, live_file, "interrupted", 4000, 700))
        check(interrupted["state"] == "running" and len(marker_rows(live_file)) == 1, str(interrupted))
        interrupted_pid = marker_rows(live_file)[0]["pid"]
        fixture.scope.callback(wait_child_exit, interrupted_pid)
        stop_owned(stop)
        replacement, second = fixture.daemon(after)
        check(first["pid"] != second["pid"], "replacement daemon PID was unchanged")
        check(adapter.child.poll() is None, "original adapter exited during daemon replacement")
        file = fixture.directory / "after"
        started = time.monotonic()
        observed = start(adapter, file, "post", 0, 5000)
        post_ms = elapsed_ms(started)
        lost = adapter.code("command_status", job_id=interrupted["job_id"])
        restored = adapter.code("command_status", job_id=pre["job_id"])
        identity = value(adapter.code("health"))
        row = {
            "adapter": original, "adapter_pid_after": adapter.child.pid,
            "before": first, "replacement": second, "post_health": identity,
            "post_call_ms": post_ms, "post_call": observed, "marker_rows": marker_rows(file),
            "finished_job": {"id": pre["job_id"], "after": restored},
            "interrupted_job": {"id": interrupted["job_id"], "child_pid": interrupted_pid, "after": lost},
        }
        if before.version != after.version:
            stop_owned(adapter.child)
            fresh, fresh_identity = fixture.adapter(after)
            recovered_file = fixture.directory / "recovered"
            row["reopened"] = {
                "adapter": fresh_identity, "work": start(fresh, recovered_file, "reopened", 0, 5000),
                "marker_rows": marker_rows(recovered_file),
                "finished_job": fresh.code("command_status", job_id=pre["job_id"]),
                "interrupted_job": fresh.code("command_status", job_id=interrupted["job_id"]),
            }
        else:
            check(adapter.child.poll() is None, "original adapter exited during the post-restart call")
        check(replacement.poll() is None, "owned replacement lost before verification")
    row["cleanup"] = "owned adapters, daemons and interrupted child exited; unique endpoint and state removed"
    return row


def timing(package, rounds):
    with isolated_fixture() as fixture:
        _, daemon = fixture.daemon(package)
        adapter, server = fixture.adapter(package)
        rows = []
        for round_number in range(1, rounds + 1):
            for requested in (1000, 2000, 5000):
                run = f"{round_number}-{requested}"
                file = fixture.directory / run
                start_wall_ms = time.time_ns() / 1e6
                started = time.monotonic()
                initial = value(start(adapter, file, run, 3000, requested))
                initial_ms = elapsed_ms(started)
                at_return = marker_rows(file)
                cursor = initial["cursor"]
                signals = list(initial["signals"])
                status = initial
                waits = []
                deadline = started + 10
                while status["state"] == "running":
                    check(time.monotonic() < deadline, f"follow-up timed out: {initial['job_id']}")
                    waited = value(adapter.code(
                        "bucket_wait", bucket_id=initial["bucket_id"], cursor=cursor,
                        timeout_ms=1000, wake_mode="match",
                    ))
                    cursor = waited["next_cursor"]
                    signals.extend(waited["events"])
                    waits.append(waited)
                    status = value(adapter.code("command_status", job_id=initial["job_id"]))
                status = value(adapter.code("command_status", job_id=initial["job_id"]))
                rows.append({
                    "run": run, "requested_ms": requested, "call_wall_start_ms": start_wall_ms,
                    "effective_wait_ms": min(requested, initial["wait_cap_ms"]),
                    "call_elapsed_ms": initial_ms, "initial": initial, "markers_at_return": at_return,
                    "markers": marker_rows(file), "final_cursor": cursor,
                    "final_signals": signals, "followup_waits": waits, "final_status": status,
                    "exit_observed_elapsed_ms": elapsed_ms(started),
                })
    return {
        "daemon": daemon, "adapter": server, "monotonic_resolution_seconds": time.get_clock_info("monotonic").resolution,
        "rows": rows, "cleanup": "owned adapter and daemon reaped; unique endpoint and state removed",
    }


def error_starts_with(envelope, prefix):
    return envelope["status"] == "error" and envelope["error"]["message"].startswith(prefix)


def verify_old_jobs(finished, interrupted):
    reconstructed = value(finished)
    check(reconstructed["restarted"] and reconstructed["outcome_trust"] == "reconstructed"
          and reconstructed["state"] == "exited" and reconstructed["exit_code"] == 0, str(reconstructed))
    check(error_starts_with(interrupted, "JobLost:"), f"missing typed JobLost outcome: {interrupted}")


def verify_restart(rows):
    for row in rows:
        check(row["adapter"]["pid"] == row["adapter_pid_after"], "original adapter PID changed")
        previous = row["before"]["health"]["identity"]
        current = row["replacement"]["health"]["identity"]
        check(row["post_health"]["identity"] == current and previous["instance_id"] != current["instance_id"],
              "post-restart health did not identify a replacement")
        if previous["engine_version"] == current["engine_version"]:
            terminal(value(row["post_call"]))
            check(len(row["marker_rows"]) == 1, f"unexpected execution count: {row['marker_rows']}")
            verify_old_jobs(row["finished_job"]["after"], row["interrupted_job"]["after"])
            continue
        for result in (row["post_call"], row["finished_job"]["after"], row["interrupted_job"]["after"]):
            check(error_starts_with(result, "daemon_version_skew:"), f"unexpected version boundary: {result}")
        check(row["marker_rows"] == [], f"rejected mutation ran: {row['marker_rows']}")
        fresh = row["reopened"]
        terminal(value(fresh["work"]))
        check(len(fresh["marker_rows"]) == 1, f"unexpected recovery execution count: {fresh['marker_rows']}")
        verify_old_jobs(fresh["finished_job"], fresh["interrupted_job"])


def verify_timing(rows):
    for row in rows:
        status = row["final_status"]
        initial = row["initial"]
        terminal(status)
        check(status["job_id"] == initial["job_id"] and row["effective_wait_ms"] == row["requested_ms"],
              f"job identity changed or wait clamped: {row['run']}")
        start, final = row["markers"]
        check("pid" in start and start["run"] == final["run"] == row["run"]
              and final["final_ms"] - start["start_ms"] >= 2950, f"wrong child execution: {row['run']}")
        check([signal["summary"] for signal in row["final_signals"] if signal["kind"] == "match"] == ["tc-ok"],
              f"missing or repeated final match: {row['run']}")
        check(not initial["signals_capped"], f"signal-cap wake: {row['run']}")
        if row["requested_ms"] < 3000:
            check(not initial["complete"] and initial["state"] == "running" and initial["wait_exhausted"]
                  and initial["signal_count"] == 0 and not any("final_ms" in m for m in row["markers_at_return"]),
                  f"short wait did not return a still-running job without a qualifying wake: {row['run']}")
            daemon_elapsed = initial.get("elapsed_ms")
            check(isinstance(daemon_elapsed, int), f"missing daemon wait duration: {row['run']}")
            check(min(daemon_elapsed, row["call_elapsed_ms"]) >= row["effective_wait_ms"] - 100,
                  f"premature exhaustion: {row['run']}, daemon {daemon_elapsed} ms, "
                  f"call {row['call_elapsed_ms']} ms")
        else:
            terminal(initial)
            check(initial["complete"] and not initial["wait_exhausted"], f"completion control failed: {row['run']}")


def main():
    parser = argparse.ArgumentParser(description="Exercise pinned official Terminal Commander npm installs.")
    parser.add_argument("case", choices=("restart", "timing"))
    parser.add_argument("prefix_root", type=Path)
    parser.add_argument("--rounds", type=int, default=3, choices=range(1, 10))
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    check(NODE is not None, "node must be available on PATH")
    current = Package(args.prefix_root.resolve(), "0.5.6")
    evidence = {"platform": "windows-x64" if WINDOWS else "linux-x64", "artifacts": current.artifacts}
    if args.case == "restart":
        prior = Package(args.prefix_root.resolve(), "0.5.5")
        evidence["prior_artifacts"] = prior.artifacts
        evidence["rows"] = [restart(current, current), restart(prior, current)]
    else:
        evidence.update(timing(current, args.rounds))
    with args.output.open("x", encoding="utf-8") as file:
        json.dump(evidence, file, indent=2)
        file.write("\n")
    verify = verify_restart if args.case == "restart" else verify_timing
    verify(evidence["rows"])
    print(f"FIXTURE {args.case} {evidence['platform']} rows={len(evidence['rows'])} {args.output}", flush=True)


if __name__ == "__main__":
    main()
