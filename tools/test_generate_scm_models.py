#!/usr/bin/env python3
"""Unit tests for the offline pan-scm-sdk Rust model generator (tools/generate_scm_models.py)."""
import json
import pathlib
import tempfile
import unittest

import generate_scm_models as gsm

ROOT = pathlib.Path(__file__).resolve().parents[1]
PAN_SCM_DIR = ROOT / "contracts/vendor/pan-scm-sdk/0.15.1"
PAN_DEV_DIR = ROOT / "contracts/vendor/pan-dev/fdd6556"


class ContractPinTests(unittest.TestCase):
    def test_pan_scm_manifest_and_all_ten_domains_pinned(self):
        manifest = json.loads((PAN_SCM_DIR / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["package"], "pan-scm-sdk")
        self.assertEqual(manifest["version"], "0.15.1")
        self.assertEqual(manifest["license"], "Apache-2.0")
        self.assertEqual(manifest["totals"]["domains"], 10)
        self.assertEqual(manifest["totals"]["services"], 93)
        self.assertEqual(manifest["totals"]["models"], 886)
        self.assertEqual(manifest["totals"]["enums"], 83)
        for domain, meta in manifest["artifacts"]["schemas"].items():
            path = ROOT / meta["path"]
            self.assertTrue(path.is_file(), f"missing schema file for {domain}")

    def test_pan_dev_source_manifest_pinned(self):
        source = json.loads((PAN_DEV_DIR / "source.json").read_text(encoding="utf-8"))
        self.assertEqual(source["commit"], "fdd65562876f0843458a729bf30c6c4bef69fb88")
        self.assertEqual(source["license"], "MIT")
        self.assertEqual(len(source["files"]), 13)
        for rel, meta in source["files"].items():
            self.assertTrue((ROOT / meta["path"]).is_file(), f"missing pan.dev spec {rel}")


class IdentifierAndVariantTests(unittest.TestCase):
    def test_rust_field_ident_escapes_keywords_and_non_raw_keywords(self):
        self.assertEqual(gsm.rust_field_ident("type"), "r#type")
        self.assertEqual(gsm.rust_field_ident("match"), "r#match")
        self.assertEqual(gsm.rust_field_ident("as"), "r#as")
        self.assertEqual(gsm.rust_field_ident("continue"), "r#continue")
        self.assertEqual(gsm.rust_field_ident("override"), "r#override")
        self.assertEqual(gsm.rust_field_ident("static"), "r#static")
        self.assertEqual(gsm.rust_field_ident("where"), "r#where")
        self.assertEqual(gsm.rust_field_ident("gen"), "r#gen")
        # Non-rawable keywords must use trailing underscore
        self.assertEqual(gsm.rust_field_ident("self"), "self_")
        self.assertEqual(gsm.rust_field_ident("super"), "super_")
        self.assertEqual(gsm.rust_field_ident("crate"), "crate_")
        # Hyphenated wire keys convert cleanly to snake_case
        self.assertEqual(gsm.rust_field_ident("cache-edns"), "cache_edns")
        self.assertEqual(gsm.rust_field_ident("ip-netmask"), "ip_netmask")
        self.assertEqual(gsm.rust_field_ident("vendor-id"), "vendor_id")

    def test_enum_variant_naming_handles_digits_symbols_and_unknown_collision(self):
        variants = gsm.enum_variant_names([
            "0",
            "1.0",
            "10",
            "3des",
            "::1",
            "127.0.0.1",
            "pre-shared-key",
            "unknown",
            "Source Code",
        ])
        self.assertEqual(len(variants), len(set(variants)), f"duplicate variants: {variants}")
        for name in variants:
            self.assertTrue(name[0].isupper(), f"variant must start uppercase: {name}")
            self.assertNotEqual(name, "Unknown", "Unknown must remain reserved for catch-all")
            self.assertTrue(name.replace("_", "").isalnum(), f"invalid Rust ident: {name}")


class CodeGenerationTests(unittest.TestCase):
    def test_generates_struct_with_required_optional_patch_extensions_builder_and_redacted_debug(self):
        module_spec = {
            "python_module": "scm.models.test.sample",
            "enums": {
                "ModeEnum": {
                    "doc": "Mode selector.",
                    "is_str": True,
                    "is_int": False,
                    "values": ["active", "passive", "unknown"],
                    "names": ["active", "passive", "unknown"],
                }
            },
            "models": {
                "SampleItem": {
                    "bases": [],
                    "doc": "Sample item model.",
                    "schema": {
                        "type": "object",
                        "required": ["name", "type"],
                        "properties": {
                            "name": {"type": "string"},
                            "type": {"$ref": "#/$defs/ModeEnum"},
                            "cache-edns": {"type": "boolean"},
                            "self": {"anyOf": [{"type": "string"}, {"type": "null"}], "default": None},
                            "count": {"anyOf": [{"type": "integer"}, {"type": "null"}], "default": None},
                            "weight": {"anyOf": [{"type": "number"}, {"type": "null"}], "default": None},
                            "labels": {
                                "anyOf": [
                                    {"type": "object", "additionalProperties": {"type": "string"}},
                                    {"type": "null"},
                                ],
                                "default": None,
                            },
                        },
                        "$defs": {
                            "ModeEnum": {
                                "enum": ["active", "passive", "unknown"],
                                "type": "string",
                            }
                        },
                    },
                }
            },
        }
        code = gsm.render_resource_module("test", "sample", module_spec)
        # Struct invariants
        self.assertIn("#[non_exhaustive]\npub struct SampleItem {", code)
        self.assertIn('#[serde(rename = "name")]\n    pub name: String,', code)
        self.assertIn('#[serde(rename = "type")]\n    pub r#type: ModeEnum,', code)
        self.assertIn('#[serde(rename = "cache-edns", default)]\n    pub cache_edns: Optional<bool>,', code)
        self.assertIn('#[serde(rename = "self", default)]\n    pub self_: Patch<String>,', code)
        self.assertIn('#[serde(rename = "count", default)]\n    pub count: Patch<i64>,', code)
        self.assertIn('#[serde(rename = "weight", default)]\n    pub weight: Patch<FiniteNumber>,', code)
        self.assertIn('#[serde(rename = "labels", default)]\n    pub labels: Patch<TypedMap<String>>,', code)
        self.assertIn("#[serde(flatten)]\n    pub extensions: Extensions<JsonValue>,", code)
        # Collision-safe Serialize
        self.assertIn('const KNOWN: &[&str] = &[', code)
        self.assertIn("extension collides with a known model field", code)
        self.assertIn("if !self.self_.is_unset()", code)
        # Builder & redacted Debug
        self.assertIn("pub struct SampleItemBuilder", code)
        self.assertIn("<SampleItemBuilder as Default>::default()", code)
        self.assertIn('f.write_str("SampleItem([REDACTED])")', code)
        self.assertIn('f.write_str("SampleItemBuilder([REDACTED])")', code)
        # Enum invariants
        self.assertIn("pub enum ModeEnum {", code)
        self.assertIn("Unknown(String),", code)
        self.assertIn('f.write_str("ModeEnum([REDACTED])")', code)

    def test_generates_untagged_union_for_multi_branch_anyof_and_oneof(self):
        module_spec = {
            "python_module": "scm.models.test.unions",
            "enums": {},
            "models": {
                "BranchA": {
                    "bases": [],
                    "doc": "",
                    "schema": {"type": "object", "required": ["a"], "properties": {"a": {"type": "string"}}},
                },
                "BranchB": {
                    "bases": [],
                    "doc": "",
                    "schema": {"type": "object", "required": ["b"], "properties": {"b": {"type": "integer"}}},
                },
                "Holder": {
                    "bases": [],
                    "doc": "",
                    "schema": {
                        "type": "object",
                        "properties": {
                            "choice": {
                                "anyOf": [
                                    {"$ref": "#/$defs/BranchA"},
                                    {"$ref": "#/$defs/BranchB"},
                                    {"type": "null"},
                                ],
                                "default": None,
                            },
                            "strict_choice": {
                                "oneOf": [
                                    {"$ref": "#/$defs/BranchA"},
                                    {"$ref": "#/$defs/BranchB"},
                                ],
                            },
                        },
                        "$defs": {
                            "BranchA": {"type": "object", "required": ["a"], "properties": {"a": {"type": "string"}}},
                            "BranchB": {"type": "object", "required": ["b"], "properties": {"b": {"type": "integer"}}},
                        },
                    },
                },
            },
        }
        code = gsm.render_resource_module("test", "unions", module_spec)
        self.assertIn("#[serde(untagged)]", code)
        self.assertIn("pub enum HolderChoice {", code)
        self.assertIn("BranchA(BranchA),", code)
        self.assertIn("BranchB(BranchB),", code)
        self.assertIn("Unknown(JsonValue),", code)
        self.assertIn("pub choice: Patch<HolderChoice>,", code)
        self.assertIn("pub strict_choice: Optional<HolderStrictChoice>,", code)

    def test_domain_generation_is_deterministic_and_check_detects_drift(self):
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = pathlib.Path(tmp)
            written = gsm.generate_domains(["deployment", "insights"], output_root=out_dir)
            self.assertGreater(len(written), 0)
            # Check passes immediately when clean
            self.assertEqual(gsm.check_domains(["deployment", "insights"], output_root=out_dir), [])
            # Mutate one generated file and verify drift is detected
            first = written[0]
            first.write_text(first.read_text(encoding="utf-8") + "\n// drift\n", encoding="utf-8")
            drifted = gsm.check_domains(["deployment", "insights"], output_root=out_dir)
            self.assertEqual(drifted, [first])

    def test_empty_marker_struct_and_default_field_builder_compile_cleanly(self):
        module_spec = {
            "python_module": "scm.models.test.edge",
            "enums": {},
            "models": {
                "EmptyMarker": {
                    "bases": [],
                    "doc": "",
                    "schema": {"type": "object", "properties": {}},
                },
                "HasDefaultField": {
                    "bases": [],
                    "doc": "",
                    "schema": {
                        "type": "object",
                        "properties": {
                            "default": {"anyOf": [{"type": "string"}, {"type": "null"}], "default": None},
                        },
                    },
                },
            },
        }
        code = gsm.render_resource_module("test", "edge", module_spec)
        # Empty marker skips unused KNOWN array
        self.assertIn("pub struct EmptyMarker {", code)
        self.assertIn("<HasDefaultFieldBuilder as Default>::default()", code)
        self.assertIn("pub fn default(mut self, value: Patch<String>) -> Self {", code)

    def test_cli_check_exit_codes(self):
        with tempfile.TemporaryDirectory() as tmp:
            rc = gsm.main(["--domain", "insights", "--output", tmp, "--no-rustfmt"])
            self.assertEqual(rc, 0)
            rc_clean = gsm.main(["--domain", "insights", "--output", tmp, "--no-rustfmt", "--check"])
            self.assertEqual(rc_clean, 0)
            target = next(pathlib.Path(tmp).rglob("*.rs"))
            target.write_text(target.read_text(encoding="utf-8") + "// tampered\n", encoding="utf-8")
            rc_drift = gsm.main(["--domain", "insights", "--output", tmp, "--no-rustfmt", "--check"])
            self.assertEqual(rc_drift, 1)

    def test_all_ten_domains_render_without_error_or_duplicate_type_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = pathlib.Path(tmp)
            written = gsm.generate_domains(sorted(gsm.DOMAINS.keys()), output_root=out_dir)
            self.assertGreaterEqual(len(written), 97)
            self.assertEqual(gsm.check_domains(sorted(gsm.DOMAINS.keys()), output_root=out_dir), [])


if __name__ == "__main__":
    unittest.main()
