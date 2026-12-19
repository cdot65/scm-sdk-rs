#!/usr/bin/env python3
"""Offline deterministic Rust model generator for pinned pan-scm-sdk 0.15.1 schemas.

Reads canonical Pydantic v2 JSON schemas from `contracts/vendor/pan-scm-sdk/0.15.1/schemas/`
using Python's standard library only (no runtime dependency on pydantic or PyYAML).
Generated Rust modules preserve every scm-sdk invariant:
- `#![forbid(unsafe_code)]` compatible, MSRV 1.89.0 & 1.99.0 clean
- `#[non_exhaustive]` structs and enums
- Lossless omission vs. explicit `null` vs. value (`Optional<T>`, `Patch<T>`, `Nullable<T>`)
- Unknown wire fields preserved in `Extensions<JsonValue>` with collision-checked `Serialize`
- Ergonomic builders and redacted `fmt::Debug` on every struct, builder, and enum
"""
import argparse
import json
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
PAN_SCM_VERSION = "0.15.1"
SCHEMA_DIR = ROOT / "contracts/vendor/pan-scm-sdk" / PAN_SCM_VERSION / "schemas"
DEFAULT_OUTPUT_ROOT = ROOT / "crates/scm-sdk/src/models"

DOMAINS = {
    "deployment": ("prisma_access", "prisma_access_deployment"),
    "mobile_agent": ("prisma_access", "prisma_access_mobile_agent"),
    "insights": ("prisma_access", "prisma_access_insights"),
    "operations": ("strata", "strata_operations"),
    "setup": ("strata", "strata_setup"),
    "objects": ("strata", "strata_objects"),
    "security": ("strata", "strata_security"),
    "identity": ("strata", "strata_identity"),
    "network": ("strata", "strata_network"),
    "incidents": ("strata", "strata_incidents"),
}

# Keywords that cannot use raw identifier syntax `r#...` in Rust.
NON_RAW_KEYWORDS = {"self", "super", "crate", "Self"}

# All remaining Rust strict + reserved keywords (including Edition 2024 `gen`).
RAW_KEYWORDS = {
    "as", "break", "const", "continue", "else", "enum", "extern", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
    "pub", "ref", "return", "static", "struct", "trait", "true", "type", "unsafe",
    "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box",
    "do", "final", "macro", "override", "priv", "try", "typeof", "unsized",
    "virtual", "yield", "gen",
}

# Identifiers reserved by generated struct/builder APIs.
BUILDER_RESERVED = {"extensions", "extension", "build", "builder"}

# Live-verified Palo Alto SCM / Prisma Access wire-compatibility overlays:
#
# 1. Fields marked required in pinned pan-scm-sdk 0.15.1 schemas that live API
#    responses omit in valid 200 OK payloads (modeled losslessly as Patch<T>).
LIVE_OPTIONAL_FIELDS: dict[tuple[str, str, str], set[str]] = {
    ("insights", "common", "InsightsResponseHeader"): {"queryInput"},
}

# 2. Integer response fields that live SCM may return as base-10 numeric strings
#    (e.g. predefined applications returning `"risk": "4"`), which Python Pydantic
#    coerces implicitly. Rust keeps `pub <field>: i64` and accepts either wire type.
LIVE_STRING_OR_INT_FIELDS: dict[tuple[str, str, str], set[str]] = {
    ("objects", "application", "ApplicationResponseModel"): {"risk"},
}


def rust_string_literal(value: str) -> str:
    return json.dumps(value)


def rust_module_ident(py_stem: str) -> str:
    cleaned = py_stem.lstrip("_")
    cleaned = re.sub(r"[^a-zA-Z0-9_]", "_", cleaned).lower()
    if not cleaned or cleaned[0].isdigit():
        cleaned = f"m_{cleaned}"
    if cleaned in NON_RAW_KEYWORDS or cleaned in RAW_KEYWORDS:
        cleaned = f"{cleaned}_"
    return cleaned


