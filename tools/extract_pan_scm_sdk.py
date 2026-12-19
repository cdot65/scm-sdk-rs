#!/usr/bin/env python3
"""Extract pinned pan-scm-sdk 0.15.1 Pydantic v2 schemas, service registry, and pan.dev drift report.

Usage (requires pydantic and pyyaml, e.g. via `uv run --with pydantic --with pyyaml`):
    python3 tools/extract_pan_scm_sdk.py --wheel /path/to/pan_scm_sdk-0.15.1-py3-none-any.whl

Outputs (deterministic canonical JSON):
    contracts/licenses/pan-scm-sdk-0.15.1.LICENSE
    contracts/vendor/pan-scm-sdk/0.15.1/manifest.json
    contracts/vendor/pan-scm-sdk/0.15.1/services.json
    contracts/vendor/pan-scm-sdk/0.15.1/drift.json
    contracts/vendor/pan-scm-sdk/0.15.1/schemas/<domain>.json
"""
import argparse
import ast
import enum
import hashlib
import importlib
import inspect
import json
import pathlib
import re
import sys
import tempfile
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
PAN_SCM_VERSION = "0.15.1"
EXPECTED_WHEEL = "pan_scm_sdk-0.15.1-py3-none-any.whl"
EXPECTED_WHEEL_SHA256 = "2a1809b064c30c68cf9287e3dbd4f45e394b79442aba3bf10ecaf4b222f56678"
PAN_DEV_PIN = "fdd6556"
PAN_DEV_DIR = ROOT / "contracts/vendor/pan-dev" / PAN_DEV_PIN
OUT_DIR = ROOT / "contracts/vendor/pan-scm-sdk" / PAN_SCM_VERSION
LICENSE_OUT = ROOT / "contracts/licenses/pan-scm-sdk-0.15.1.LICENSE"

DOMAIN_MAP = {
    "deployment": ("prisma_access", "config/deployment", "models/deployment"),
    "mobile_agent": ("prisma_access", "config/mobile_agent", "models/mobile_agent"),
    "insights": ("prisma_access", "insights", "models/insights"),
    "operations": ("strata", "operations", "models/operations"),
    "setup": ("strata", "config/setup", "models/setup"),
    "objects": ("strata", "config/objects", "models/objects"),
    "security": ("strata", "config/security", "models/security"),
    "identity": ("strata", "config/identity", "models/identity"),
    "network": ("strata", "config/network", "models/network"),
    "incidents": ("strata", "incidents", "models/incidents"),
}

# Explicit base URL / header annotations matching pan-scm-sdk 0.15.1 runtime behavior.
DEFAULT_STRATA_HOST = "https://api.strata.paloaltonetworks.com"
DEFAULT_SASE_HOST = "https://api.sase.paloaltonetworks.com"
DEFAULT_INSIGHTS_BASE = "https://api.strata.paloaltonetworks.com/insights/v3.0"


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def write_json(path: pathlib.Path, value: object) -> str:
    path.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps(value, indent=2, sort_keys=True) + "\n"
    raw = text.encode("utf-8")
    path.write_bytes(raw)
    return sha256_bytes(raw)


def to_rust_client_name(py_class: str) -> str:
    """Convert a pan-scm-sdk service class name into idiomatic Rust *Client name."""
    special = {
        "BGPRouting": "BgpRoutingClient",
        "DNSSecurityProfile": "DnsSecurityProfileClient",
        "HIPObject": "HipObjectClient",
        "HIPProfile": "HipProfileClient",
        "HTTPServerProfile": "HttpServerProfileClient",
        "IKECryptoProfile": "IkeCryptoProfileClient",
        "IKEGateway": "IkeGatewayClient",
        "IPsecCryptoProfile": "IpsecCryptoProfileClient",
        "IPsecTunnel": "IpsecTunnelClient",
        "URLAccessProfile": "UrlAccessProfileClient",
        "URLCategories": "UrlCategoriesClient",
        "ServiceConnection": "ServiceConnectionsClient",
    }
    if py_class in special:
        return special[py_class]
    return py_class if py_class.endswith("Client") else f"{py_class}Client"


