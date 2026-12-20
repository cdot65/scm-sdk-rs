"""Current thin workflow contract plus preserved independent CI product fixtures."""
import ast
import hashlib
import json
from pathlib import Path
import re
import tempfile
import unittest
from unittest import mock

import current_source
from ci_product_assertions import CiProductTests, PublicationFixtureTests

ROOT = Path(__file__).resolve().parents[1]


class CurrentCiContractTests(unittest.TestCase):
    def test_active_workflows_are_ci_and_publish_on_ubuntu_latest(self):
        workflows = sorted(p.name for p in (ROOT / ".forgejo/workflows").iterdir())
        self.assertEqual(workflows, ["ci.yml", "publish.yml"])
        ci = (ROOT / ".forgejo/workflows/ci.yml").read_text()
        self.assertIn("name: SCM SDK CI\n", ci)
        self.assertEqual(
            re.findall(r"^  ([a-z][a-z0-9-]*):$", ci.split("\njobs:\n", 1)[1], re.M),
            ["static-checks", "rust-1-99", "rust-msrv-1-89"],
        )
        self.assertIn("runs-on: ubuntu-latest", ci)
        self.assertIn("cargo +1.99.0 publish -p scm-sdk --dry-run --locked", ci)
        self.assertNotIn("goshawks.io/", ci)

    def test_ci_workflow_is_read_only_cancellable_and_credential_free(self):
        ci = (ROOT / ".forgejo/workflows/ci.yml").read_text()
        self.assertEqual(
            set(re.findall(r"^  ([a-z_]+):", ci.split("\non:\n", 1)[1].split("\npermissions:", 1)[0], re.M)),
            {"push", "pull_request", "workflow_dispatch"},
        )
        self.assertIn("permissions:\n  contents: read\n", ci)
        self.assertIn("group: scm-sdk-ci-${{ github.event.pull_request.number || github.ref }}", ci)
        self.assertIn("cancel-in-progress: true", ci)
        for forbidden in ("secrets.", "secrets:", "workflow_run", "pull_request_target"):
            self.assertNotIn(forbidden, ci)

    def test_publish_workflow_defaults_to_dry_run_and_requires_crates_token(self):
        publish = (ROOT / ".forgejo/workflows/publish.yml").read_text()
        self.assertIn("name: Publish scm-sdk to crates.io\n", publish)
        self.assertIn("permissions:\n  contents: read\n", publish)
        self.assertIn("cancel-in-progress: false", publish)
        self.assertIn("default: true", publish)
        self.assertIn("cargo +1.99.0 publish -p scm-sdk --dry-run --locked", publish)
        self.assertIn("CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}", publish)
        self.assertIn("cargo +1.99.0 publish -p scm-sdk --locked", publish)
        self.assertNotIn("goshawks.io/", publish)

    def test_project_input_argument_matches_qualified_mount_and_package_file_layout(self):
        # This is the fixed public ordinary-pool interface, not an alternate
        # discovery path or fallback to the old custom source-worker layout.
        wrapper = (ROOT / "tools/check-source.cjs").read_text()
        match = re.search(r"'--inputs-dir',\s*'([^']+)'", wrapper)
        self.assertIsNotNone(match)
        self.assertEqual(match.group(1), "/inputs")
        with tempfile.TemporaryDirectory(prefix="sdk-input-mount-contract-") as temporary:
            base = Path(temporary).resolve()
            supplied = base / "inputs"
            payload = b"public synthetic input-layout fixture"
            file = supplied / "fixture-package" / "source.tar.gz"
            file.parent.mkdir(parents=True)
            file.write_bytes(payload)
            fixture = {"package": "fixture-package", "file": "source.tar.gz",
                       "size": len(payload), "sha256": hashlib.sha256(payload).hexdigest()}
            with mock.patch.object(current_source, "manifests", return_value={"fixture.json": fixture}):
                self.assertEqual(current_source.approved_inputs(ROOT, supplied), {"fixture.json": file})
                with self.assertRaises(FileNotFoundError):
                    current_source.approved_inputs(ROOT, base / "data" / "inputs")

    def test_all_original_ci_methods_are_classified_and_original_source_is_exact(self):
        coverage = json.loads((ROOT / "docs/current-source-coverage.json").read_text())
        original = (ROOT / coverage["original_ci_suite"]["path"]).read_bytes()
        self.assertEqual(hashlib.sha256(original).hexdigest(), coverage["original_ci_suite"]["sha256"])
        module = ast.parse(original)
        original_methods = {m.name: m for cls in module.body if isinstance(cls, ast.ClassDef)
                            for m in cls.body if isinstance(m, ast.FunctionDef)}
        rows = coverage["original_ci_suite"]["methods"]
        self.assertEqual({r["method"] for r in rows}, set(original_methods))
        self.assertEqual(len(rows), 37)
        for row in rows:
            source = ast.get_source_segment(original.decode(), original_methods[row["method"]])
            self.assertEqual(hashlib.sha256(source.encode()).hexdigest(), row["original_method_sha256"])

    def test_extracted_independent_product_method_bodies_are_unchanged(self):
        coverage = json.loads((ROOT / "docs/current-source-coverage.json").read_text())
        text = (ROOT / "tools/ci_product_assertions.py").read_text()
        module = ast.parse(text)
        methods = {m.name: ast.get_source_segment(text, m) for cls in module.body if isinstance(cls, ast.ClassDef)
                   for m in cls.body if isinstance(m, ast.FunctionDef)}
        rows = [r for r in coverage["original_ci_suite"]["methods"]
                if r["disposition"] == "retained_exact_product_or_synthetic_assertion"]
        self.assertEqual(len(rows), 10)
        for row in rows:
            self.assertEqual(hashlib.sha256(methods[row["method"]].encode()).hexdigest(),
                             row["original_method_sha256"])
        self.assertNotIn("WORKFLOW =", text)
        self.assertNotIn(".forgejo/workflows/ci.yml", text)

    def test_old_assertion_commands_and_rust_results_are_not_relabelled(self):
        coverage = json.loads((ROOT / "docs/current-source-coverage.json").read_text())
        old = json.loads((ROOT / "docs/verification-coverage.json").read_text())
        self.assertEqual([(r["id"], r["original_command"]) for r in coverage["assertions"]],
                         [(r["id"], r["source_command"]) for r in old["source_assertions"]])
        self.assertTrue(all(r["current_command_executed_by_this_record"] is False
                            for r in coverage["assertions"]))
        self.assertIn("private or protected admission", coverage["not_granted"])
        self.assertEqual(coverage["overall_destination_readiness"],
                         "pending remaining protected, profile, source, consumer and package gates")
        reuse = json.loads((ROOT / "docs/evidence-reuse.json").read_text())
        self.assertEqual(len(reuse["original_rust_statuses"]), 48)
        self.assertEqual(reuse["original_run"]["id"], 5563)
        self.assertEqual(reuse["disposition"], "reused_unchanged_impact_not_new_execution")


if __name__ == "__main__":
    unittest.main()