def rust_field_ident(wire_name: str) -> str:
    # Convert hyphenated or camelCase wire keys to clean snake_case.
    ident = re.sub(r"[^a-zA-Z0-9_]", "_", wire_name)
    ident = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", ident).lower()
    ident = re.sub(r"_+", "_", ident).strip("_")
    if not ident:
        ident = "field"
    if ident[0].isdigit():
        ident = f"f_{ident}"
    if ident in NON_RAW_KEYWORDS or ident in BUILDER_RESERVED:
        return f"{ident}_"
    if ident in RAW_KEYWORDS:
        return f"r#{ident}"
    return ident


def to_pascal_case(raw: str) -> str:
    # Preserve dots between digits (`1.0` -> `1Dot0`) and colons (`::1` -> `ColonColon1`).
    text = raw
    text = re.sub(r"(?<=\d)\.(?=\d)", " Dot ", text)
    text = text.replace("::", " Colon Colon ")
    text = text.replace(":", " Colon ")
    text = text.replace("/", " Slash ")
    text = text.replace("+", " Plus ")
    text = text.replace("*", " Star ")
    tokens = re.findall(r"[A-Za-z0-9]+", text)
    if not tokens:
        return "Empty"
    parts = []
    for token in tokens:
        # Split internal camelCase boundaries gently while preserving acronyms.
        sub = re.sub(r"([a-z0-9])([A-Z])", r"\1 \2", token).split()
        for piece in sub:
            parts.append(piece[0].upper() + piece[1:].lower() if piece.isupper() and len(piece) > 1 else piece[0].upper() + piece[1:])
    result = "".join(parts)
    if not result:
        return "Empty"
    if result[0].isdigit():
        result = f"V{result}"
    return result


def enum_variant_names(values: list[str]) -> list[str]:
    used = {"Unknown"}
    result = []
    for value in values:
        base = to_pascal_case(str(value))
        if base == "Unknown":
            base = "UnknownValue"
        candidate = base
        counter = 2
        while candidate in used:
            candidate = f"{base}_{counter}"
            counter += 1
        used.add(candidate)
        result.append(candidate)
    return result


def _branch_priority(schema: dict) -> int:
    """Order untagged union variants from most specific to most general."""
    if "$ref" in schema:
        return 1
    t = schema.get("type")
    if t == "object" or "properties" in schema:
        return 2
    if t == "array":
        return 3
    if t == "boolean":
        return 4
    if t == "integer":
        return 5
    if t == "number":
        return 6
    if "enum" in schema or "const" in schema:
        return 7
    if t == "string":
        return 8
    return 9


def _variant_label_for_rust_type(rust_type: str, schema: dict) -> str:
    if "$ref" in schema:
        ref_name = schema["$ref"].split("/")[-1]
        return to_pascal_case(ref_name)
    if rust_type.startswith("Vec<"):
        return "List"
    if rust_type.startswith("TypedMap<"):
        return "Map"
    simple = {
        "String": "String",
        "bool": "Bool",
        "i64": "Integer",
        "FiniteNumber": "Number",
        "JsonValue": "Value",
    }
    if rust_type in simple:
        return simple[rust_type]
    return to_pascal_case(rust_type)


