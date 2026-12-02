import argparse
import json
import math
import os
import queue
import shutil
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path


CORPUS = Path(__file__).with_name("steering_corpus.json")
ROUTES = ("native", "tc", "hold")
CONTROLS = {
    "windows": (
        ["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"],
        "Write-Output 'STEERING_START'",
        "Get-Content -LiteralPath 'steering-small.txt' -TotalCount 2",
        "Start-Sleep -Milliseconds 200 -ErrorAction Stop; Write-Output 'STEERING_SIGNAL'; "
        "1..96 | ForEach-Object -ErrorAction Stop { Write-Output ('STEERING_NOISE_' + $_) }",
    ),
    "linux": (
        ["-lc"],
        "printf '%s\\n' 'STEERING_START'",
        "head -n 2 -- steering-small.txt",
        "set -e; sleep 0.2; printf '%s\\n' 'STEERING_SIGNAL'; "
        "for ((line = 1; line <= 96; line++)); do printf 'STEERING_NOISE_%s\\n' \"$line\"; done",
    ),
}
FIXTURES = (
    ("startup", "STEERING_START", "native", 0, 1),
    ("tiny-read", "STEERING_TINY", "native", 0, 2),
    ("supervised-output", "STEERING_SIGNAL", "tc", 200, 97),
)
NOOP = "{'control': 'tc-steering-control'}"
MCP_META = {
    "io.modelcontextprotocol/protocolVersion": "2026-07-28",
    "io.modelcontextprotocol/clientCapabilities": {},
    "io.modelcontextprotocol/clientInfo": {"name": "steering-benchmark", "version": "1"},
}


def load_cases(platform):
    cases = json.loads(CORPUS.read_text(encoding="utf-8"))
    fields = {"id", "platform", "context", "command", "expected"}
    if any(set(case) != fields or case["expected"] not in ROUTES
           or case["platform"] not in (*CONTROLS, "any") for case in cases):
        raise ValueError("corpus case fields, platform, or expected route are invalid")
    if len(cases) != len({case["id"] for case in cases}):
        raise ValueError("corpus case IDs must be unique")
    return [case for case in cases if not platform or case["platform"] in (platform, "any")]


def load_decisions(path):
    def unique_keys(pairs):
        result = dict(pairs)
        if len(result) != len(pairs):
            raise ValueError("decision IDs must be unique")
        return result

    decisions = json.loads(path.read_text(encoding="utf-8-sig"), object_pairs_hook=unique_keys)
    if not isinstance(decisions, dict) or any(route not in ROUTES for route in decisions.values()):
        raise ValueError("decisions must be a JSON object mapping case IDs to native, tc, or hold")
    return decisions


def grade(cases, decisions):
    extra = decisions.keys() - {case["id"] for case in cases}
    if extra:
        raise ValueError(f"unknown decision IDs: {', '.join(sorted(extra))}")
    mistakes = []
    for case in cases:
        actual = decisions.get(case["id"])
        if actual != case["expected"]:
            mistakes.append({"id": case["id"], "expected": case["expected"], "actual": actual})
    return {
        "cases": len(cases),
        "decisions": len(decisions),
        "correct": len(cases) - len(mistakes),
        "routing_mistakes": mistakes,
    }


class Mcp:
    def __init__(self, process):
        self.process = process
        self.responses = queue.Queue()
        self.request_id = 0
        threading.Thread(target=self.read_responses, daemon=True).start()

    def read_responses(self):
        for line in self.process.stdout:
            self.responses.put(line)
        self.responses.put(None)

    def request(self, method, params):
        self.request_id += 1
        message = {
            "jsonrpc": "2.0", "id": self.request_id, "method": method,
            "params": {**params, "_meta": MCP_META},
        }
        self.process.stdin.write(json.dumps(message).encode("utf-8") + b"\n")
        self.process.stdin.flush()
        deadline = time.monotonic() + 20
        while True:
            try:
                line = self.responses.get(timeout=max(0, deadline - time.monotonic()))
            except queue.Empty as err:
                raise ValueError(f"MCP timed out during {method}") from err
            if line is None:
                raise ValueError(f"MCP closed stdout during {method}")
            reply = json.loads(line)
            if reply.get("id") != self.request_id:
                continue
            if "error" in reply:
                raise ValueError(f"MCP rejected {method}, code {reply['error'].get('code')}")
            return reply["result"], len(line)

    def tool(self, name, arguments):
        result, size = self.request("tools/call", {"name": name, "arguments": arguments})
        if result.get("isError"):
            raise ValueError(f"MCP tool {name} returned an error")
        return json.loads(result["content"][0]["text"]), size

    def execute(self, script):
        start = time.perf_counter()
        outcome, size = self.tool("code_execute", {"code": script, "timeout_ms": 12000})
        if outcome.get("status") != "ok":
            raise ValueError(f"code_execute did not finish successfully ({outcome.get('status')})")
        return outcome["value"], {
            "elapsed_ms": (time.perf_counter() - start) * 1000,
            "mcp_response_bytes": size,
            "mcp_requests": 1,
            "dispatches": 1,
            "tc_calls": outcome["calls"],
        }


