#!/usr/bin/env python3
"""Write the current product readset after a reviewed product change.

tools/current_source.py --static compares the checkout with
docs/current-source-readset.json and pins that document by hash. This tool is
the only writer. It never runs in CI. After it writes the document, copy the
printed digest into CURRENT_READSET_SHA in tools/current_source.py; that edit
is the review point for a product change.

The original migration policy (docs/current-source-policy.json) and the
original Rust evidence record (docs/evidence-reuse.json) are never rewritten.
The readset states whether that evidence can still be reused: it can only when
every original Rust input is byte-identical and none was added or removed.
"""
import argparse
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
POLICY = ROOT / "docs/current-source-policy.json"
READSET = ROOT / "docs/current-source-readset.json"
SECTIONS = ("rust_readset", "retained_product_readset", "protected_path_sets")
# Generation tools introduced by a reviewed change; they join the retained readset.
ADDED_TOOLS = (
    "tools/extract_pan_scm_sdk.py",
    "tools/generate_scm_models.py",
    "tools/spec-adoption-fixtures.mjs",
    "tools/spec_adoption.py",
    "tools/test_generate_scm_models.py",
    "tools/test_spec_adoption.py",
    "tools/vendor_openapi.py",
)
CHANGE = {
    "id": "spec-adoption-2026-12",
    "summary": "Adopt pan.dev 5c22b41 (Model Security, Red Team workspace scope, DLP) and the official "
               "AI Gateway specification PaloAltoNetworks/openapi 22c32c3, on top of the 0.2.6 diagnostics "
               "release, which had already changed Rust inputs without a readset.",
    "plan": "docs/spec-adoption-2026-12-plan.md",
    "affected_checks": "docs/evidence/spec-adoption-2026-12/local-verification.json",
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return (json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n").encode()


def tree(prefix):
    paths = []
    for path in sorted((ROOT / prefix).rglob("*")):
        if path.is_symlink():
            raise ValueError("Symlink in a protected tree: " + str(path.relative_to(ROOT)))
        if path.is_file():
            paths.append(path.relative_to(ROOT).as_posix())
    return paths


def rows(paths):
    return [{"path": path, "sha256": sha((ROOT / path).read_bytes())} for path in paths]


def build():
    policy = json.loads(POLICY.read_text())
    original = {section: {row["path"]: row["sha256"] for row in policy[section]}
                for section in ("rust_readset", "retained_product_readset")}
    crates, contracts = tree("crates/"), tree("contracts/")
    rust = sorted({path for path in original["rust_readset"] if not path.startswith("crates/")} | set(crates))
    retained = sorted({path for path in original["retained_product_readset"]
                       if not path.startswith(("crates/", "contracts/"))}
                      | set(crates) | set(contracts) | set(ADDED_TOOLS))
    missing = [path for path in rust + retained if not (ROOT / path).is_file()]
    if missing:
        raise ValueError("A retained input no longer exists and needs an explicit review: " + str(sorted(set(missing))))
    current = {"rust_readset": rows(rust), "retained_product_readset": rows(retained)}
    delta = {}
    for section, items in current.items():
        now = {row["path"]: row["sha256"] for row in items}
        before = original[section]
        delta[section] = {"unchanged": sum(now.get(path) == digest for path, digest in before.items()),
                          "changed": sorted(path for path, digest in before.items() if path in now and now[path] != digest),
                          "added": sorted(set(now) - set(before)),
                          "removed": sorted(set(before) - set(now))}
    rust_delta = delta["rust_readset"]
    reusable = not (rust_delta["changed"] or rust_delta["added"] or rust_delta["removed"])
    return {
        "schema_version": 1,
        "kind": "current_product_readset_not_privileged_authority",
        "supersedes": {"policy": "docs/current-source-policy.json",
                       "policy_sections_sha256": {section: sha(canonical(policy[section])) for section in SECTIONS}},
        "change": CHANGE,
        "rust_evidence_reuse": {
            "original_record": "docs/evidence-reuse.json",
            "status": "retained_unchanged_inputs" if reusable else "invalidated_by_product_change",
            "changed_rust_inputs": len(rust_delta["changed"]),
            "added_rust_inputs": len(rust_delta["added"]),
            "removed_rust_inputs": len(rust_delta["removed"]),
            "meaning": "The 48 original Linux Rust results remain a historical record of the selected original "
                       "source. They are not evidence for this source once any Rust input differs. The affected "
                       "checks named by this change are local evidence only: not fleet, package, release, "
                       "private-material or live-service acceptance.",
        },
        "delta": delta,
        **current,
        "protected_path_sets": {"crates/": crates, "contracts/": contracts},
        "semantics": "Equality with this readset shows the checkout is the reviewed product source. It grants no "
                     "privileged operation. A later product change must regenerate this document and re-pin its "
                     "digest in tools/current_source.py.",
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="Fail if the committed readset differs from the checkout")
    args = parser.parse_args()
    document = build()
    text = json.dumps(document, indent=2, sort_keys=True) + "\n"
    if args.check:
        if not READSET.is_file() or READSET.read_text() != text:
            print("current readset is stale", file=sys.stderr)
            return 1
    else:
        READSET.write_text(text)
    print(json.dumps({"readset": str(READSET.relative_to(ROOT)), "sha256": sha(canonical(document)),
                      "rust_evidence_reuse": document["rust_evidence_reuse"]["status"],
                      "rust_inputs": len(document["rust_readset"]),
                      "retained_inputs": len(document["retained_product_readset"])}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