class ModuleRenderer:
    def __init__(self, domain: str, mod_stem: str, module_spec: dict):
        self.domain = domain
        self.mod_stem = mod_stem
        self.module_spec = module_spec
        self.python_module = module_spec.get("python_module", f"scm.models.{domain}.{mod_stem}")

        # Collect all $defs referenced across every model in this resource module.
        self.all_defs: dict[str, dict] = {}
        for model in module_spec.get("models", {}).values():
            for dname, dschema in model.get("schema", {}).get("$defs", {}).items():
                self.all_defs.setdefault(dname, dschema)

        self.top_enums: dict[str, dict] = module_spec.get("enums", {})
        self.top_models: dict[str, dict] = module_spec.get("models", {})

        # Reserve every top-level and $def name so inline helpers never collide.
        self.reserved: set[str] = set(self.top_enums) | set(self.top_models) | set(self.all_defs)
        self.emitted_order: list[str] = []
        self.emitted_code: dict[str, str] = {}
        self.type_deps: dict[str, set[str]] = {}

    def alloc_name(self, base: str) -> str:
        candidate = to_pascal_case(base)
        if candidate not in self.reserved:
            self.reserved.add(candidate)
            return candidate
        counter = 2
        while f"{candidate}{counter}" in self.reserved:
            counter += 1
        name = f"{candidate}{counter}"
        self.reserved.add(name)
        return name

    def emit_string_enum(self, name: str, values: list[str], source_label: str) -> None:
        if name in self.emitted_code:
            return
        variants = enum_variant_names(values)
        lines = [
            f"/// Native typed enum derived from pan-scm-sdk {PAN_SCM_VERSION} (`{source_label}`).",
            "#[derive(Clone, PartialEq, Eq)]",
            "#[non_exhaustive]",
            f"pub enum {name} {{",
        ]
        for variant in variants:
            lines.append(f"    {variant},")
        lines.append("    Unknown(String),")
        lines.append("}")
        lines.append(f"impl {name} {{")
        lines.append("    pub fn as_str(&self) -> &str {")
        lines.append("        match self {")
        for variant, wire in zip(variants, values):
            lines.append(f"            Self::{variant} => {rust_string_literal(str(wire))},")
        lines.append("            Self::Unknown(value) => value.as_str(),")
        lines.append("        }")
        lines.append("    }")
        lines.append("}")
        lines.append(f"impl Serialize for {name} {{")
        lines.append("    fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {")
        lines.append("        serializer.serialize_str(self.as_str())")
        lines.append("    }")
        lines.append("}")
        lines.append(f"impl<'de> Deserialize<'de> for {name} {{")
        lines.append("    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {")
        lines.append("        let value = String::deserialize(deserializer)?;")
        lines.append("        Ok(match value.as_str() {")
        for variant, wire in zip(variants, values):
            lines.append(f"            {rust_string_literal(str(wire))} => Self::{variant},")
        lines.append("            _ => Self::Unknown(value),")
        lines.append("        })")
        lines.append("    }")
        lines.append("}")
        lines.append(f"impl fmt::Debug for {name} {{")
        lines.append("    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {")
        lines.append(f"        f.write_str({rust_string_literal(name + '([REDACTED])')})")
        lines.append("    }")
        lines.append("}")
        self.emitted_order.append(name)
        self.emitted_code[name] = "\n".join(lines) + "\n"

    def emit_untagged_union(self, name: str, branches: list[tuple[str, str]], source_label: str) -> None:
        if name in self.emitted_code:
            return
        used = {"Unknown"}
        variants = []
        for label, rust_ty in branches:
            cand = label if label != "Unknown" else "Variant"
            suffix = 2
            while cand in used:
                cand = f"{label}{suffix}"
                suffix += 1
            used.add(cand)
            variants.append((cand, rust_ty))

        lines = [
            f"/// Native typed union derived from pan-scm-sdk {PAN_SCM_VERSION} (`{source_label}`).",
            "#[derive(Clone, PartialEq, Serialize, Deserialize)]",
            "#[serde(untagged)]",
            "#[non_exhaustive]",
            f"pub enum {name} {{",
        ]
        for vname, vty in variants:
            lines.append(f"    {vname}({vty}),")
        lines.append("    Unknown(JsonValue),")
        lines.append("}")
        lines.append(f"impl fmt::Debug for {name} {{")
        lines.append("    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {")
        lines.append(f"        f.write_str({rust_string_literal(name + '([REDACTED])')})")
        lines.append("    }")
        lines.append("}")
        self.emitted_order.append(name)
        self.emitted_code[name] = "\n".join(lines) + "\n"

    def resolve_type(self, owner: str, field_hint: str, schema: dict) -> tuple[str, bool]:
        """Resolve a JSON schema node into `(rust_type, is_nullable)`."""
        if not isinstance(schema, dict) or not schema:
            return ("JsonValue", False)

        if "$ref" in schema:
            ref = schema["$ref"]
            target = ref.split("/")[-1]
            self.type_deps.setdefault(owner, set()).add(target)
            return (target, False)

        # Handle anyOf / oneOf unions
        union_key = "anyOf" if "anyOf" in schema else ("oneOf" if "oneOf" in schema else None)
        if union_key is not None:
            raw_branches = schema[union_key]
            nullable = any(isinstance(b, dict) and b.get("type") == "null" for b in raw_branches)
            non_null = [b for b in raw_branches if not (isinstance(b, dict) and b.get("type") == "null")]
            if not non_null:
                return ("JsonValue", True)
            if len(non_null) == 1:
                inner_ty, inner_null = self.resolve_type(owner, field_hint, non_null[0])
                return (inner_ty, nullable or inner_null)

            ordered = sorted(non_null, key=_branch_priority)
            resolved_branches: list[tuple[str, str]] = []
            seen_types: set[str] = set()
            for idx, branch in enumerate(ordered):
                bty, _ = self.resolve_type(owner, f"{field_hint}Variant{idx + 1}", branch)
                if bty in seen_types:
                    continue
                seen_types.add(bty)
                label = _variant_label_for_rust_type(bty, branch)
                resolved_branches.append((label, bty))

            if len(resolved_branches) == 1:
                return (resolved_branches[0][1], nullable)

            union_name = self.alloc_name(f"{owner}{to_pascal_case(field_hint)}")
            self.emit_untagged_union(union_name, resolved_branches, f"{self.python_module}.{owner}.{field_hint}")
            self.type_deps.setdefault(owner, set()).add(union_name)
            return (union_name, nullable)

        if "enum" in schema:
            values = [str(v) for v in schema["enum"]]
            enum_name = self.alloc_name(f"{owner}{to_pascal_case(field_hint)}")
            self.emit_string_enum(enum_name, values, f"{self.python_module}.{owner}.{field_hint}")
            self.type_deps.setdefault(owner, set()).add(enum_name)
            return (enum_name, False)

        if "const" in schema:
            val = schema["const"]
            if isinstance(val, bool):
                return ("bool", False)
            if isinstance(val, int):
                return ("i64", False)
            return ("String", False)

        t = schema.get("type")
        if t == "string":
            return ("String", False)
        if t == "integer":
            return ("i64", False)
        if t == "number":
            return ("FiniteNumber", False)
        if t == "boolean":
            return ("bool", False)
        if t == "null":
            return ("JsonValue", True)
        if t == "array":
            items = schema.get("items")
            if isinstance(items, dict) and items:
                item_ty, item_null = self.resolve_type(owner, f"{field_hint}Item", items)
                if item_null:
                    item_ty = f"Nullable<{item_ty}>"
                return (f"Vec<{item_ty}>", False)
            return ("Vec<JsonValue>", False)
        if t == "object" or "properties" in schema:
            props = schema.get("properties")
            if isinstance(props, dict) and props:
                inline_name = self.alloc_name(f"{owner}{to_pascal_case(field_hint)}")
                self.emit_struct(inline_name, schema, f"{self.python_module}.{owner}.{field_hint}")
                self.type_deps.setdefault(owner, set()).add(inline_name)
                return (inline_name, False)
            ap = schema.get("additionalProperties")
            if isinstance(ap, dict) and ap:
                val_ty, val_null = self.resolve_type(owner, f"{field_hint}Value", ap)
                if val_null:
                    val_ty = f"Nullable<{val_ty}>"
                return (f"TypedMap<{val_ty}>", False)
            return ("TypedMap<JsonValue>", False)

        return ("JsonValue", False)

    def emit_struct(self, name: str, schema: dict, source_label: str) -> None:
        if name in self.emitted_code:
            return
        props = schema.get("properties") or {}
        required_set = set(schema.get("required") or [])
        live_optional = LIVE_OPTIONAL_FIELDS.get((self.domain, self.mod_stem, name), set())
        live_int_or_str = LIVE_STRING_OR_INT_FIELDS.get((self.domain, self.mod_stem, name), set())

        fields = []
        used_idents = {"extensions"}
        for wire_name, prop_schema in props.items():
            ident = rust_field_ident(wire_name)
            base_ident = ident
            counter = 2
            while ident in used_idents:
                ident = f"{base_ident}_{counter}"
                counter += 1
            used_idents.add(ident)

            inner_ty, is_nullable = self.resolve_type(name, wire_name, prop_schema)
            is_required = wire_name in required_set and wire_name not in live_optional
            if wire_name in live_optional:
                is_nullable = True

            if is_required:
                if is_nullable:
                    field_ty = f"Nullable<{inner_ty}>"
                else:
                    field_ty = inner_ty
                kind = "required"
            else:
                if is_nullable:
                    field_ty = f"Patch<{inner_ty}>"
                    kind = "patch"
                else:
                    field_ty = f"Optional<{inner_ty}>"
                    kind = "optional"
            deserialize_with = (
                "super::super::support::deserialize_i64_or_string"
                if wire_name in live_int_or_str and field_ty == "i64"
                else None
            )
            fields.append((wire_name, ident, field_ty, kind, deserialize_with))

        lines = [
            f"/// Native typed contract derived from pan-scm-sdk {PAN_SCM_VERSION} (`{source_label}`).",
            "#[derive(Clone, PartialEq, Deserialize)]",
            "#[non_exhaustive]",
            f"pub struct {name} {{",
        ]
        for wire_name, ident, field_ty, kind, deserialize_with in fields:
            attrs = [f"rename = {rust_string_literal(wire_name)}"]
            if kind != "required":
                attrs.append("default")
            if deserialize_with is not None:
                attrs.append(f"deserialize_with = {rust_string_literal(deserialize_with)}")
            lines.append(f"    #[serde({', '.join(attrs)})]")
            lines.append(f"    pub {ident}: {field_ty},")
        lines.append("    #[serde(flatten)]")
        lines.append("    pub extensions: Extensions<JsonValue>,")
        lines.append("}")

        # Custom collision-checked Serialize preserving omitted vs null vs value.
        lines.append(f"impl Serialize for {name} {{")
        lines.append("    fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {")
        if fields:
            known_items = ", ".join(rust_string_literal(w) for w, _, _, _, _ in fields)
            lines.append(f"        const KNOWN: &[&str] = &[{known_items}];")
            lines.append("        if self.extensions.keys().any(|key| KNOWN.contains(&key.as_str())) {")
            lines.append('            return Err(serde::ser::Error::custom("extension collides with a known model field"));')
            lines.append("        }")
        lines.append("        let mut map = serializer.serialize_map(None)?;")
        for wire_name, ident, _, kind, _ in fields:
            if kind == "required":
                lines.append(f"        map.serialize_entry({rust_string_literal(wire_name)}, &self.{ident})?;")
            else:
                lines.append(f"        if !self.{ident}.is_unset() {{")
                lines.append(f"            map.serialize_entry({rust_string_literal(wire_name)}, &self.{ident})?;")
                lines.append("        }")
        lines.append("        for (key, value) in self.extensions.iter() {")
        lines.append("            map.serialize_entry(key, value)?;")
        lines.append("        }")
        lines.append("        map.end()")
        lines.append("    }")
        lines.append("}")

        builder_name = f"{name}Builder"
        lines.append(f"impl {name} {{")
        lines.append(f"    pub fn builder() -> {builder_name} {{")
        lines.append(f"        <{builder_name} as Default>::default()")
        lines.append("    }")
        lines.append("}")

        lines.append("#[derive(Default)]")
        lines.append(f"pub struct {builder_name} {{")
        for _, ident, field_ty, kind, _ in fields:
            bty = f"Option<{field_ty}>" if kind == "required" else field_ty
            lines.append(f"    {ident}: {bty},")
        lines.append("    extensions: Extensions<JsonValue>,")
        lines.append("}")

        lines.append(f"impl {builder_name} {{")
        for _, ident, field_ty, kind, _ in fields:
            lines.append(f"    pub fn {ident}(mut self, value: {field_ty}) -> Self {{")
            if kind == "required":
                lines.append(f"        self.{ident} = Some(value);")
            else:
                lines.append(f"        self.{ident} = value;")
            lines.append("        self")
            lines.append("    }")
        lines.append("    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {")
        lines.append("        self.extensions.insert(key.into(), value);")
        lines.append("        self")
        lines.append("    }")
        lines.append(f"    pub fn build(self) -> crate::Result<{name}> {{")
        lines.append(f"        Ok({name} {{")
        for _, ident, _, kind, _ in fields:
            if kind == "required":
                lines.append(
                    f"            {ident}: self.{ident}.ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,"
                )
            else:
                lines.append(f"            {ident}: self.{ident},")
        lines.append("            extensions: self.extensions,")
        lines.append("        })")
        lines.append("    }")
        lines.append("}")

        lines.append(f"impl fmt::Debug for {builder_name} {{")
        lines.append("    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {")
        lines.append(f"        f.write_str({rust_string_literal(builder_name + '([REDACTED])')})")
        lines.append("    }")
        lines.append("}")
        lines.append(f"impl fmt::Debug for {name} {{")
        lines.append("    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {")
        lines.append(f"        f.write_str({rust_string_literal(name + '([REDACTED])')})")
        lines.append("    }")
        lines.append("}")

        self.emitted_order.append(name)
        self.emitted_code[name] = "\n".join(lines) + "\n"

    def render(self) -> str:
        # 1. Emit top-level module enums.
        for ename, espec in self.top_enums.items():
            self.emit_string_enum(ename, [str(v) for v in espec["values"]], f"{self.python_module}.{ename}")

        # 2. Emit any $defs that were imported from external helper modules (e.g. `_interface_common`).
        for dname, dschema in sorted(self.all_defs.items()):
            if dname in self.top_enums or dname in self.top_models:
                continue
            if "enum" in dschema:
                self.emit_string_enum(dname, [str(v) for v in dschema["enum"]], f"{self.python_module}.{dname}")
            else:
                self.emit_struct(dname, dschema, f"{self.python_module}.{dname}")

        # 3. Emit all top-level module models.
        for mname, mspec in self.top_models.items():
            self.emit_struct(mname, mspec["schema"], f"{self.python_module}.{mname}")

        header = [
            f"//! Generated from pinned pan-scm-sdk {PAN_SCM_VERSION} schema (`{self.python_module}`).",
            "//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.",
            "#![allow(clippy::large_enum_variant, unused_imports)]",
            "use super::super::support::{Extensions, TypedMap};",
            "use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};",
            "use serde::{Deserialize, Serialize, ser::SerializeMap};",
            "use std::fmt;",
            "",
        ]
        body = "\n".join(self.emitted_code[name] for name in self.emitted_order)
        return "\n".join(header) + body