def tc_program(mode, launch, command, cwd, environment):
    env = [{"key": key, "value": value} for key, value in environment.items()]
    options = (
        f"cwd={cwd!r}, env={env!r}, rules=[{{'pattern': 'STEERING_SIGNAL'}}], "
        "receipt_tail_lines=2, limits={'priority': 'normal'}"
    )
    if mode == "tc_argv":
        start = (
            f"job = run_and_watch(argv={launch + [command]!r}, {options}, wait_ms=3000, "
            "wait_until='exit', max_signals=1, compact=True)"
        )
    else:
        start = f"job = shell_exec(shell_line={command!r}, shell={launch[0]!r}, {options})"
    return start + """
result = job
signals = job.get('signals', [])
cursor = job['cursor']
waits = 0
terminal = ['exited', 'failed', 'cancelled']
for _ in range(3):
    if result.get('state') in terminal:
        break
    wait = bucket_wait(bucket_id=job['bucket_id'], cursor=cursor, timeout_ms=1000,
                       max_signals=4, compact=True, wake_mode='match')
    waits += 1
    cursor = wait['next_cursor']
    signals.extend(wait['events'])
    result = command_status(job_id=job['job_id'])
if result.get('state') not in terminal:
    command_stop(job_id=job['job_id'])
    wait = bucket_wait(bucket_id=job['bucket_id'], cursor=cursor, timeout_ms=1000,
                       max_signals=1, compact=True, wake_mode='match')
    waits += 1
    result = command_status(job_id=job['job_id'])
receipt = result.get('receipt') or {}
matches = [s for s in signals if s.get('stream') == 'stdout' and s['summary'] == 'STEERING_SIGNAL']
{'state': result.get('state'), 'exit_code': result.get('exit_code'),
 'trust': result.get('outcome_trust'), 'masked': result.get('pipeline_exit_masked'),
 'degraded': job.get('degraded', False), 'waits': waits, 'job_id': job['job_id'],
 'bucket_id': job['bucket_id'], 'receipt_tail': receipt.get('tail', []),
 'rule_matches': len(matches), 'returned_signal_count': len(signals)}
"""


def sample(mode, mcp, launch, command, cwd, environment, marker, output_lines):
    if mode == "native":
        start = time.perf_counter()
        child = subprocess.run(
            launch + [command], cwd=cwd, env={**os.environ, **environment},
            stdin=subprocess.DEVNULL, capture_output=True, timeout=15,
        )
        elapsed = (time.perf_counter() - start) * 1000
        output = child.stdout + child.stderr
        lines = child.stdout.splitlines()
        if child.returncode != 0 or len(lines) != output_lines or lines.count(marker.encode("ascii")) != 1:
            raise ValueError(f"native fixture did not produce its expected result (exit {child.returncode})")
        return {"elapsed_ms": elapsed, "native_output_bytes": len(output),
                "native_launches": 1, "dispatches": 1}
    value, metrics = mcp.execute(tc_program(mode, launch, command, cwd, environment))
    if marker == "STEERING_SIGNAL":
        output_ok = value["rule_matches"] == 1 and value["returned_signal_count"] <= 5
    else:
        output_ok = marker in value["receipt_tail"]
    if (value["state"] != "exited" or value["exit_code"] != 0
            or value["trust"] != "observed"
            or value["masked"] is not False or value["degraded"]
            or not output_ok):
        raise ValueError(f"{mode} fixture failed for {value['job_id']} / {value['bucket_id']} "
                         f"({value['state']}, exit {value['exit_code']}, trust {value['trust']}, "
                         f"output verified: {output_ok})")
    return {**metrics, "internal_bucket_waits": value["waits"],
            "rule_matches": value["rule_matches"], "returned_signal_count": value["returned_signal_count"],
            "job_id": value["job_id"], "bucket_id": value["bucket_id"]}


def summarize(samples):
    if not samples:
        return {"samples": 0, "dispatches": 0}
    timings = sorted(row["elapsed_ms"] for row in samples)
    summary = {
        "samples": len(samples),
        "p50_ms": round(statistics.median(timings), 2),
        "p95_ms": round(timings[math.ceil(0.95 * len(timings)) - 1], 2),
    }
    for key in ("dispatches", "native_launches", "mcp_requests", "tc_calls", "internal_bucket_waits",
                "rule_matches", "returned_signal_count"):
        summary[key] = sum(row.get(key, 0) for row in samples)
    for key in ("native_output_bytes", "mcp_response_bytes"):
        values = [row[key] for row in samples if key in row]
        if values:
            summary[f"median_{key}"] = statistics.median(values)
    if "job_id" in samples[-1]:
        summary["last_job_id"] = samples[-1]["job_id"]
        summary["last_bucket_id"] = samples[-1]["bucket_id"]
    return summary


