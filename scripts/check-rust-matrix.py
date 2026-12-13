#!/usr/bin/env python3
"""Run several scripts/check-rust.py contexts at once, each in its own target directory.

Every context is one `TOOLCHAIN:FEATURE_SET` pair. Contexts do not share build
output, so they can run side by side; the cost is disk space, roughly one
target directory per parallel job. A context whose receipt already passes for
the current Rust inputs is skipped, so an interrupted matrix can be resumed.
"""
import argparse
import concurrent.futures
import importlib.util
import json
import os
import pathlib
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]


def checker():
    spec = importlib.util.spec_from_file_location("check_rust", ROOT / "scripts/check-rust.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def receipt_passes(path, fingerprint, toolchain, feature_set):
    """True when a retained receipt passed for exactly these inputs and context."""
    try:
        receipt = json.loads(path.read_text())
    except (OSError, ValueError):
        return False
    return (isinstance(receipt, dict) and receipt.get("passed") is True
            and receipt.get("sourceUnchanged") is True
            and receipt.get("rustInputsSha256") == fingerprint
            and receipt.get("toolchain") == toolchain
            and receipt.get("featureSet") == feature_set)


def run_context(context, output, targets, slot_queue, timeout):
    toolchain, feature_set = context
    slot = slot_queue.pop()
    try:
        env = os.environ.copy()
        env["CARGO_TARGET_DIR"] = str(targets / f"slot-{slot}")
        receipt = output / f"rust-{toolchain}-{feature_set}.json"
        command = [sys.executable, str(ROOT / "scripts/check-rust.py"), "--toolchain", toolchain,
                   "--feature-set", feature_set, "--output", str(receipt), "--timeout", str(timeout)]
        start = time.monotonic()
        completed = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True)
        return context, completed.returncode == 0, round(time.monotonic() - start, 1), completed.stderr[-2000:]
    finally:
        slot_queue.append(slot)


def main():
    rust = checker()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("contexts", nargs="+", metavar="TOOLCHAIN:FEATURE_SET")
    parser.add_argument("--jobs", type=int, default=4, help="Contexts to run at once (default 4)")
    parser.add_argument("--output", type=pathlib.Path, default=ROOT / ".local/checks/matrix",
                        help="Directory for one receipt per context")
    parser.add_argument("--target-root", type=pathlib.Path, default=ROOT / "target/matrix",
                        help="Parent of the per-job target directories")
    parser.add_argument("--timeout", type=int, default=rust.DEFAULT_COMMAND_TIMEOUT_SECONDS * 2,
                        help="Seconds allowed per command; parallel runs are slower than single ones")
    args = parser.parse_args()
    contexts = []
    for item in args.contexts:
        toolchain, _, feature_set = item.partition(":")
        if feature_set not in rust.FEATURES or not toolchain:
            parser.error("Unknown context: " + item)
        contexts.append((toolchain, feature_set))
    if args.jobs < 1 or len(set(contexts)) != len(contexts):
        parser.error("Use at least one job and name each context once")
    args.output.mkdir(parents=True, exist_ok=True)
    fingerprint = rust.rust_fingerprint()
    pending = [context for context in contexts
               if not receipt_passes(args.output / f"rust-{context[0]}-{context[1]}.json", fingerprint, *context)]
    for context in contexts:
        if context not in pending:
            print(f"PASS {context[0]} {context[1]} (retained receipt)", flush=True)
    slots = list(range(args.jobs))
    failed = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        futures = [pool.submit(run_context, context, args.output, args.target_root, slots, args.timeout)
                   for context in pending]
        for future in concurrent.futures.as_completed(futures):
            context, passed, seconds, tail = future.result()
            print(f"{'PASS' if passed else 'FAIL'} {context[0]} {context[1]} {seconds}s", flush=True)
            if not passed:
                failed.append(context)
                print(tail, file=sys.stderr, flush=True)
    if rust.rust_fingerprint() != fingerprint:
        print("Rust inputs changed while the matrix ran; receipts are not valid for one source", file=sys.stderr)
        return 1
    print(json.dumps({"passed": not failed, "contexts": len(contexts), "executed": len(pending),
                      "failed": [":".join(context) for context in failed], "rustInputsSha256": fingerprint}))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