def render_resource_module(domain: str, mod_stem: str, module_spec: dict) -> str:
    return ModuleRenderer(domain, mod_stem, module_spec).render()


def rustfmt_source(content: str, label: str) -> str:
    formatter = shutil.which("rustfmt") or str(pathlib.Path.home() / ".cargo/bin/rustfmt")
    result = subprocess.run(
        [formatter, "+1.99.0", "--edition", "2024"],
        input=content,
        text=True,
        capture_output=True,
    )
    if result.returncode != 0:
        raise ValueError(f"Generated Rust syntax failure in {label}: {result.stderr[:2000]}")
    return result.stdout


def render_domain_files(domain: str, format_rust: bool = True) -> dict[pathlib.Path, str]:
    if domain not in DOMAINS:
        raise ValueError(f"Unknown domain: {domain}")
    namespace, dir_name = DOMAINS[domain]
    schema_path = SCHEMA_DIR / f"{domain}.json"
    doc = json.loads(schema_path.read_text(encoding="utf-8"))

    rel_files: dict[pathlib.Path, str] = {}
    mod_names = []
    for mod_stem, module_spec in sorted(doc["modules"].items()):
        rust_mod = rust_module_ident(mod_stem)
        mod_names.append(rust_mod)
        raw = render_resource_module(domain, mod_stem, module_spec)
        formatted = rustfmt_source(raw, f"{dir_name}/{rust_mod}.rs") if format_rust else raw
        rel_files[pathlib.Path(dir_name) / f"{rust_mod}.rs"] = formatted

    mod_rs_lines = [
        f"//! Generated {namespace}::{domain} model modules from pinned pan-scm-sdk {PAN_SCM_VERSION}.",
        "//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.",
    ]
    for rust_mod in sorted(mod_names):
        mod_rs_lines.append(f"pub mod {rust_mod};")
    mod_rs = "\n".join(mod_rs_lines) + "\n"
    if format_rust:
        mod_rs = rustfmt_source(mod_rs, f"{dir_name}/mod.rs")
    rel_files[pathlib.Path(dir_name) / "mod.rs"] = mod_rs
    return rel_files