def parse_service_file(path: pathlib.Path, domain: str, namespace: str) -> list[dict]:
    src = path.read_text(encoding="utf-8")
    tree = ast.parse(src)
    records = []
    for node in tree.body:
        if not isinstance(node, ast.ClassDef):
            continue
        endpoint = None
        methods = {}
        for item in node.body:
            if isinstance(item, ast.Assign):
                for target in item.targets:
                    if isinstance(target, ast.Name) and target.id in ("ENDPOINT", "BASE_ENDPOINT"):
                        try:
                            endpoint = ast.literal_eval(item.value)
                        except ValueError:
                            endpoint = ast.unparse(item.value)
            elif isinstance(item, ast.FunctionDef) and not item.name.startswith("_"):
                if item.name == "max_limit":
                    continue
                args = [a.arg for a in item.args.args if a.arg != "self"]
                kwonly = [a.arg for a in item.args.kwonlyargs]
                methods[item.name] = args + kwonly

        containers = []
        for container in ("folder", "snippet", "device"):
            if container in methods.get("list", []) or container in methods.get("fetch", []):
                containers.append(container)

        # Detect imported model names from scm.models.*
        models_used = []
        for stmt in tree.body:
            if isinstance(stmt, ast.ImportFrom) and stmt.module and stmt.module.startswith("scm.models"):
                for alias in stmt.names:
                    models_used.append({"module": stmt.module, "name": alias.name})

        # Host & custom headers
        base_url = DEFAULT_STRATA_HOST
        headers = []
        if "api.sase.paloaltonetworks.com" in src:
            base_url = DEFAULT_SASE_HOST
        if domain == "insights":
            base_url = DEFAULT_INSIGHTS_BASE
            endpoint = "/insights/v3.0/resource/query/prisma_sase_external_alerts_current"
            headers = ["X-PANW-Region", "prisma-tenant"]
        elif domain == "incidents":
            headers = ["X-PANW-Region", "prisma-tenant"]

        # Detect fixed folder scoping (e.g. ServiceConnection -> "Service Connections")
        fixed_folder = None
        m_folder = re.search(r'base_params\["folder"\]\s*=\s*"([^"]+)"', src)
        if m_folder:
            fixed_folder = m_folder.group(1)

        # Detect special route suffixes
        move_route = None
        if "move" in methods:
            if "{move_model.name}:move" in src:
                move_route = "by_name"
            else:
                move_route = "by_id"

        singleton = domain in ("deployment", "mobile_agent") and path.stem in ("bgp_routing", "global_settings")
        delete_by_query = path.stem in ("bandwidth_allocations", "quarantined_devices")
        position_rulebase = 'params["position"]' in src or "rulebase" in methods.get("list", [])

        records.append({
            "domain": domain,
            "namespace": namespace,
            "module": path.stem,
            "python_class": node.name,
            "rust_client": to_rust_client_name(node.name),
            "endpoint": endpoint,
            "base_url": base_url,
            "headers": headers,
            "containers": containers,
            "fixed_folder": fixed_folder,
            "methods": sorted(methods.keys()),
            "singleton": singleton,
            "move_route": move_route,
            "delete_by_query": delete_by_query,
            "position_rulebase": position_rulebase,
            "models_imported": sorted(models_used, key=lambda x: (x["module"], x["name"])),
        })
    return records


def extract_domain_schemas(scm_root: pathlib.Path, domain: str, namespace: str, models_rel: str) -> dict:
    from pydantic import BaseModel

    models_dir = scm_root / models_rel
    modules_out = {}
    total_models = 0
    total_enums = 0

    for py_file in sorted(models_dir.glob("*.py")):
        if py_file.name == "__init__.py":
            continue
        mod_stem = py_file.stem
        mod_name = f"scm.models.{domain}.{mod_stem}"
        mod = importlib.import_module(mod_name)

        # Preserve definition order from AST while verifying classes belong to this module.
        tree = ast.parse(py_file.read_text(encoding="utf-8"))
        defined_names = [n.name for n in tree.body if isinstance(n, ast.ClassDef)]

        mod_models = {}
        mod_enums = {}
        for cls_name in defined_names:
            obj = getattr(mod, cls_name, None)
            if obj is None or not inspect.isclass(obj):
                continue
            if getattr(obj, "__module__", None) != mod_name:
                continue
            if issubclass(obj, enum.Enum):
                mod_enums[cls_name] = {
                    "doc": (inspect.getdoc(obj) or "").strip(),
                    "is_str": issubclass(obj, str),
                    "is_int": issubclass(obj, int),
                    "values": [member.value for member in obj],
                    "names": [member.name for member in obj],
                }
                total_enums += 1
            elif issubclass(obj, BaseModel):
                schema = obj.model_json_schema(by_alias=True)
                # Record base classes for reference/documentation
                bases = [
                    b.__name__
                    for b in obj.__bases__
                    if b is not BaseModel and issubclass(b, BaseModel)
                ]
                mod_models[cls_name] = {
                    "bases": bases,
                    "doc": (inspect.getdoc(obj) or "").strip(),
                    "schema": schema,
                }
                total_models += 1

        modules_out[mod_stem] = {
            "python_module": mod_name,
            "enums": mod_enums,
            "models": mod_models,
        }

    return {
        "schema_version": 1,
        "source": "pan-scm-sdk",
        "source_version": PAN_SCM_VERSION,
        "domain": domain,
        "namespace": namespace,
        "module_count": len(modules_out),
        "model_count": total_models,
        "enum_count": total_enums,
        "modules": modules_out,
    }


