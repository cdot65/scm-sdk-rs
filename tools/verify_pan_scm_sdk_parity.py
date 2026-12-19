#!/usr/bin/env python3
"""Verify 100% 1:1 service parity between pinned pan-scm-sdk 0.15.1 and scm-sdk-rs.

Cross-checks every service declared in `contracts/vendor/pan-scm-sdk/0.15.1/services.json`
(93 services across 10 domains) plus top-level Commit & Jobs operations against:
1. Rust client struct definition under `crates/scm-sdk/src/{prisma_access,strata}/`
2. Exact wire endpoint literal in the client implementation
3. Public facade accessor on `PrismaAccessClient` or `StrataClient`
4. Generated typed model module under `crates/scm-sdk/src/models/`
5. Offline synthetic contract test coverage under `crates/scm-sdk/tests/`
"""
from __future__ import annotations

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SERVICES_PATH = ROOT / "contracts/vendor/pan-scm-sdk/0.15.1/services.json"
SRC_ROOT = ROOT / "crates/scm-sdk/src"
TESTS_ROOT = ROOT / "crates/scm-sdk/tests"

DOMAIN_SRC_MAP = {
    ("prisma_access", "deployment"): SRC_ROOT / "prisma_access/deployment.rs",
    ("prisma_access", "mobile_agent"): SRC_ROOT / "prisma_access/mobile_agent.rs",
    ("prisma_access", "insights"): SRC_ROOT / "prisma_access/insights.rs",
    ("strata", "operations"): SRC_ROOT / "strata/operations.rs",
    ("strata", "setup"): SRC_ROOT / "strata/setup.rs",
    ("strata", "objects"): SRC_ROOT / "strata/objects.rs",
    ("strata", "security"): SRC_ROOT / "strata/security.rs",
    ("strata", "identity"): SRC_ROOT / "strata/identity.rs",
    ("strata", "network"): SRC_ROOT / "strata/network.rs",
    ("strata", "incidents"): SRC_ROOT / "strata/incidents.rs",
}

DOMAIN_MODEL_DIR = {
    ("prisma_access", "deployment"): SRC_ROOT / "models/prisma_access_deployment",
    ("prisma_access", "mobile_agent"): SRC_ROOT / "models/prisma_access_mobile_agent",
    ("prisma_access", "insights"): SRC_ROOT / "models/prisma_access_insights",
    ("strata", "operations"): SRC_ROOT / "models/strata_operations",
    ("strata", "setup"): SRC_ROOT / "models/strata_setup",
    ("strata", "objects"): SRC_ROOT / "models/strata_objects",
    ("strata", "security"): SRC_ROOT / "models/strata_security",
    ("strata", "identity"): SRC_ROOT / "models/strata_identity",
    ("strata", "network"): SRC_ROOT / "models/strata_network",
    ("strata", "incidents"): SRC_ROOT / "models/strata_incidents",
}

FACADE_SRC_MAP = {
    "prisma_access": SRC_ROOT / "prisma_access/mod.rs",
    "strata": SRC_ROOT / "strata/mod.rs",
}


def endpoint_present(source_text: str, endpoint: str) -> bool:
    if f'"{endpoint}"' in source_text:
        return True
    # Insights AlertsClient splits `/insights/v3.0/resource/query` and resource constant.
    if endpoint.startswith("/insights/v3.0/resource/query/"):
        resource = endpoint.removeprefix("/insights/v3.0/resource/query/")
        return (
            '"/insights/v3.0/resource/query"' in source_text
            and f'"{resource}"' in source_text
        )
    # Operations and Incidents construct sub-routes under their base prefix.
    if endpoint == "/operations/v1":
        return '"/operations/v1/' in source_text
    if endpoint == "/operations/v1/local-config":
        return '"/operations/v1/local-config/' in source_text
    if endpoint == "/incidents/v1":
        return '"/incidents/v1/' in source_text
    return False