def generate_domains(
    domains: list[str],
    output_root: pathlib.Path = DEFAULT_OUTPUT_ROOT,
    format_rust: bool = True,
) -> list[pathlib.Path]:
    written: list[pathlib.Path] = []
    for domain in domains:
        _, dir_name = DOMAINS[domain]
        rel_files = render_domain_files(domain, format_rust=format_rust)
        target_dir = output_root / dir_name
        target_dir.mkdir(parents=True, exist_ok=True)
        expected = {output_root / rel for rel in rel_files}
        # Clean stale files inside the domain directory.
        for existing in sorted(target_dir.glob("*.rs")):
            if existing not in expected:
                existing.unlink()
        for rel, content in sorted(rel_files.items()):
            target = output_root / rel
            target.write_text(content, encoding="utf-8")
            written.append(target)
    return sorted(written)


def check_domains(
    domains: list[str],
    output_root: pathlib.Path = DEFAULT_OUTPUT_ROOT,
    format_rust: bool = True,
) -> list[pathlib.Path]:
    drifted: list[pathlib.Path] = []
    for domain in domains:
        _, dir_name = DOMAINS[domain]
        rel_files = render_domain_files(domain, format_rust=format_rust)
        target_dir = output_root / dir_name
        expected = {output_root / rel for rel in rel_files}
        if target_dir.is_dir():
            for existing in sorted(target_dir.glob("*.rs")):
                if existing not in expected:
                    drifted.append(existing)
        for rel, content in sorted(rel_files.items()):
            target = output_root / rel
            if not target.is_file() or target.read_text(encoding="utf-8") != content:
                drifted.append(target)
    return sorted(drifted)


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--domain", action="append", choices=sorted(DOMAINS), help="Domain(s) to generate or check")
    parser.add_argument("--all", action="store_true", help="Target all 10 pan-scm-sdk domains")
    parser.add_argument("--output", type=pathlib.Path, default=DEFAULT_OUTPUT_ROOT, help="Output models directory")
    parser.add_argument("--check", action="store_true", help="Fail if generated files differ from disk")
    parser.add_argument("--no-rustfmt", action="store_true", help="Skip rustfmt formatting")
    args = parser.parse_args(argv)

    domains = sorted(DOMAINS) if args.all else (args.domain or [])
    if not domains:
        parser.error("Specify --all or at least one --domain")

    format_rust = not args.no_rustfmt
    if args.check:
        drifted = check_domains(domains, output_root=args.output, format_rust=format_rust)
        if drifted:
            for path in drifted:
                print(f"DRIFT: {path}", file=sys.stderr)
            return 1
        print(json.dumps({"status": "clean", "domains": domains}))
        return 0

    written = generate_domains(domains, output_root=args.output, format_rust=format_rust)
    print(json.dumps({"status": "generated", "domains": domains, "files": len(written)}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