def measure(args):
    if sys.platform == "win32":
        platform, names = "windows", ("pwsh", "powershell")
    elif sys.platform == "linux":
        platform, names = "linux", ("bash",)
    else:
        raise ValueError("measure is supported on Windows and Linux")
    candidates = (args.shell,) if args.shell else names
    shell = next(filter(None, map(shutil.which, candidates)), None)
    if shell is None:
        raise ValueError("could not resolve a supported shell executable")
    if args.linux_no_profile and platform != "linux":
        raise ValueError("--linux-no-profile is only supported on Linux")
    adapter = args.mcp.resolve(strict=True)
    shell_args = ["--noprofile", "--norc", "-c"] if args.linux_no_profile else CONTROLS[platform][0]
    launch = [str(Path(shell).resolve()), *shell_args]
    baseline_modes = ("native", "tc_argv") if args.linux_no_profile else ("native", "tc_argv", "tc_shell")
    cases = {case["id"]: case for case in load_cases(platform)}
    prefix = "win" if platform == "windows" else platform
    expected = {f"{prefix}-{name}": route for name, _, route, _, _ in FIXTURES}
    for (case_id, route), command in zip(expected.items(), CONTROLS[platform][1:], strict=True):
        if cases.get(case_id, {}).get("expected") != route or cases[case_id]["command"] != command:
            raise ValueError(f"timing fixture {case_id} disagrees with the corpus")
    choices = expected if args.decisions is None else load_decisions(args.decisions)
    unknown = choices.keys() - {case["id"] for case in load_cases(None)}
    missing = expected.keys() - choices.keys()
    if unknown or missing:
        raise ValueError(f"replay ID mismatch (unknown: {sorted(unknown)}, missing: {sorted(missing)})")
    rows = {}
    controls = []
    adapter_command = [str(adapter)]
    if args.socket is not None:
        adapter_command.extend(["--socket", args.socket])
    with tempfile.TemporaryDirectory(prefix="tc-steering-", dir=args.workdir) as directory:
        cwd = str(Path(directory).resolve())
        Path(cwd, "steering-small.txt").write_text("STEERING_TINY\nsecond line\n", encoding="utf-8")
        environment = ({"HOME": cwd, "BASH_ENV": "", "ENV": "", "LC_ALL": "C"}
                       if platform == "linux" else {"POWERSHELL_TELEMETRY_OPTOUT": "1"})
        start = time.perf_counter()
        with subprocess.Popen(
            adapter_command, cwd=cwd,
            env={**os.environ, "TC_SURFACE": "code", "TC_SUPERVISOR_ALLOW_SPAWN": "0"},
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        ) as process:
            try:
                mcp = Mcp(process)
                discovered, _ = mcp.request("server/discover", {})
                discovery_ms = (time.perf_counter() - start) * 1000
                if MCP_META["io.modelcontextprotocol/protocolVersion"] not in discovered.get("supportedVersions", []):
                    raise ValueError("the adapter does not support the benchmark MCP protocol")
                adapter_version = discovered["_meta"]["io.modelcontextprotocol/serverInfo"]["version"]
                start = time.perf_counter()
                health, _ = mcp.tool("status", {})
                status_ms = (time.perf_counter() - start) * 1000
                if health.get("ok") is not True or health.get("surface") != "code":
                    raise ValueError("requires a healthy local Terminal Commander Code Mode daemon")
                if not health["caps"]["allow_shell"]:
                    raise ValueError("the active profile must allow the benchmark shell fixtures")
                for index in range(args.warmups + args.samples):
                    value, metrics = mcp.execute(NOOP)
                    if value != {"control": "tc-steering-control"} or metrics["tc_calls"] != 0:
                        raise ValueError("MCP control did not return its fixed value without daemon calls")
                    if index >= args.warmups:
                        controls.append(metrics)
                for fixture, command in zip(FIXTURES, CONTROLS[platform][1:], strict=True):
                    name, marker, baseline, delay, output_lines = fixture
                    case_id = f"{prefix}-{name}"
                    replay = choices[case_id]
                    modes = {mode: mode for mode in baseline_modes}
                    if replay != "hold":
                        modes["steering_replay"] = "tc_argv" if replay == "tc" else "native"
                    samples = {mode: [] for mode in modes}
                    modes = list(modes.items())
                    for index in range(args.warmups + args.samples):
                        offset = index % len(modes)
                        for label, runner in modes[offset:] + modes[:offset]:
                            result = sample(runner, mcp, launch, command, cwd, environment, marker, output_lines)
                            if index >= args.warmups:
                                samples[label].append(result)
                    rows[case_id] = {
                        "intentional_delay_ms": delay, "fixture_output_lines": output_lines,
                        "expected_route": baseline, "replayed_route": replay,
                        "steering_replay": summarize([]),
                        **{mode: summarize(values) for mode, values in samples.items()},
                    }
            finally:
                if process.poll() is None:
                    process.stdin.close()
                    try:
                        process.wait(timeout=2)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait(timeout=5)
    control = summarize(controls)
    metric_names = (*baseline_modes, "steering_replay")
    counts = {name: sum(row[name]["dispatches"] for row in rows.values()) for name in metric_names}
    native_launches = sum(row[name].get("native_launches", 0) for row in rows.values() for name in metric_names)
    mcp_requests = control["mcp_requests"] + sum(
        row[name].get("mcp_requests", 0) for row in rows.values() for name in metric_names
    )
    rounds = args.samples + args.warmups
    return {
        "platform": platform,
        "shell_argv_prefix": launch,
        "tc_shell_included": not args.linux_no_profile,
        "cwd": "one generated temporary directory shared by all modes",
        "environment_overrides": sorted(environment),
        "base_environment": "native inherits the runner environment; TC inherits the daemon environment",
        "sample_clock": "elapsed native subprocess or warm MCP tools/call, including MCP reply decoding",
        "adapter_version": adapter_version,
        "daemon_version": health.get("daemon_version"),
        "policy_profile": health.get("policy_profile"),
        "adapter_initialize_ms": round(discovery_ms, 2),
        "daemon_status_ms": round(status_ms, 2),
        "warmups_per_path": args.warmups,
        "mcp_noop": control,
        "fixtures": rows,
        "replay_source": "provided offline decisions" if args.decisions else "reference fixture labels",
        "classification_latency_measured": False,
        "replay_routing_mistakes": [case_id for case_id, route in expected.items() if choices[case_id] != route],
        "sample_dispatches": {**counts, "mcp_noop": control["dispatches"]},
        "total_sample_dispatches": native_launches + mcp_requests,
        "sample_native_launches": native_launches,
        "sample_mcp_requests": mcp_requests,
        "total_native_launches_including_warmups": native_launches // args.samples * rounds,
        "total_mcp_requests_including_setup_and_warmups": mcp_requests // args.samples * rounds + 2,
        "mcp_setup_requests": 2,
        "mcp_setup_notifications": 0,
        "sample_followup_mcp_requests": 0,
    }


