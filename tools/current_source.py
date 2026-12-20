#!/usr/bin/env python3
"""Current source checks using exact preloaded inputs; no private/release authority.

The default interface prepares Linux runtimes and runs bounded source checks.
--static checks migration readsets/current wiring only and never admits a runtime.
"""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import platform
import posixpath
import re
import selectors
import signal
import stat
import subprocess
import sys
import tarfile
import tempfile
import time
import unicodedata
import zlib

ROOT = Path(__file__).resolve().parents[1]
SHARED = "edd4a0fb8006765d0e227b055636c8d2aceab8ed"
NODE = Path("/opt/goshawks/node-project/bin/node")
MAX_ARCHIVE = 128 * 1024 * 1024
MAX_FILE = 64 * 1024 * 1024
MAX_TREE = 256 * 1024 * 1024
MAX_TAR = MAX_TREE + 32768 * 1024 + 10240
MAX_OUTPUT = 4 * 1024 * 1024
CLEANUP_SECONDS = 2
INPUTS = {
    "typescript-reference.json": ("scm-sdk-typescript-reference", "source.tar.gz", 556873,
                                  "3e3cf2ec73f52da5d822d44a6af5c441eefbc12bc3e47f19d497ac76eef5db47"),
    "npm-tooling.json": ("scm-sdk-npm-tooling", "capsule.tar.gz", 120820741,
                         "7af5eb42ce69d737120024f18f2a798cd220f9b8fb9f04b7c37791c433491b95"),
    "uv-linux-amd64.json": ("scm-sdk-uv-linux-amd64", "capsule.tar.gz", 16714493,
                            "aa5138b9f0f3f7b9faf84d911fb0b41206aeb5a63717995f412e74f8189cd699"),
    "python-linux-amd64.json": ("scm-sdk-python-linux-amd64", "runtime.tar.gz", 36262931,
                                "da5357f47b1d9c8d4c439004d463d893ef688a44c27438a62b47073d26d1377e"),
}
MANIFEST_SHA = {
    "typescript-reference.json": "5b60d4bf37cf3595d8fff10678b7ea61ce83c59934a6be5968d773893bcb1bd6",
    "npm-tooling.json": "71c56a3ae768c05f3f4880029acf203a8d8d880e7525486fbac842fb2ed1a508",
    "uv-linux-amd64.json": "575bd0db1d89612db9417041bd1f3a5df66da6ea10efd8aac4c3ef3947c1a622",
    "python-linux-amd64.json": "b2c7a3e6a352629cd8c5b9495bec4b92670bb2780bc704497ea8f101e59fb37a",
}
UV_ARCHIVE_SHA = "eadd9d27c134ab5ac1ffd4473b97a741407f3ea238288f03121fc4deddf90220"
UV_BINARY_SHA = "db919fb9428cc8ad04377ba3c898e0ec5fbee83700da5b982b1c9539f1e1b34f"
PYTHON_BINARY_SHA = "1747426f232ecbe022fc83eef7e56ccedcb9841c3acea82c43f1f6a013c05027"
FROZEN_POLICY_SHA = {
    "rust_readset": "faff1828217cde9c869fb93f05cca7b685bfda8e6067d3d76c242042edb08207",
    "retained_product_readset": "458b2a9076c280d039d9051f28fa5e40847214870ab17e7795c78cd825c3439d",
    "protected_path_sets": "fb0f1b53d8b241f8f10b6eddcc63f5f53dcc0b24ae9ede96d17c0eb0a3820ccb",
}
ORIGINAL_RUST_EVIDENCE_SHA = "276fc79bb7761d08a75ac610da5df1731455a457e37d74250a8f032afccbf413"
# The reviewed product source. tools/current_readset.py writes the document; a
# product change must regenerate it and re-pin this digest deliberately.
CURRENT_READSET_SHA = "a5fbaf53ca2ec8328302f19146df065bdf47c80d2cab1998dbd2a872bacc5fab"
ACTIVE = None


class CheckFailure(ValueError):
    """An ordinary credential-free child outcome with bounded original output."""
    def __init__(self, code, output=b"", exit_code=None, cleanup_status=None):
        super().__init__(code)
        self.code, self.output, self.exit_code = code, output, exit_code
        self.cleanup_status = cleanup_status