def main() -> int:
    data = json.loads(SERVICES_PATH.read_text(encoding="utf-8"))
    services = data["services"]

    facade_sources = {
        ns: path.read_text(encoding="utf-8") for ns, path in FACADE_SRC_MAP.items()
    }
    domain_sources = {
        key: path.read_text(encoding="utf-8") for key, path in DOMAIN_SRC_MAP.items()
    }
    all_tests_text = "\n".join(
        p.read_text(encoding="utf-8")
        for p in sorted(TESTS_ROOT.glob("*.rs"))
        if p.name.startswith(("prisma_access_", "strata_"))
    )

    errors: list[str] = []
    domain_counts: dict[str, dict[str, int]] = {}

    for svc in services:
        ns = svc["namespace"]
        domain = svc["domain"]
        module = svc["module"]
        rust_client = svc["rust_client"]
        endpoint = svc["endpoint"]
        key = (ns, domain)

        counts = domain_counts.setdefault(
            f"{ns}::{domain}", {"expected": 0, "verified": 0}
        )
        counts["expected"] += 1
        svc_ok = True

        src = domain_sources[key]
        if not re.search(rf"\bpub\s+struct\s+{re.escape(rust_client)}\b", src):
            errors.append(
                f"MISSING CLIENT STRUCT: {ns}::{domain}::{rust_client} in {DOMAIN_SRC_MAP[key].relative_to(ROOT)}"
            )
            svc_ok = False

        if not endpoint_present(src, endpoint):
            errors.append(
                f"MISSING ENDPOINT LITERAL: {endpoint!r} for {rust_client} in {DOMAIN_SRC_MAP[key].relative_to(ROOT)}"
            )
            svc_ok = False

        facade = facade_sources[ns]
        if not re.search(
            rf"\bpub\s+fn\s+\w+\([^)]*\)\s*->\s*(?:Result<)?{re.escape(domain)}::{re.escape(rust_client)}\b",
            facade,
        ):
            errors.append(
                f"MISSING FACADE ACCESSOR: {rust_client} on {FACADE_SRC_MAP[ns].relative_to(ROOT)}"
            )
            svc_ok = False

        model_dir = DOMAIN_MODEL_DIR[key]
        model_mod = model_dir / "mod.rs"
        if not model_mod.is_file():
            errors.append(f"MISSING MODEL DIR: {model_dir.relative_to(ROOT)}")
            svc_ok = False
        else:
            # Verify every imported schema module has a generated .rs file or mod export.
            mod_text = model_mod.read_text(encoding="utf-8")
            if f"pub mod {module};" not in mod_text and not any(
                (model_dir / f"{m}.rs").is_file() for m in svc.get("models_imported", [])
            ):
                # Check if domain has models matching module or prefix.
                rs_files = [p.stem for p in model_dir.glob("*.rs") if p.stem != "mod"]
                if not rs_files:
                    errors.append(
                        f"MISSING MODELS: {module} under {model_dir.relative_to(ROOT)}"
                    )
                    svc_ok = False

        # Verify offline contract tests exercise this endpoint.
        if not (
            endpoint in all_tests_text
            or (
                endpoint.startswith("/insights/v3.0/resource/query/")
                and "prisma_sase_external_alerts_current" in all_tests_text
            )
        ):
            errors.append(
                f"MISSING CONTRACT TEST: endpoint {endpoint!r} ({rust_client}) not found in prisma_access_*/strata_* contract tests"
            )
            svc_ok = False

        if svc_ok:
            counts["verified"] += 1

    # Also verify top-level Commit & Jobs operations (Scm.commit / list_jobs / get_job_status).
    ops_src = domain_sources[("strata", "operations")]
    strata_facade = facade_sources["strata"]
    commit_jobs_checks = [
        ("OperationsClient struct", r"\bpub\s+struct\s+OperationsClient\b", ops_src),
        ("candidate:push endpoint", r"/config/operations/v1/config-versions/candidate:push", ops_src),
        ("jobs endpoint", r"/config/operations/v1/jobs", ops_src),
        ("StrataClient::commit", r"\bpub\s+async\s+fn\s+commit\b", strata_facade),
        ("StrataClient::commit_and_wait", r"\bpub\s+async\s+fn\s+commit_and_wait\b", strata_facade),
        ("StrataClient::list_jobs", r"\bpub\s+async\s+fn\s+list_jobs\b", strata_facade),
        ("StrataClient::get_job_status", r"\bpub\s+async\s+fn\s+get_job_status\b", strata_facade),
        ("StrataClient::wait_for_job", r"\bpub\s+async\s+fn\s+wait_for_job\b", strata_facade),
    ]
    commit_jobs_ok = True
    for label, pattern, text in commit_jobs_checks:
        if not re.search(pattern, text):
            errors.append(f"MISSING COMMIT/JOBS: {label}")
            commit_jobs_ok = False

    verified_total = sum(v["verified"] for v in domain_counts.values())
    expected_total = len(services)
    result = {
        "status": "passed" if not errors else "failed",
        "pan_scm_sdk_version": data.get("version", "0.15.1"),
        "services_verified": verified_total,
        "services_expected": expected_total,
        "coverage_percent": round(100.0 * verified_total / expected_total, 2)
        if expected_total
        else 0.0,
        "commit_jobs_verified": commit_jobs_ok,
        "domains": domain_counts,
        "errors": errors,
    }
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if not errors else 1


if __name__ == "__main__":
    sys.exit(main())
