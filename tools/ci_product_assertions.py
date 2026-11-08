"""Retained synthetic/product assertions extracted from the original CI suite.

The original full suite is inert source at docs/ci-source/test_ci.py.original.
These fixtures do not establish current live, publication, native or Rust results.
"""
import importlib.util
import json
import pathlib
import re
import os
import shutil
import subprocess
import tempfile
import contextlib
import io
import sys
import time
from unittest import mock
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]


class CiProductTests(unittest.TestCase):

    def test_committed_range_fails_on_shallow_history_and_passes_after_full_fetch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory).resolve()
            source, shallow = root / "origin", root / "checkout"
            source.mkdir()
            def git(*args, cwd=source, check=True):
                return subprocess.run(["git", *args], cwd=cwd, check=check, capture_output=True, text=True)
            git("-c", "init.defaultBranch=main", "init")
            def commit(message):
                git("add", "file.txt")
                git("-c", "user.name=SDK fixture", "-c", "user.email=fixture@example.invalid",
                    "-c", "commit.gpgsign=false", "-c", "core.hooksPath=" + str(root / "no-hooks"),
                    "commit", "-m", message)
            (source / "file.txt").write_text("baseline\n")
            commit("fixture baseline")
            base = git("rev-parse", "HEAD").stdout.strip()
            (source / "file.txt").write_text("changed\n")
            commit("fixture current")
            git("clone", "--depth", "1", source.as_uri(), str(shallow), cwd=root)
            self.assertNotEqual(git("diff", "--check", base + "..HEAD", cwd=shallow, check=False).returncode, 0)
            git("fetch", "--unshallow", cwd=shallow)
            self.assertEqual(git("diff", "--check", base + "..HEAD", cwd=shallow).returncode, 0)

    def test_documentation_distinguishes_no_run_examples_and_native_gnu_evidence(self):
        for name in ("docs/PLATFORMS.md", "docs/RELEASE.md"):
            with self.subTest(document=name):
                self.assertIn("no-run doctests", (ROOT / name).read_text())
        self.assertIn("x86_64-unknown-linux-gnu", (ROOT / "CHANGELOG.md").read_text())

    def test_nested_cargo_build_outputs_do_not_change_source_or_consume_its_budget(self):
        from review_phase import fingerprint
        spec = importlib.util.spec_from_file_location("ci_build_evidence", ROOT / "scripts/evidence_common.py")
        common = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(common)
        with tempfile.TemporaryDirectory() as temporary:
            directory = pathlib.Path(temporary)
            repository = directory / "repository"
            repository.mkdir()
            subprocess.run(["git", "init", "-q", str(repository)], check=True)
            empty_ignore = directory / "empty-global-ignore"
            empty_ignore.touch()
            subprocess.run(["git", "-C", str(repository), "config", "core.excludesFile",
                            str(empty_ignore)], check=True)
            (repository / ".gitignore").write_text((ROOT / ".gitignore").read_text())
            (repository / "Cargo.toml").write_text("[workspace]\n")
            source = repository / "contracts/native-probes/src/main.rs"
            source.parent.mkdir(parents=True)
            source.write_text("fn main() {}\n")
            subprocess.run(["git", "-C", str(repository), "add", "--", ".gitignore",
                            "Cargo.toml", "contracts/native-probes/src/main.rs"], check=True)
            expected = fingerprint(repository)
            baseline = common.git_files(repository, source_only=True)
            budget = sum(map(len, baseline.values())) + 128
            artifacts = [repository / "target/debug/root.rmeta",
                         repository / "contracts/native-probes/target/debug/deps/consumer.rlib",
                         repository / "crates/future-client/target/debug/future-client"]
            for artifact in artifacts:
                artifact.parent.mkdir(parents=True, exist_ok=True)
                artifact.write_bytes(b"synthetic compiled output\n" * 512)
            self.assertEqual(fingerprint(repository), expected)
            with mock.patch.object(common, "MAX_TREE_BYTES", budget):
                self.assertEqual(common.git_files(repository, source_only=True), baseline)
                self.assertEqual(common.git_files(repository), baseline)
            self.assertTrue(all(path.is_file() for path in artifacts))

    def test_export_checker_owns_default_build_directory_and_preserves_caller_choice(self):
        spec = importlib.util.spec_from_file_location("ci_export_build_directory",
                                                      ROOT / "scripts/check-native-exports.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        with tempfile.TemporaryDirectory() as temporary:
            directory = pathlib.Path(temporary)
            repository = directory / "repository"
            (repository / "contracts").mkdir(parents=True)
            (repository / "contracts/native-exports.json").write_text("{}\n")
            cargo = directory / "tools/cargo"
            supplied = str(directory / "caller-selected-target")
            for index, configured in enumerate((None, "", supplied)):
                environment = {"PATH": os.defpath, "PANW_TEST_SECRET": "synthetic-not-forwarded"}
                if configured is not None:
                    environment["CARGO_TARGET_DIR"] = configured
                report = directory / f"report-{index}.json"
                completed = subprocess.CompletedProcess([], 0, stdout="synthetic check", stderr="")
                with self.subTest(configured=configured), \
                     mock.patch.object(module, "ROOT", repository), \
                     mock.patch.object(module, "cargo_path", return_value=cargo), \
                     mock.patch.object(module.subprocess, "check_output",
                                       return_value="rustc 1.99.0\nhost: x86_64-unknown-linux-gnu\n"), \
                     mock.patch.object(module.subprocess, "run", return_value=completed) as run, \
                     mock.patch.dict(os.environ, environment, clear=True), \
                     mock.patch.object(sys, "argv", ["check-native-exports.py", "--output", str(report)]), \
                     contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(module.main(), 0)
                invocation = next(call for call in run.call_args_list if call.args[0][0] == str(cargo))
                expected = configured or str(repository / "target")
                self.assertEqual(invocation.kwargs["env"].get("CARGO_TARGET_DIR"), expected)
                self.assertNotIn("PANW_TEST_SECRET", invocation.kwargs["env"])
                self.assertEqual(json.loads(report.read_text())["cargoTargetDir"], expected)

    def test_live_policy_has_one_unambiguous_filename_and_current_inbound_link(self):
        self.assertTrue((ROOT / "docs/LIVE_ACCEPTANCE_POLICY.md").is_file())
        self.assertFalse((ROOT / "docs/LIVE-ACCEPTANCE.md").exists())
        self.assertIn("(LIVE_ACCEPTANCE_POLICY.md)", (ROOT / "docs/LIVE_ACCEPTANCE.md").read_text())

    def test_management_example_executes_on_both_compilers_and_red_team_features(self):
        spec = importlib.util.spec_from_file_location("check_rust_example", ROOT / "scripts/check-rust.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        for compiler in ('1.89.0', '1.99.0'):
            for feature in module.FEATURES:
                commands = module.commands('/explicit/cargo', compiler, feature, 'native-host')
                runs = [command for command in commands if 'run' in command]
                expected = []
                if feature in {'red-team', 'red-team-json-unification'}:
                    expected = [['/explicit/cargo', '+' + compiler, 'run', '--package', 'scm-sdk',
                                 '--example', 'red_team_management', '--locked', '--target',
                                 'native-host', *module.FEATURES[feature]]]
                if feature == 'management':
                    expected = [['/explicit/cargo', '+' + compiler, 'run', '--package', 'scm-sdk',
                                 '--example', 'directional_profiles', '--locked', '--target',
                                 'native-host', *module.FEATURES[feature]]]
                self.assertEqual(runs, expected)

    def test_python_pin_supports_tomllib_and_filtered_tar_extraction(self):
        version = (ROOT / ".python-version").read_text().strip()
        self.assertRegex(version, r"^3\.[0-9]+\.[0-9]+$")
        self.assertGreaterEqual(tuple(map(int, version.split("."))), (3, 12, 0))

    def test_python_bootstrap_rejects_unverified_uv_before_executing_it(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = pathlib.Path(temporary)
            executable = directory / "uv"
            executable.write_text('#!/bin/sh\nprintf executed > "$SCM_SDK_TEST_MARKER"\nprintf "uv 0.13.1\\n"\n')
            executable.chmod(0o700)
            marker = directory / "executed"
            path_file = directory / "path"
            path_file.touch()
            environment = {**os.environ,
                "PATH": str(directory) + os.pathsep + os.environ["PATH"],
                "CI_UV_VERSION": "0.13.1",
                "SCM_SDK_UV_EXECUTABLE": str(executable),
                "SCM_SDK_TEST_MARKER": str(marker),
                "UV_PYTHON_INSTALL_DIR": str(directory / "python"),
                "UV_PYTHON_BIN_DIR": str(directory / "bin"),
                "GITHUB_PATH": str(path_file)}
            result = subprocess.run(["bash", "scripts/bootstrap-python.sh"], cwd=ROOT,
                env=environment, text=True, capture_output=True, timeout=10)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("installed uv executable checksum does not match", result.stderr)
            self.assertFalse(marker.exists(), "An unverified uv executable ran")
            self.assertEqual(path_file.read_text(), "")

    def test_uv_integrity_checks_reject_unsupported_hosts_stale_pins_and_changed_bytes(self):
        script = r'''
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const crypto = require("node:crypto");
const checks = require(path.join(process.argv[1], "scripts/uv-integrity.cjs"));
const pinfile = path.join(process.argv[1], "scripts/uv-checksums.json");
const pins = checks.loadPins(pinfile, "0.13.1");
for (const [platform, arch, musl, target] of [
  ["linux", "x64", false, "x86_64-unknown-linux-gnu"],
  ["linux", "x64", true, "x86_64-unknown-linux-musl"],
  ["linux", "arm64", false, "aarch64-unknown-linux-gnu"],
  ["linux", "arm64", true, "aarch64-unknown-linux-musl"],
  ["darwin", "arm64", false, "aarch64-apple-darwin"],
  ["win32", "x64", false, "x86_64-pc-windows-msvc"],
]) assert.equal(checks.resolveTarget(platform, arch, musl), target);
for (const host of [["freebsd", "x64"], ["darwin", "x64"], ["win32", "arm64"], ["linux", "ppc64"]])
  assert.throws(() => checks.resolveTarget(...host), /no reviewed checksum/);
assert.throws(() => checks.loadPins(pinfile, "0.13.2"), /not reviewed/);
const filename = path.join(process.argv[2], "uv fixture with spaces");
fs.writeFileSync(filename, "reviewed bytes");
const hash = crypto.createHash("sha256").update("reviewed bytes").digest("hex");
checks.verifyBinary(filename, hash);
fs.appendFileSync(filename, "changed");
assert.throws(() => checks.verifyBinary(filename, hash), /checksum does not match/);
delete pins.targets["aarch64-apple-darwin"];
const incomplete = path.join(process.argv[2], "incomplete.json");
fs.writeFileSync(incomplete, JSON.stringify(pins));
assert.throws(() => checks.loadPins(incomplete, "0.13.1"), /not reviewed/);
'''
        with tempfile.TemporaryDirectory() as temporary:
            result = subprocess.run([shutil.which("node"), "-e", script, str(ROOT), temporary],
                text=True, capture_output=True, timeout=10)
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_uv_selection_creates_distinct_empty_tool_caches(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = pathlib.Path(temporary)
            output = directory / "output"
            environment = {**os.environ, "CI_UV_VERSION": "0.13.1",
                "RUNNER_TEMP": temporary, "GITHUB_OUTPUT": str(output)}
            for _ in range(2):
                result = subprocess.run([shutil.which("node"), "scripts/uv-integrity.cjs", "select"],
                    cwd=ROOT, env=environment, text=True, capture_output=True, timeout=10)
                self.assertEqual(result.returncode, 0, result.stderr)
            lines = output.read_text().splitlines()
            caches = [pathlib.Path(line.removeprefix("tool-cache=")) for line in lines
                      if line.startswith("tool-cache=")]
            self.assertEqual(len(caches), 2)
            self.assertNotEqual(caches[0], caches[1])
            for cache in caches:
                self.assertEqual(cache.parent, directory)
                self.assertEqual(list(cache.iterdir()), [])


class _PublicationGuard(unittest.TestCase):
    def check_publication(self):
        status = json.loads((ROOT / "docs/phase-status.json").read_text())
        publications = [phase["registry_publication"] for phase in status["phases"]
                        if "registry_publication" in phase]
        self.assertTrue(publications, "Preserve historical publication evidence")
        publication = publications[-1]
        self.assertIn(publication.get("status"), {"verified_existing_publication", "published_and_verified"})
        files = [ROOT / "README.md", ROOT / "CHANGELOG.md", *sorted((ROOT / "docs").glob("*.md"))]
        obsolete = re.compile(r"currently unpublished|no registry publication has occurred|"
                              r"registry publication has not occurred|"
                              r"(?:crate|package)\s+is\s+not\s+published|"
                              r"current\s+unpublished workspace|0\.1\.0\s*[—-]\s*Unreleased", re.I)
        for path in files:
            with self.subTest(path=path.relative_to(ROOT)):
                self.assertIsNone(obsolete.search(path.read_text().replace("**", "")))
        for relative in ("CHANGELOG.md", "docs/STABILITY.md", "docs/SECURITY.md"):
            self.assertIn("crates.io", (ROOT / relative).read_text())
        workspace_version = tomllib.loads((ROOT / "crates/scm-sdk/Cargo.toml").read_text())["package"]["version"]
        if workspace_version != publication["version"]:
            return  # Only receipt-specific assertions depend on the development version.
        evidence = publication["evidence"]
        self.assertEqual(evidence, f"docs/checks/release-registry-{workspace_version}.json")
        receipt_path = ROOT / evidence
        self.assertFalse(receipt_path.is_symlink())
        self.assertTrue(receipt_path.resolve().is_relative_to(ROOT.resolve()))
        receipt = json.loads(receipt_path.read_text())
        self.assertEqual(receipt["schemaVersion"], 1)
        self.assertEqual(receipt["registry"], "crates.io")
        self.assertEqual(receipt["package"], "scm-sdk")
        self.assertEqual(publication["version"], receipt["version"])
        self.assertIs(receipt["yanked"], False)
        self.assertIn("cdot65", receipt["ownerLogins"])
        self.assertRegex(receipt["archiveSha256"], r"^[a-f0-9]{64}$")
        self.assertRegex(receipt["sourceCommit"], r"^[a-f0-9]{40}$")
        self.assertRegex(receipt["publishedAt"], r"^\d{4}-\d{2}-\d{2}T")
        if "source_commit" in publication:
            self.assertEqual(publication["source_commit"], receipt["sourceCommit"])
        changelog = (ROOT / "CHANGELOG.md").read_text()
        self.assertTrue("](" + evidence + ")" in changelog or "`" + evidence + "`" in changelog,
                        "Use an explicit receipt link or inline-code repository path")


class PublicationFixtureTests(unittest.TestCase):

    def test_release_document_guards_run_when_the_development_version_changes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            fixtures = {
                "docs/phase-status.json": json.dumps({"phases": [{"registry_publication": {
                    "status": "published_and_verified", "version": "0.1.1", "evidence": "not-needed.json",
                }}]}),
                "crates/scm-sdk/Cargo.toml": '[package]\nversion = "0.2.0"\n',
                "README.md": "Development documentation",
                "CHANGELOG.md": "See crates.io",
                "docs/STABILITY.md": "See crates.io",
                "docs/SECURITY.md": "See crates.io",
            }
            for name, content in fixtures.items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content)
            def run_guard():
                result = unittest.TestResult()
                with mock.patch.object(sys.modules[__name__], "ROOT", root):
                    _PublicationGuard("check_publication").run(result)
                return result
            good = run_guard()
            self.assertTrue(good.wasSuccessful(), good.errors)
            self.assertFalse(good.skipped)
            (root / "README.md").write_text("The crate is currently unpublished")
            self.assertFalse(run_guard().wasSuccessful())
            (root / "README.md").write_text(fixtures["README.md"])
            (root / "docs/STABILITY.md").write_text("Registry reference missing")
            self.assertFalse(run_guard().wasSuccessful())

    def test_release_documents_require_a_valid_linked_registry_receipt(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            evidence = "docs/checks/release-registry-0.2.2.json"
            receipt = {"schemaVersion": 1, "registry": "crates.io", "package": "scm-sdk",
                       "version": "0.2.2", "yanked": False, "ownerLogins": ["cdot65"],
                       "archiveSha256": "a" * 64, "sourceCommit": "b" * 40,
                       "publishedAt": "2026-10-19T12:00:00Z"}
            publication = {"status": "published_and_verified", "version": "0.2.2",
                           "source_commit": "b" * 40, "evidence": evidence}
            fixtures = {
                "docs/phase-status.json": json.dumps({"phases": [{"registry_publication": publication}]}),
                "crates/scm-sdk/Cargo.toml": '[package]\nversion = "0.2.2"\n',
                "README.md": "Release documentation",
                "CHANGELOG.md": "See crates.io [registry receipt](" + evidence + ")",
                "docs/STABILITY.md": "See crates.io", "docs/SECURITY.md": "See crates.io",
                evidence: json.dumps(receipt),
            }
            for name, content in fixtures.items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content)

            def run_guard():
                result = unittest.TestResult()
                with mock.patch.object(sys.modules[__name__], "ROOT", root):
                    _PublicationGuard("check_publication").run(result)
                return result

            self.assertTrue(run_guard().wasSuccessful())
            for change in ({"archiveSha256": "invalid"}, {"sourceCommit": "c" * 40},
                           {"version": "0.2.1"}, {"yanked": True}, {"ownerLogins": []}):
                with self.subTest(change=change):
                    (root / evidence).write_text(json.dumps(receipt | change))
                    self.assertFalse(run_guard().wasSuccessful())
            (root / evidence).write_text(fixtures[evidence])
            (root / "CHANGELOG.md").write_text("See crates.io `" + evidence + "`")
            self.assertTrue(run_guard().wasSuccessful())
            (root / "CHANGELOG.md").write_text("See crates.io " + evidence)
            self.assertFalse(run_guard().wasSuccessful())
            (root / "CHANGELOG.md").write_text(fixtures["CHANGELOG.md"])
            (root / evidence).unlink()
            self.assertFalse(run_guard().wasSuccessful())