def require(value, code):
    if not value:
        raise ValueError(code)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def pairs(items):
    result = {}
    for key, value in items:
        require(key not in result, "duplicate_json_key")
        result[key] = value
    return result


def reject_constant(_value):
    raise ValueError("nonfinite_json")


def decode(data):
    return json.loads(data.decode("utf-8", "strict"), object_pairs_hook=pairs,
                      parse_constant=reject_constant)


def canonical(value):
    return (json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n").encode()


def name(value):
    require(isinstance(value, str) and value and unicodedata.normalize("NFC", value) == value,
            "noncanonical_path")
    require(len(value.encode("utf-8")) <= 4096 and "\\" not in value and ":" not in value,
            "noncanonical_path")
    parts = value.split("/")
    require(len(parts) <= 32 and all(p not in ("", ".", "..") and p.casefold() != ".git"
                                   and len(p.encode("utf-8")) <= 255 for p in parts), "unsafe_path")
    require(not any(unicodedata.category(c) in ("Cc", "Cf", "Cs") for c in value), "unsafe_path")
    return value


def regular(path, maximum=MAX_ARCHIVE):
    path = Path(path)
    for parent in (path, *path.parents):
        require(not parent.is_symlink(), "symlink_input")
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        before = os.fstat(fd)
        require(stat.S_ISREG(before.st_mode) and before.st_size <= maximum, "input_type_or_size")
        blocks, size = [], 0
        while True:
            block = os.read(fd, 65536)
            if not block:
                break
            size += len(block)
            require(size <= maximum, "input_size")
            blocks.append(block)
        after = os.fstat(fd)
        require((before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns, before.st_ctime_ns)
                == (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns, after.st_ctime_ns)
                and size == before.st_size, "input_changed")
        return b"".join(blocks)
    finally:
        os.close(fd)


def manifests(root):
    result = {}
    for filename, (package, file, size, digest) in INPUTS.items():
        data = regular(root / "contracts/inputs" / filename, 16384)
        require(sha(data) == MANIFEST_SHA[filename], "unapproved_manifest")
        record = decode(data)
        require(set(record) == {"schema_version", "owner", "package", "version", "file", "sha256",
                                "size", "license", "source", "consumer", "download_url"}, "input_manifest_fields")
        require(type(record["schema_version"]) is int and record["schema_version"] == 1
                and record["owner"] == "goshawks.io", "input_manifest_identity")
        require((record["package"], record["file"], record["size"], record["sha256"])
                == (package, file, size, digest), "unapproved_input")
        require(type(record["size"]) is int and 0 < size <= MAX_ARCHIVE, "input_manifest_size")
        require(re.fullmatch(r"[A-Za-z0-9._-]+", record["version"]) is not None, "input_version")
        expected = "https://git.cdot.io/api/packages/goshawks.io/generic/" + "/".join(
            (package, record["version"], file))
        require(record["download_url"] == expected and record["consumer"]["repository"]
                == "cdot.io/scm-sdk-rs", "input_manifest_binding")
        result[filename] = record
    return result


def approved_inputs(root, directory):
    result = {}
    for key, record in manifests(root).items():
        path = directory / record["package"] / record["file"]
        data = regular(path)
        require(len(data) == record["size"] and sha(data) == record["sha256"], "input_checksum")
        result[key] = path
    return result


def checked_tar(data):
    require(0 < len(data) <= MAX_ARCHIVE, "archive_size")
    inflater = zlib.decompressobj(31)
    raw = inflater.decompress(data, MAX_TAR + 1)
    require(len(raw) <= MAX_TAR and inflater.eof and not inflater.unused_data
            and not inflater.unconsumed_tail, "archive_compression")
    require(len(raw) % 512 == 0, "archive_padding")
    files, links, directories, total = {}, {}, set(), 0
    with tarfile.open(fileobj=io.BytesIO(raw), mode="r:", encoding="utf-8", errors="strict") as archive:
        seen = set()
        for member in archive:
            path = name(member.name.rstrip("/") if member.isdir() else member.name)
            require(path not in seen and len(seen) < 32768, "duplicate_or_excess_member")
            seen.add(path)
            require(set(member.pax_headers).issubset({"path", "linkpath", "mtime", "atime", "ctime"})
                    and not member.sparse, "unsupported_archive_metadata")
            if member.isdir():
                require(member.size == 0, "directory_data")
                directories.add(path)
            elif member.isfile():
                require(0 <= member.size <= MAX_FILE, "member_size")
                total += member.size
                require(total <= MAX_TREE, "expanded_size")
                body = archive.extractfile(member).read(MAX_FILE + 1)
                require(len(body) == member.size, "truncated_member")
                files[path] = (body, member.mode & 0o111 != 0)
            elif member.issym():
                target = member.linkname
                require(target and not PurePosixPath(target).is_absolute() and "\\" not in target
                        and ":" not in target and not any(ord(c) < 32 or ord(c) == 127 for c in target),
                        "unsafe_link")
                links[path] = posixpath.normpath(posixpath.join(posixpath.dirname(path), target))
            else:
                raise ValueError("unsupported_archive_member")
        end = archive.offset
        require(raw[end:end + 1024] == b"\0" * 1024 and len(raw) - end <= 10240
                and not any(raw[end:]), "archive_trailer")
    implied = {"/".join(path.split("/")[:i]) for path in seen for i in range(1, len(path.split("/")))}
    require(not (set(files) | set(links)) & implied, "member_below_file_or_link")
    universe = seen | implied
    for path, target in links.items():
        require(target in universe and target.split("/")[0] == path.split("/")[0], "escaping_or_missing_link")
        visited = {path}
        while target in links:
            require(target not in visited and len(visited) <= 32, "link_cycle")
            visited.add(target)
            target = links[target]
            require(target in universe and target.split("/")[0] == path.split("/")[0], "escaping_or_missing_link")
    return files, links, directories


def extract_checked(data, destination, prefix=None):
    files, links, directories = checked_tar(data)
    paths = set(files) | set(links) | directories
    if prefix is not None:
        require(all(p == prefix or p.startswith(prefix + "/") for p in paths), "archive_root")
    require(not destination.exists() and not destination.is_symlink(), "existing_runtime")
    destination.mkdir(mode=0o700)
    def target(path):
        if path == prefix:
            return destination
        relative = path[len(prefix) + 1:] if prefix and path.startswith(prefix + "/") else path
        return destination / relative
    for path in sorted(directories):
        if path != prefix:
            target(path).mkdir(parents=True, exist_ok=True)
    for path, (body, executable) in files.items():
        require(path != prefix, "archive_root_file")
        output = target(path)
        output.parent.mkdir(parents=True, exist_ok=True)
        with output.open("xb") as stream:
            stream.write(body)
        output.chmod(0o555 if executable else 0o444)
    for path, link in links.items():
        output = target(path)
        output.parent.mkdir(parents=True, exist_ok=True)
        output.symlink_to(posixpath.relpath(str(target(link)), str(output.parent)))
    return files


def prepare_runtimes(inputs, destination):
    python = destination / "python"
    extract_checked(regular(inputs["python-linux-amd64.json"]), python, "python")
    require(sha(regular(python / "bin/python3.14")) == PYTHON_BINARY_SHA, "python_binary_checksum")
    capsule = destination / "uv-capsule"
    extract_checked(regular(inputs["uv-linux-amd64.json"]), capsule)
    metadata = decode(regular(capsule / "capsule.json", 16384))
    require(set(metadata) == {"schema_version", "kind", "version", "target", "archive", "binary", "licenses", "source"}
            and metadata["schema_version"] == 1 and metadata["kind"] == "sdk-linux-uv-toolchain"
            and metadata["version"] == "0.13.1" and metadata["target"] == "x86_64-unknown-linux-gnu", "uv_capsule_identity")
    expected_licenses = {"licenses/LICENSE-MIT": (1077, "860e3d7a86b84e6a7012c7a635fc64df475cebc6cce34dfeb73a5982ec58176c"),
                         "licenses/LICENSE-APACHE": (11357, "c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4")}
    require(len(metadata["licenses"]) == 2, "uv_license_inventory")
    for row in metadata["licenses"]:
        require(set(row) == {"path", "size", "sha256"} and row["path"] in expected_licenses
                and (row["size"], row["sha256"]) == expected_licenses.pop(row["path"]), "uv_license_binding")
        body = regular(capsule / row["path"], 65536)
        require(len(body) == row["size"] and sha(body) == row["sha256"], "uv_license_checksum")
    archive = regular(capsule / "archives/uv-x86_64-unknown-linux-gnu.tar.gz")
    require(len(archive) == 16738706 and sha(archive) == UV_ARCHIVE_SHA, "uv_original_archive_checksum")
    require(metadata["archive"] == {"path": "archives/uv-x86_64-unknown-linux-gnu.tar.gz", "size": len(archive),
                                     "sha256": UV_ARCHIVE_SHA}, "uv_archive_binding")
    require(metadata["binary"] == {"member": "uv-x86_64-unknown-linux-gnu/uv", "size": 37853280,
                                    "sha256": UV_BINARY_SHA}, "uv_binary_binding")
    uv = destination / "uv"
    extract_checked(archive, uv, "uv-x86_64-unknown-linux-gnu")
    require(sha(regular(uv / "uv")) == UV_BINARY_SHA, "uv_binary_checksum")
    return python / "bin/python3.14", uv / "uv"


def verify_active_workflows(root):
    workflows_dir = root / ".forgejo/workflows"
    require(sorted(p.name for p in workflows_dir.iterdir()) == ["ci.yml", "publish.yml"],
            "unexpected_active_workflow")
    ci = regular(workflows_dir / "ci.yml", 1024 * 1024).decode("utf-8", "strict")
    require("permissions:\n  contents: read\n" in ci, "ci_workflow_permissions")
    require("runs-on: ubuntu-latest" in ci, "ci_workflow_runner")
    require("cargo +1.99.0 publish -p scm-sdk --dry-run --locked" in ci, "ci_workflow_publish_dry_run")
    for forbidden in ("secrets.", "secrets:", "pull_request_target", "workflow_run", "goshawks.io/"):
        require(forbidden not in ci, "ci_workflow_forbidden_directive")
    publish = regular(workflows_dir / "publish.yml", 1024 * 1024).decode("utf-8", "strict")
    require("permissions:\n  contents: read\n" in publish, "publish_workflow_permissions")
    require("runs-on: ubuntu-latest" in publish, "publish_workflow_runner")
    require("CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}" in publish, "publish_workflow_secret")
    require("default: true" in publish, "publish_workflow_dry_run_default")
    require("cargo +1.99.0 publish -p scm-sdk --dry-run --locked" in publish, "publish_workflow_dry_run")
    require("goshawks.io/" not in publish, "publish_workflow_old_org")


def static_checks(root):
    require((root / ".node-version").read_text().strip() == "22.23.2"
            and (root / ".python-version").read_text().strip() == "3.14.7", "project_runtime_pin")
    manifests(root)
    policy = decode(regular(root / "docs/current-source-policy.json", 1024 * 1024))
    require(policy["kind"] == "migration_evidence_reuse_conditions_not_privileged_authority", "reuse_policy_kind")
    require(all(sha(canonical(policy[key])) == digest for key, digest in FROZEN_POLICY_SHA.items()),
            "reuse_policy_changed")
    require(len(policy["rust_readset"]) == 181, "rust_reuse_inventory")
    # The original migration policy is a frozen historical record. The current
    # readset supersedes it after a reviewed product change and states whether
    # the original Rust evidence can still be reused.
    readset = decode(regular(root / "docs/current-source-readset.json", 4 * 1024 * 1024))
    require(sha(canonical(readset)) == CURRENT_READSET_SHA, "current_readset_changed")
    require(readset["kind"] == "current_product_readset_not_privileged_authority"
            and readset["supersedes"]["policy_sections_sha256"] == FROZEN_POLICY_SHA, "current_readset_binding")
    current = {}
    for section in ("rust_readset", "retained_product_readset"):
        current[section] = {}
        for row in readset[section]:
            path = name(row["path"])
            require(path not in current[section] and re.fullmatch(r"[a-f0-9]{64}", row["sha256"]), "readset_record")
            current[section][path] = row["sha256"]
            require(sha(regular(root / path, MAX_FILE)) == row["sha256"], "product_inputs_changed")
    for prefix, expected in readset["protected_path_sets"].items():
        require(prefix in policy["protected_path_sets"], "protected_prefix_changed")
        actual = set()
        for path in (root / prefix).rglob("*"):
            require(not path.is_symlink(), "protected_tree_symlink")
            if path.is_file():
                actual.add(path.relative_to(root).as_posix())
        require(actual == set(expected), "product_pathset_changed")
    require(set(readset["protected_path_sets"]) == set(policy["protected_path_sets"]), "protected_prefix_changed")
    # Every protected file is hash-bound: no crate file may sit outside the Rust
    # readset, and no crate or contract file outside the retained readset.
    protected = {prefix: set(paths) for prefix, paths in readset["protected_path_sets"].items()}
    require({path for path in current["rust_readset"] if path.startswith("crates/")} == protected["crates/"]
            and protected["crates/"] | protected["contracts/"] <= set(current["retained_product_readset"]),
            "readset_incomplete")
    # Reuse of the original Rust results is recomputed here, never read from the
    # document: it holds only while every original Rust input is byte-identical.
    before = {row["path"]: row["sha256"] for row in policy["rust_readset"]}
    changed = sum(1 for path, digest in before.items() if path in current["rust_readset"]
                  and current["rust_readset"][path] != digest)
    added = len(set(current["rust_readset"]) - set(before))
    removed = len(set(before) - set(current["rust_readset"]))
    reusable = not (changed or added or removed)
    reuse_record = readset["rust_evidence_reuse"]
    require((reuse_record["changed_rust_inputs"], reuse_record["added_rust_inputs"],
             reuse_record["removed_rust_inputs"]) == (changed, added, removed)
            and reuse_record["status"] == ("retained_unchanged_inputs" if reusable else "invalidated_by_product_change"),
            "rust_reuse_status_mismatch")
    original = regular(root / "docs/ci-source/test_ci.py.original", 1024 * 1024)
    require(sha(original) == policy["historical_ci_source_sha256"], "historical_ci_source_changed")
    coverage = decode(regular(root / "docs/current-source-coverage.json", 1024 * 1024))
    prior = decode(regular(root / "docs/verification-coverage.json", 1024 * 1024))
    require(len(coverage["assertions"]) == 116
            and [(x["id"], x["original_command"]) for x in coverage["assertions"]]
            == [(x["id"], x["source_command"]) for x in prior["source_assertions"]], "assertion_coverage_changed")
    require(all(x["current_command_executed_by_this_record"] is False for x in coverage["assertions"]),
            "historical_execution_relabelled")
    evidence = regular(root / "docs/evidence-reuse.json", 1024 * 1024)
    require(sha(evidence) == ORIGINAL_RUST_EVIDENCE_SHA, "original_rust_evidence_changed")
    reuse = decode(evidence)
    require(len(reuse["original_rust_statuses"]) == 48 and reuse["original_source_commit"]
            == policy["rust_original_source_commit"] and reuse["original_run"] == policy["rust_original_run"],
            "original_rust_binding_changed")
    require(all(x["status"] == "success" for x in reuse["original_rust_statuses"]), "original_rust_result")
    verify_active_workflows(root)
    return {"rust_original_results_retained": 48, "rust_original_results_reusable": reusable,
            "rust_inputs_changed": changed, "rust_inputs_added": added, "rust_inputs_removed": removed,
            "rust_readset_files": len(current["rust_readset"]),
            "retained_product_readset_files": len(current["retained_product_readset"]), "assertions_accounted": 116,
            "historical_ci_methods_accounted": len(coverage["original_ci_suite"]["methods"])}


def clean_environment(home, node):
    return {"PATH": str(Path(node).parent) + ":/usr/bin:/bin", "HOME": str(home), "TMPDIR": str(home),
            "LANG": "C.UTF-8", "PYTHONNOUSERSITE": "1", "PYTHONDONTWRITEBYTECODE": "1",
            "PIP_CONFIG_FILE": "/dev/null", "UV_NO_CONFIG": "1", "UV_OFFLINE": "1"}


class Cancellation:
    """Catch cancellation without throwing across child ownership/cleanup."""
    def __init__(self):
        self.pending = False
        self.handlers = {}

    def defer(self, _signal, _frame):
        self.pending = True

    def check(self, output=b"", exit_code=None, cleanup_status=None):
        if self.pending:
            raise CheckFailure("source_check_cancelled", output, exit_code, cleanup_status)

    def __enter__(self):
        try:
            for sig in (signal.SIGTERM, signal.SIGINT):
                self.handlers[sig] = signal.getsignal(sig)
                signal.signal(sig, self.defer)
            self.check()
            return self
        except BaseException:
            self.restore()
            raise

    def restore(self):
        for sig, handler in self.handlers.items():
            signal.signal(sig, handler)

    def __exit__(self, _kind, _value, _traceback):
        try:
            if isinstance(_value, CheckFailure):
                if _value.code != "source_check_cancelled":
                    self.check(_value.output, _value.exit_code, _value.cleanup_status)
            else:
                self.check()
        finally:
            self.restore()


def child_outcome(process):
    # Do not reap/poll the leader while its process group is still owned. The
    # unreaped child pins this PID/group identity even if descendants keep stdout
    # open after the leader exits. No signal is sent after the final wait/reap.
    result = os.waitid(os.P_PID, process.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT)
    if result is None or result.si_pid == 0:
        return None
    return result.si_status if result.si_code == os.CLD_EXITED else -result.si_status


def run_child(command, root, environment, timeout=120, cancellation=None):
    if cancellation is None:
        with Cancellation() as owned_cancellation:
            return run_child(command, root, environment, timeout, owned_cancellation)
    global ACTIVE
    process = None
    selector = None
    output = bytearray()
    deadline = time.monotonic() + timeout
    try:
        cancellation.check()
        require(signal.getsignal(signal.SIGCHLD) == signal.SIG_DFL, "unsupported_child_reaping")
        process = subprocess.Popen(command, cwd=root, env=environment, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, start_new_session=True)
        ACTIVE = process
        cancellation.check()
        selector = selectors.DefaultSelector()
        os.set_blocking(process.stdout.fileno(), False)
        selector.register(process.stdout, selectors.EVENT_READ)
        while selector.get_map():
            cancellation.check(bytes(output))
            if time.monotonic() >= deadline:
                raise CheckFailure("source_check_timeout", bytes(output), child_outcome(process))
            for key, _events in selector.select(min(0.1, max(0, deadline - time.monotonic()))):
                cancellation.check(bytes(output))
                try:
                    block = os.read(key.fileobj.fileno(), 65536)
                except BlockingIOError:
                    continue
                if not block:
                    selector.unregister(key.fileobj)
                else:
                    output.extend(block)
                    if len(output) > MAX_OUTPUT:
                        raise CheckFailure("source_check_output_limit", bytes(output[:MAX_OUTPUT]), child_outcome(process))
        # EOF is independent of child exit. Keep cancellation and timeout bounded
        # here too, without reaping the group leader before group cleanup.
        while True:
            cancellation.check(bytes(output))
            outcome = child_outcome(process)
            if outcome is not None:
                break
            if time.monotonic() >= deadline:
                raise CheckFailure("source_check_timeout", bytes(output))
            time.sleep(min(0.05, max(0, deadline - time.monotonic())))
        cancellation.check(bytes(output))
        if outcome != 0:
            raise CheckFailure("source_check_child_failed", bytes(output), outcome)
    finally:
        try:
            if selector is not None:
                selector.close()
        finally:
            try:
                if process is not None:
                    # Always terminate the admitted group before reaping, even
                    # on success or when its leader already exited. Descendants
                    # that closed stdout must not outlive this source command.
                    cleanup_error = None
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    except OSError as error:
                        cleanup_error = error
                    try:
                        # Signal delivery can fail or a killed child may not be
                        # reapable yet. Never hang before reporting that refusal.
                        process.wait(timeout=CLEANUP_SECONDS)
                    except (OSError, subprocess.TimeoutExpired) as error:
                        cleanup_error = cleanup_error or error
                    finally:
                        process.stdout.close()
                    if cleanup_error is not None:
                        known_exit = process.returncode
                        if known_exit is None:
                            try:
                                known_exit = child_outcome(process)
                            except OSError:
                                pass
                        # No signal is sent after this wait, even if it timed
                        # out. The external job owner must resolve unknown
                        # cleanup; this command can never report success.
                        raise CheckFailure("source_check_cleanup_unconfirmed", bytes(output[:MAX_OUTPUT]),
                                           known_exit, "unconfirmed") from cleanup_error
            finally:
                ACTIVE = None
    cancellation.check(bytes(output), process.returncode)
    return bytes(output)


def execute(root, directory):
    with Cancellation() as cancellation:
        return execute_current(root, directory, cancellation)


def execute_current(root, directory, cancellation):
    require(platform.system() == "Linux" and platform.machine() in ("x86_64", "amd64"), "unsupported_source_profile")
    require(os.environ.get("SCM_SDK_PROJECT_NODE") == str(NODE), "project_node_path")
    counts = static_checks(root)
    inputs = approved_inputs(root, directory)
    with tempfile.TemporaryDirectory(prefix="scm-sdk-source-") as temporary:
        temporary = Path(temporary)
        home = temporary / "home"
        home.mkdir()
        environment = clean_environment(home, NODE)
        require(run_child([str(NODE), "--version"], root, environment, cancellation=cancellation).strip()
                == b"v22.23.2", "project_node_version")
        cancellation.check()
        python, uv = prepare_runtimes(inputs, temporary)
        cancellation.check()
        require(run_child([str(python), "-I", "-S", "-B", "-c", "import platform;print(platform.python_version())"],
                          root, environment, cancellation=cancellation).strip() == b"3.14.7", "project_python_version")
        require(re.fullmatch(rb"uv 0\.13\.1(?: [^\r\n]*)?\n?", run_child([str(uv), "--version"], root, environment,
                                                                     cancellation=cancellation))
                is not None, "project_uv_version")
        commands = [
            [str(python), "tools/bootstrap_reference.py", "--input-archive", str(inputs["typescript-reference.json"]),
             "--tooling-capsule", str(inputs["npm-tooling.json"])],
            [str(python), "tools/verify-contracts.py", "--baseline", ".local/typescript"],
            *[[str(python), "-m", "unittest", "discover", "-s", "tools", "-p", pattern, "-v"] for pattern in
              ("test_bootstrap_reference.py", "test_bootstrap_tooling.py", "test_destination_preparation.py",
               "test_ci.py", "test_current_source.py")],
        ]
        for command in commands:
            output = run_child(command, root, environment, timeout=180, cancellation=cancellation)
            cancellation.check(output)
            sys.stdout.buffer.write(output)
            sys.stdout.buffer.flush()
        static_checks(root)
    return {**counts, "current_checks_executed": len(commands), "runtimes": {"Node": "22.23.2", "Python": "3.14.7", "uv": "0.13.1"}}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inputs-dir", type=Path, default=Path("/data/inputs"))
    parser.add_argument("--static", action="store_true", help="Source/wiring consistency only; no runtime or fleet admission")
    args = parser.parse_args(argv)
    try:
        if args.static:
            details = static_checks(ROOT)
        else:
            details = execute(ROOT, args.inputs_dir)
        print(json.dumps({"schema_version": 1, "status": "static_source_consistency_passed" if args.static else "current_source_checks_passed",
                          "details": details, "private_admission": "not_performed", "fleet_admission": "external_operator_gate",
                          "package_acceptance": "not_performed", "new_Rust_or_native_execution": False}, sort_keys=True))
        return 0
    except CheckFailure as error:
        # These are ordinary project checks with a fresh credential-free child
        # environment, never protected comparisons or production-selected fields.
        sys.stdout.buffer.write(error.output)
        sys.stdout.buffer.flush()
        print(json.dumps({"schema_version": 1, "status": "current_source_checks_refused",
                          "reason": error.code, "child_exit_code": error.exit_code,
                          **({"child_cleanup": error.cleanup_status} if error.cleanup_status is not None else {}),
                          "private_admission": "not_performed", "fleet_admission": "external_operator_gate"}, sort_keys=True))
        return 2
    except (OSError, ValueError, KeyError, TypeError, tarfile.TarError, zlib.error, subprocess.SubprocessError):
        print(json.dumps({"schema_version": 1, "status": "current_source_checks_refused",
                          "private_admission": "not_performed", "fleet_admission": "external_operator_gate"}, sort_keys=True))
        return 2


if __name__ == "__main__":
    sys.exit(main())