def load_pandev_paths() -> dict:
    from urllib.parse import urlparse
    import yaml

    source_json = json.loads((PAN_DEV_DIR / "source.json").read_text(encoding="utf-8"))
    by_spec = {}
    all_full_paths = {}  # full_path (server_path + rel_path) -> list of {spec, host, server, rel_path, methods}
    for rel, meta in sorted(source_json["files"].items()):
        spec_path = ROOT / meta["path"]
        doc = yaml.safe_load(spec_path.read_text(encoding="utf-8"))
        servers = [s.get("url", "").rstrip("/") for s in doc.get("servers", []) if isinstance(s, dict) and s.get("url")]
        if not servers:
            servers = [""]
        paths = {}
        for p, ops in sorted((doc.get("paths") or {}).items()):
            if not isinstance(ops, dict):
                continue
            http_methods = sorted(
                k.upper() for k in ops.keys()
                if k.lower() in ("get", "post", "put", "patch", "delete", "head", "options")
            )
            paths[p] = http_methods
            for srv in servers:
                parsed = urlparse(srv)
                host = f"{parsed.scheme}://{parsed.netloc}" if parsed.scheme else ""
                prefix = parsed.path.rstrip("/")
                full_path = f"{prefix}{p}" if p.startswith("/") else f"{prefix}/{p}"
                all_full_paths.setdefault(full_path, []).append({
                    "spec": rel,
                    "host": host,
                    "server": srv,
                    "rel_path": p,
                    "methods": http_methods,
                })
        by_spec[rel] = {
            "title": (doc.get("info") or {}).get("title", ""),
            "version": str((doc.get("info") or {}).get("version", "")),
            "servers": servers,
            "path_count": len(paths),
        }
    return {"specs": by_spec, "paths": all_full_paths}