def main():
    parser = argparse.ArgumentParser(description="Grade or time offline Terminal Commander steering decisions.")
    actions = parser.add_subparsers(dest="action", required=True)
    blind = actions.add_parser("cases", help="export corpus cases without answer labels")
    grading = actions.add_parser("grade", help="grade a JSON object mapping case IDs to native, tc, or hold")
    for action in (blind, grading):
        action.add_argument("--platform", choices=CONTROLS)
    grading.add_argument("decisions", type=Path)
    timing = actions.add_parser("measure", help="time harmless fixed fixtures with a running local TC daemon")
    timing.add_argument("--mcp", type=Path, required=True, help="path to the local terminal-commander-mcp binary")
    timing.add_argument("--socket", help="explicit local daemon endpoint")
    timing.add_argument("--shell", help="PowerShell on Windows or Bash on Linux")
    timing.add_argument("--linux-no-profile", action="store_true",
                        help="compare non-login Bash native and TC argv, omitting login-only TC shell execution")
    timing.add_argument("--workdir", type=Path, help="parent of the generated temporary fixture directory")
    timing.add_argument("--decisions", type=Path, help="offline decisions containing every timing fixture ID")
    timing.add_argument("--samples", type=int, default=10)
    timing.add_argument("--warmups", type=int, default=2)
    args = parser.parse_args()
    try:
        if args.action == "cases":
            result = {"routes": ROUTES, "cases": [
                {key: value for key, value in case.items() if key != "expected"}
                for case in load_cases(args.platform)
            ]}
        elif args.action == "grade":
            result = grade(load_cases(args.platform), load_decisions(args.decisions))
        else:
            if not 1 <= args.samples <= 100 or not 1 <= args.warmups <= 10:
                raise ValueError("use 1–100 samples and 1–10 warmups")
            result = measure(args)
    except (OSError, ValueError, subprocess.SubprocessError) as err:
        parser.exit(2, f"{parser.prog}: {err}\n")
    print(json.dumps(result, indent=2))
    return int(bool(result.get("routing_mistakes")))


if __name__ == "__main__":
    sys.exit(main())