def build_drift_report(services: list[dict], pandev: dict) -> dict:
    """Cross-check every pan-scm-sdk 0.15.1 service endpoint against pan.dev @ fdd6556."""
    pandev_paths = pandev["paths"]
    matched = []
    host_diffs = []
    path_diffs = []
    unmatched = []

    for svc in services:
        ep = svc["endpoint"]
        if not ep:
            unmatched.append({"service": svc["rust_client"], "domain": svc["domain"], "endpoint": ep, "reason": "no_static_endpoint"})
            continue

        prefix_matches = sorted(
            p for p in pandev_paths
            if p == ep or p.startswith(ep + "/") or p.startswith(ep + ":")
        )
        tail = ep.rsplit("/", 1)[-1]
        tail_matches = sorted(
            p for p in pandev_paths
            if p.endswith("/" + tail) and p not in prefix_matches
        )

        if prefix_matches:
            specs = sorted({entry["spec"] for p in prefix_matches for entry in pandev_paths[p]})
            hosts = sorted({entry["host"] for p in prefix_matches for entry in pandev_paths[p] if entry["host"]})
            sdk_host = svc["base_url"]
            # Normalize insights base URL to host only for host comparison
            from urllib.parse import urlparse
            parsed_sdk = urlparse(sdk_host)
            sdk_origin = f"{parsed_sdk.scheme}://{parsed_sdk.netloc}" if parsed_sdk.scheme else sdk_host
            record = {
                "service": svc["rust_client"],
                "domain": svc["domain"],
                "namespace": svc["namespace"],
                "pan_scm_sdk_endpoint": ep,
                "pan_scm_sdk_origin": sdk_origin,
                "pan_dev_paths": prefix_matches,
                "pan_dev_specs": specs,
                "pan_dev_origins": hosts,
            }
            if hosts and sdk_origin not in hosts:
                record["note"] = "Endpoint path matches pan.dev fdd6556, but pan-scm-sdk origin differs from pan.dev server origin."
                host_diffs.append(record)
            else:
                matched.append(record)
        elif tail_matches:
            specs = sorted({entry["spec"] for p in tail_matches for entry in pandev_paths[p]})
            hosts = sorted({entry["host"] for p in tail_matches for entry in pandev_paths[p] if entry["host"]})
            path_diffs.append({
                "service": svc["rust_client"],
                "domain": svc["domain"],
                "namespace": svc["namespace"],
                "pan_scm_sdk_endpoint": ep,
                "pan_scm_sdk_base_url": svc["base_url"],
                "pan_dev_candidate_paths": tail_matches,
                "pan_dev_specs": specs,
                "pan_dev_origins": hosts,
                "note": "Endpoint path differs between pan-scm-sdk 0.15.1 and pan.dev fdd6556.",
            })
        else:
            unmatched.append({
                "service": svc["rust_client"],
                "domain": svc["domain"],
                "namespace": svc["namespace"],
                "pan_scm_sdk_endpoint": ep,
                "pan_scm_sdk_base_url": svc["base_url"],
                "reason": "not_in_pinned_pan_dev_subset",
            })

    return {
        "schema_version": 1,
        "pan_scm_sdk_version": PAN_SCM_VERSION,
        "pan_dev_commit": PAN_DEV_PIN,
        "summary": {
            "total_services": len(services),
            "exact_origin_and_path_matched": len(matched),
            "path_matched_origin_drift": len(host_diffs),
            "path_drift": len(path_diffs),
            "not_in_pan_dev_subset": len(unmatched),
            "pan_dev_specs_audited": len(pandev["specs"]),
            "pan_dev_total_full_paths": len(pandev_paths),
        },
        "pan_dev_specs": pandev["specs"],
        "path_matched_origin_drift": host_diffs,
        "path_drift": path_diffs,
        "not_in_pan_dev_subset": unmatched,
        "matched": matched,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wheel", type=pathlib.Path, required=True, help="Path to pan_scm_sdk-0.15.1-py3-none-any.whl")
    args = parser.parse_args()

    wheel_bytes = args.wheel.read_bytes()
    wheel_sha = sha256_bytes(wheel_bytes)
    if args.wheel.name != EXPECTED_WHEEL or wheel_sha != EXPECTED_WHEEL_SHA256:
        raise SystemExit(
            f"Wheel identity mismatch: expected {EXPECTED_WHEEL} ({EXPECTED_WHEEL_SHA256}), "
            f"got {args.wheel.name} ({wheel_sha})"
        )

    with tempfile.TemporaryDirectory(prefix="pan-scm-sdk-extract-") as tmp:
        tmp_path = pathlib.Path(tmp)
        with zipfile.ZipFile(args.wheel) as zf:
            zf.extractall(tmp_path)

        # Pin Apache-2.0 LICENSE file
        lic_candidates = list(tmp_path.glob("*.dist-info/licenses/LICENSE*")) + list(tmp_path.glob("*.dist-info/LICENSE*"))
        if not lic_candidates:
            raise SystemExit("LICENSE file missing from wheel")
        lic_bytes = lic_candidates[0].read_bytes()
        LICENSE_OUT.parent.mkdir(parents=True, exist_ok=True)
        LICENSE_OUT.write_bytes(lic_bytes)
        lic_sha = sha256_bytes(lic_bytes)

        sys.path.insert(0, str(tmp_path))
        scm_root = tmp_path / "scm"

        services = []
        schema_digests = {}
        domain_counts = {}

        for domain, (namespace, svc_rel, models_rel) in sorted(DOMAIN_MAP.items()):
            svc_dir = scm_root / svc_rel
            domain_services = []
            for py_file in sorted(svc_dir.glob("*.py")):
                if py_file.name == "__init__.py":
                    continue
                domain_services.extend(parse_service_file(py_file, domain, namespace))
            services.extend(domain_services)

            schema_doc = extract_domain_schemas(scm_root, domain, namespace, models_rel)
            schema_path = OUT_DIR / "schemas" / f"{domain}.json"
            schema_sha = write_json(schema_path, schema_doc)
            schema_digests[domain] = {
                "path": schema_path.relative_to(ROOT).as_posix(),
                "sha256": schema_sha,
                "namespace": namespace,
                "modules": schema_doc["module_count"],
                "models": schema_doc["model_count"],
                "enums": schema_doc["enum_count"],
                "services": len(domain_services),
            }
            domain_counts[domain] = {
                "namespace": namespace,
                "services": len(domain_services),
                "models": schema_doc["model_count"],
                "enums": schema_doc["enum_count"],
            }
            print(
                f"Extracted {domain:13s} ({namespace:13s}): "
                f"{len(domain_services):2d} services, {schema_doc['model_count']:3d} models, {schema_doc['enum_count']:3d} enums"
            )

        services_doc = {
            "schema_version": 1,
            "source": "pan-scm-sdk",
            "source_version": PAN_SCM_VERSION,
            "total_services": len(services),
            "core_client_operations": [
                {
                    "namespace": "strata",
                    "domain": "operations",
                    "operation": "commit",
                    "method": "POST",
                    "endpoint": "/config/operations/v1/config-versions/candidate:push",
                },
                {
                    "namespace": "strata",
                    "domain": "operations",
                    "operation": "list_jobs",
                    "method": "GET",
                    "endpoint": "/config/operations/v1/jobs",
                },
                {
                    "namespace": "strata",
                    "domain": "operations",
                    "operation": "get_job_status",
                    "method": "GET",
                    "endpoint": "/config/operations/v1/jobs/{job_id}",
                },
            ],
            "services": sorted(services, key=lambda s: (s["namespace"], s["domain"], s["module"])),
        }
        services_path = OUT_DIR / "services.json"
        services_sha = write_json(services_path, services_doc)

        pandev = load_pandev_paths()
        drift_doc = build_drift_report(services, pandev)
        drift_path = OUT_DIR / "drift.json"
        drift_sha = write_json(drift_path, drift_doc)

        manifest = {
            "schema_version": 1,
            "package": "pan-scm-sdk",
            "version": PAN_SCM_VERSION,
            "wheel": EXPECTED_WHEEL,
            "wheel_sha256": wheel_sha,
            "wheel_bytes": len(wheel_bytes),
            "pypi_url": f"https://pypi.org/project/pan-scm-sdk/{PAN_SCM_VERSION}/",
            "repository": "https://github.com/cdot65/pan-scm-sdk",
            "license": "Apache-2.0",
            "license_path": LICENSE_OUT.relative_to(ROOT).as_posix(),
            "license_sha256": lic_sha,
            "pan_dev_cross_check_pin": PAN_DEV_PIN,
            "totals": {
                "domains": len(DOMAIN_MAP),
                "services": len(services),
                "models": sum(d["models"] for d in domain_counts.values()),
                "enums": sum(d["enums"] for d in domain_counts.values()),
            },
            "artifacts": {
                "services": {"path": services_path.relative_to(ROOT).as_posix(), "sha256": services_sha},
                "drift": {"path": drift_path.relative_to(ROOT).as_posix(), "sha256": drift_sha},
                "schemas": schema_digests,
            },
        }
        manifest_path = OUT_DIR / "manifest.json"
        write_json(manifest_path, manifest)

        print(f"\nTotals: {manifest['totals']}")
        print(f"Drift summary: {json.dumps(drift_doc['summary'])}")
        if drift_doc["path_matched_origin_drift"]:
            print("Origin drift detected (path matches):")
            for item in drift_doc["path_matched_origin_drift"]:
                print(" ", item["service"], item["pan_scm_sdk_origin"], "vs", item["pan_dev_origins"])
        if drift_doc["path_drift"]:
            print("Path drift detected:")
            for item in drift_doc["path_drift"]:
                print(" ", item["service"], item["pan_scm_sdk_endpoint"], "->", item["pan_dev_candidate_paths"])
        if drift_doc["not_in_pan_dev_subset"]:
            print("Not in pinned pan.dev subset:")
            for item in drift_doc["not_in_pan_dev_subset"]:
                print(" ", item["service"], item["pan_scm_sdk_endpoint"])


if __name__ == "__main__":
    main()
