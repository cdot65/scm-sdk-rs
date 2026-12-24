#!/usr/bin/env python3
"""Adopt the reviewed December 2026 upstream specifications.

Sources are the pinned pan.dev snapshot 5c22b41 (Model Security data and
management planes, Red Team workspace scope, DLP) and the official AI Gateway
specification 22c32c3. Frozen TypeScript 0.34.0 roots, their fixtures and their
identities are never modified:

- new operations validate against namespaced `vendor:<source>:<pin>:` roots
  compiled by tools/vendor_openapi.py and return generated vendor models;
- existing models gain optional typed views of fields that were previously
  preserved only as unknown JSON;
- the few frozen contracts that must change are cloned under `adopted:<pin>:`
  roots, exactly as the Portkey MCP tags overlay does.

`--check` verifies the pins, the generated ledgers and the runtime graph.
"""
import argparse
import collections
import copy
import json
import re
from pathlib import Path

import vendor_openapi as vo

ROOT = Path(__file__).resolve().parents[1]
TYPESCRIPT = ROOT / "contracts/typescript.json"
MODELS = ROOT / "crates/scm-sdk/src/models"
PAN = "contracts/vendor/pan-dev/5c22b41"
PAN_COMMIT = "5c22b415694b1375880dff5d25b33be15ace5265"
CLONE_PREFIX = "adopted:2026-12:"
CLONE_ID = "s_adopt2612_"
ADOPTION = "contracts/spec-adoption/2026-12"
LEDGER = ROOT / ADOPTION / "adoption.json"

MS_DATA = "airs/model_security"
SOURCES = {
    "model-security-dp": {
        "pin": PAN, "file": "openapi-specs/prisma-airs-model-security/dataplane/data-plane.yml",
        "prefix": "vendor:model-security-dp:5c22b41:", "ident": "s_pan5c22_msd_",
        "module": "model_security_data_plane", "family": "model_security", "namespace": "airs::model_security",
        "title": "Model Security data plane", "openapi": "3.1.0", "version": "0.1.0", "operations": 27,
        "components": "all", "contract": "crates/scm-sdk/src/airs/model_security/data_contract.json",
        "client": "crates/scm-sdk/src/airs/model_security",
        "new": {
            "GET /v1/artifact-scans": ("artifact_scans", "ModelSecurityArtifactScansClient", "list"),
            "POST /v1/artifact-scans": ("artifact_scans", "ModelSecurityArtifactScansClient", "create"),
            "POST /v1/artifact-scans/lookup": ("artifact_scans", "ModelSecurityArtifactScansClient", "lookup"),
            "POST /v1/artifact-scans/upload-url": ("artifact_scans", "ModelSecurityArtifactScansClient", "create_upload_url"),
            "GET /v1/artifact-scans/{scan_uuid}": ("artifact_scans", "ModelSecurityArtifactScansClient", "get"),
            "GET /v1/artifact-scans/{scan_uuid}/evaluations": ("artifact_scans", "ModelSecurityArtifactScansClient", "list_evaluations"),
            "GET /v1/artifact-scans/{scan_uuid}/rule-violations": ("artifact_scans", "ModelSecurityArtifactScansClient", "list_violations"),
            "GET /v1/artifacts": ("artifacts", "ModelSecurityArtifactsClient", "list"),
            "GET /v1/artifacts/{uuid}": ("artifacts", "ModelSecurityArtifactsClient", "get"),
        },
    },
    "model-security-mgmt": {
        "pin": PAN, "file": "openapi-specs/prisma-airs-model-security/management/mgmt-plane.yml",
        "prefix": "vendor:model-security-mgmt:5c22b41:", "ident": "s_pan5c22_msm_",
        "module": "model_security_management", "family": "model_security", "namespace": "airs::model_security",
        "title": "Model Security management plane", "openapi": "3.1.0", "version": "0.1.0", "operations": 35,
        "components": "all", "contract": "crates/scm-sdk/src/airs/model_security/management_contract.json",
        "client": "crates/scm-sdk/src/airs/model_security",
        # Each branch is a closed object with a distinct required member, so the
        # first match is the only match; the recursive group stays last.
        "ordered_one_of": [
            "#/components/schemas/ConditionGroup-Input/properties/conditions/items",
            "#/components/schemas/ConditionGroup-Output/properties/conditions/items",
            "#/components/schemas/CustomRuleCreateRequestSchema/properties/condition",
            "#/components/schemas/CustomRuleListItemSchema/properties/condition/anyOf/0",
            "#/components/schemas/CustomRuleResponseSchema/properties/condition/anyOf/0",
            "#/components/schemas/CustomRuleUpdateRequestSchema/properties/condition/anyOf/0",
        ],
        "new": {
            "GET /v1/supply-chain-security-groups": ("supply_chain_groups", "ModelSecuritySupplyChainGroupsClient", "list"),
            "POST /v1/supply-chain-security-groups": ("supply_chain_groups", "ModelSecuritySupplyChainGroupsClient", "create"),
            "GET /v1/supply-chain-security-groups/{scsg_uuid}": ("supply_chain_groups", "ModelSecuritySupplyChainGroupsClient", "get"),
            "PATCH /v1/supply-chain-security-groups/{scsg_uuid}": ("supply_chain_groups", "ModelSecuritySupplyChainGroupsClient", "update"),
            "DELETE /v1/supply-chain-security-groups/{scsg_uuid}": ("supply_chain_groups", "ModelSecuritySupplyChainGroupsClient", "delete"),
            "GET /v1/supply-chain-security-groups/{scsg_uuid}/rule-instances": ("supply_chain_groups", "ModelSecuritySupplyChainGroupsClient", "list_rule_instances"),
            "PATCH /v1/supply-chain-security-groups/{scsg_uuid}/rule-instances": ("supply_chain_groups", "ModelSecuritySupplyChainGroupsClient", "update_rule_instances"),
            "GET /v1/supply-chain-security-groups/{scsg_uuid}/rule-instances/{rule_instance_uuid}": ("supply_chain_groups", "ModelSecuritySupplyChainGroupsClient", "get_rule_instance"),
            "GET /v1/artifact-overrides": ("artifact_overrides", "ModelSecurityArtifactOverridesClient", "list"),
            "POST /v1/artifact-overrides": ("artifact_overrides", "ModelSecurityArtifactOverridesClient", "create"),
            "GET /v1/artifact-overrides/{override_uuid}": ("artifact_overrides", "ModelSecurityArtifactOverridesClient", "get"),
            "DELETE /v1/artifact-overrides/{override_uuid}": ("artifact_overrides", "ModelSecurityArtifactOverridesClient", "delete"),
        },
    },
}

DLP = "crates/scm-sdk/src/dlp"


def _dlp(module, cls, *members):
    return [{"class": cls, "method": member, "source": f"{DLP}/{module}.rs"} for member in members]


def _family(path, module, cls, members):
    """Existing Spring resource family: collection and item routes to native methods."""
    table = {"list": ("GET", path), "create": ("POST", path), "get": ("GET", path + "/{resourceId}"),
             "replace": ("PUT", path + "/{resourceId}"), "patch": ("PATCH", path + "/{resourceId}"),
             "delete": ("DELETE", path + "/{resourceId}")}
    return {" ".join(table[member]): _dlp(module, cls, member) for member in members}


# The peripheral request union inherits from itself upstream (each branch is
# `allOf: [PeripheralRequest, ...]`). The reviewed replacements flatten every
# branch and tag it with the literal its description documents.
def _peripheral(tag, required, properties):
    text = {"type": "string"}
    return {"type": "object", "required": ["type", "name", *required],
            "properties": {"type": {"const": tag},
                           "name": {"type": "string", "minLength": 1, "maxLength": 128},
                           "description": text, **{name: text for name in properties}}}


DLP_REPLACEMENTS = {
    "#/components/schemas/UsbPeripheralRequest": (
        "084f871667b7d1eca75cb0358b9d398e956aeba78fd925b9f6e53262139fc990",
        _peripheral("usb", [], ["vendor_id", "product_id", "serial_number", "model_name", "manufacturer_name"])),
    "#/components/schemas/PrinterPeripheralRequest": (
        "6f9c5a2b55583ded36636b6dd0e63c0f2e3499765064e575aca9d07921c50ff2",
        _peripheral("printer", ["printer_type"], ["printer_type", "printer_name", "ip_address", "vendor_id", "product_id",
                                                  "serial_number", "model_name", "manufacturer_name"])),
    "#/components/schemas/NetworkSharePeripheralRequest": (
        "5d3c620032027027384ad4e2c4003415af2fc0fceb10fb45f93ffab0b0c73aad",
        _peripheral("network_share", ["server_address"], ["server_address", "directory_path"])),
    "#/components/schemas/PeripheralRequest": (
        "c7e1e208eff44dccdd47f6f5ad6dc33ea8bb7d645d9dbbf09148c68bc6ac534b",
        {"oneOf": [{"$ref": "#/components/schemas/UsbPeripheralRequest"},
                   {"$ref": "#/components/schemas/PrinterPeripheralRequest"},
                   {"$ref": "#/components/schemas/NetworkSharePeripheralRequest"}],
         "discriminator": {"propertyName": "type", "mapping": {
             "usb": "#/components/schemas/UsbPeripheralRequest",
             "printer": "#/components/schemas/PrinterPeripheralRequest",
             "network_share": "#/components/schemas/NetworkSharePeripheralRequest"}}}),
}
# springdoc renders `JsonNullable<T>` members as `{present, undefined}` objects.
# On the wire each member is the value of the matching full request member.
DLP_PATCH_REQUESTS = {
    "EndpointPolicyPatchRequest": ("EndpointPolicyRequest", None),
    "DocumentTypePatchRequest": ("DocumentTypeRequest", None),
}

# Red Team keeps its 0.93.0 / 0.86.0 / 1.0.0 generation pins. The 5c22b41
# documents differ from them only by the workspace scope reviewed here.
WORKSPACE_HEADER = "x-workspace-id"
RED_TEAM_SCOPE = ROOT / "contracts/spec-adoption/2026-12/red-team-workspace-scope.json"
RED_TEAM = {
    "data": ("openapi-specs/prisma-airs-redteam/data-plane/dp-openapi.yaml",
             "openapi-specs/prisma-airs-redteam/data-plane/dp-openapi.yaml", 47),
    "management": ("openapi-specs/prisma-airs-redteam/management/mp-openapi.yaml",
                   "openapi-specs/prisma-airs-redteam/management/mp-openapi.yaml", 42),
    "broker": ("openapi-specs/prisma-airs-redteam/network-broker/nb-openapi.yaml",
               "openapi-specs/prisma-airs-redteam/network-broker/AIRS-Red-Teaming-Network-Broker.yaml", 5),
}
# Reviewed differences other than the workspace scope itself.
RED_TEAM_RESIDUAL = {
    "broker": [
        {"pointer": "/paths/~1v1~1channels~1{channelId}/get/responses/404",
         "disposition": "Added error response; the shared error boundary already reports HTTP 404."},
        {"pointer": "/info/license", "disposition": "MIT license declaration added upstream."},
    ],
}
SOURCES.update({
    "dlp-v2": {
        "pin": PAN, "file": "openapi-specs/dlp/dlp-api-spec-v2.yaml",
        "prefix": "vendor:dlp-v2:5c22b41:", "ident": "s_pan5c22_dl2_",
        "module": "dlp_api_v2", "family": "dlp", "namespace": "dlp",
        "title": "Enterprise DLP API v2", "openapi": "3.0.2", "version": "2.0.0", "operations": 52,
        "components": "reachable", "nullish": True, "contract": DLP + "/v2_contract.json", "client": DLP,
        "replacements": DLP_REPLACEMENTS, "patch_requests": DLP_PATCH_REQUESTS,
        "existing": {
            **_family("/v2/api/data-patterns", "data_patterns", "DataPatternsClient",
                      ["list", "create", "get", "replace", "patch", "delete"]),
            **_family("/v2/api/dictionaries", "dictionaries", "DictionariesClient",
                      ["list", "create", "get", "replace", "patch", "delete"]),
            **_family("/v2/api/data-profiles", "data_profiles", "DataProfilesClient",
                      ["list", "create", "get", "replace", "patch"]),
            **_family("/v2/api/data-filtering-profiles", "filtering_profiles", "DataFilteringProfilesClient",
                      ["list", "get", "replace"]),
        },
        "new": {
            "GET /v2/api/peripherals": ("peripherals", "PeripheralsClient", "list"),
            "POST /v2/api/peripherals": ("peripherals", "PeripheralsClient", "create"),
            "GET /v2/api/peripherals/{resourceId}": ("peripherals", "PeripheralsClient", "get"),
            "PUT /v2/api/peripherals/{resourceId}": ("peripherals", "PeripheralsClient", "replace"),
            "DELETE /v2/api/peripherals/{resourceId}": ("peripherals", "PeripheralsClient", "delete"),
            "GET /v2/api/ocr": ("ocr", "OcrEnablementClient", "get"),
            "PUT /v2/api/ocr": ("ocr", "OcrEnablementClient", "update"),
            "GET /v2/api/endpoint-policies": ("endpoint_policies", "EndpointPoliciesClient", "list"),
            "POST /v2/api/endpoint-policies": ("endpoint_policies", "EndpointPoliciesClient", "create"),
            "GET /v2/api/endpoint-policies/{resourceId}": ("endpoint_policies", "EndpointPoliciesClient", "get"),
            "PUT /v2/api/endpoint-policies/{resourceId}": ("endpoint_policies", "EndpointPoliciesClient", "replace"),
            "PATCH /v2/api/endpoint-policies/{resourceId}": ("endpoint_policies", "EndpointPoliciesClient", "patch"),
            "DELETE /v2/api/endpoint-policies/{resourceId}": ("endpoint_policies", "EndpointPoliciesClient", "delete"),
            "GET /v2/api/document-types": ("document_types", "DocumentTypesClient", "list"),
            "POST /v2/api/document-types": ("document_types", "DocumentTypesClient", "create"),
            "GET /v2/api/document-types/{resourceId}": ("document_types", "DocumentTypesClient", "get"),
            "PUT /v2/api/document-types/{resourceId}": ("document_types", "DocumentTypesClient", "replace"),
            "PATCH /v2/api/document-types/{resourceId}": ("document_types", "DocumentTypesClient", "patch"),
            "DELETE /v2/api/document-types/{resourceId}": ("document_types", "DocumentTypesClient", "delete"),
            "GET /v2/api/edm-datasets": ("edm_datasets", "EdmDatasetsClient", "list"),
            "GET /v2/api/edm-datasets/{resourceId}": ("edm_datasets", "EdmDatasetsClient", "get"),
            "DELETE /v2/api/edm-datasets/{resourceId}": ("edm_datasets", "EdmDatasetsClient", "delete"),
            "GET /v1/public/report/{reportId}": ("reports", "ReportsClient", "get"),
            # Upstream tags these nine as "Incidents API (Deprecated)".
            "GET /v2/api/incidents": ("legacy_incidents", "LegacyIncidentsClient", "list"),
            "GET /v2/api/incidents/{incidentID}": ("legacy_incidents", "LegacyIncidentsClient", "get"),
            "PUT /v1/api/incidents/{incidentID}/assignee": ("legacy_incidents", "LegacyIncidentsClient", "set_assignee"),
            "PUT /v1/api/incidents/{incidentID}/notes": ("legacy_incidents", "LegacyIncidentsClient", "set_notes"),
            "DELETE /v1/api/incidents/{incidentID}/notes": ("legacy_incidents", "LegacyIncidentsClient", "delete_notes"),
            "PUT /v1/api/incidents/{incidentID}/resolution-status": ("legacy_incidents", "LegacyIncidentsClient", "set_resolution_status"),
            "GET /v1/api/incidents/assignee": ("legacy_incidents", "LegacyIncidentsClient", "list_assignees"),
            "PUT /v1/api/incidents/assignee": ("legacy_incidents", "LegacyIncidentsClient", "save_assignee"),
            "GET /v1/api/incidents/assignee/{assigneeId}": ("legacy_incidents", "LegacyIncidentsClient", "get_assignee"),
        },
    },
    "dlp-v1": {
        "pin": PAN, "file": "openapi-specs/dlp/dlp-api-spec.yaml",
        "prefix": "vendor:dlp-v1:5c22b41:", "ident": "s_pan5c22_dl1_",
        "module": "dlp_api_v1", "family": "dlp", "namespace": "dlp",
        "title": "Enterprise DLP API v1 (incidents)", "openapi": "3.0.2", "version": "1.0.0", "operations": 5,
        "components": "reachable", "nullish": True, "contract": DLP + "/v1_contract.json", "client": DLP,
        "new": {
            "POST /v4/api/incidents": ("incidents", "IncidentsClient", "query"),
            "GET /v4/api/incidents": ("incidents", "IncidentsClient", "results"),
            "POST /v4/api/incidents/download": ("incidents", "IncidentsClient", "export"),
            "POST /v4/api/incidents/management": ("incidents", "IncidentsClient", "update"),
            "GET /v4/api/incidents/{id}": ("incidents", "IncidentsClient", "get"),
        },
    },
})

GW = "contracts/vendor/panw-ai-gateway/22c32c3"
GATEWAY = "crates/scm-sdk/src/airs/gateway"
SOURCES["ai-gateway"] = {
    "pin": GW, "file": "openapi.yaml",
    "prefix": "vendor:ai-gateway:22c32c3:", "ident": "s_gw22c32_",
    "module": "gateway_official", "family": "gateway", "namespace": "airs::gateway",
    "title": "official Prisma AIRS AI Gateway", "openapi": "3.0.0", "version": "3.0.0", "operations": 207,
    "components": "reachable", "nullish": True, "contract": GATEWAY + "/official_contract.json", "client": GATEWAY,
    # The other 195 operations keep the bindings recorded in
    # contracts/native-gateway-bindings.json and the Portkey vendor ledgers.
    "scope": "adopted_only",
    # Named schemas compiled for typed integration configuration models.
    "extra_components": ["OpenAIConfiguration", "AnthropicConfiguration"],
    # Single members projected onto frozen models; their parents stay uncompiled.
    "projection_fields": [("CreateIntegrationRequest", "tags"), ("UpdateIntegrationRequest", "tags")],
    # Upstream publishes these without an operationId; the name is SDK-assigned
    # and only the query contract is used.
    "query_only": {"GET /integrations": "listIntegrations"},
    "new": {
        "GET /egress-allowlist": ("egress_allowlist", "AIGatewayEgressAllowlistClient", "list"),
        "POST /egress-allowlist": ("egress_allowlist", "AIGatewayEgressAllowlistClient", "create"),
        "GET /egress-allowlist/{egressAllowlistId}": ("egress_allowlist", "AIGatewayEgressAllowlistClient", "get"),
        "PUT /egress-allowlist/{egressAllowlistId}": ("egress_allowlist", "AIGatewayEgressAllowlistClient", "update"),
        "DELETE /egress-allowlist/{egressAllowlistId}": ("egress_allowlist", "AIGatewayEgressAllowlistClient", "delete"),
        "POST /messages": ("runtime_messages", "RuntimeClient", "create_message"),
        "POST /messages/count_tokens": ("runtime_messages", "RuntimeClient", "count_message_tokens"),
        "POST /decisions": ("runtime_messages", "RuntimeClient", "create_decisions"),
        "GET /workspaces": ("workspace_service", "WorkspaceServiceClient", "list"),
        "POST /workspaces": ("workspace_service", "WorkspaceServiceClient", "create"),
        "GET /workspaces/{id}": ("workspace_service", "WorkspaceServiceClient", "get"),
        "PUT /workspaces/{id}": ("workspace_service", "WorkspaceServiceClient", "update"),
    },
}

# Typed views added to frozen response models: (frozen root, source, upstream schema, fields).
RESPONSE_PROJECTIONS = (
    ("ScanBaseResponseSchema", "model-security-dp", "ScanBaseResponseSchema",
     ("channel", "model_uuid", "supply_chain_security_group_uuid", "supply_chain_security_group_name")),
    ("RuleEvaluationResponseSchema", "model-security-dp", "RuleEvaluationResponseSchema", ("analysis_type",)),
    ("CustomRuleListItemSchema", "model-security-mgmt", "CustomRuleListItemSchema", ("artifact_type",)),
    ("CustomRuleResponseSchema", "model-security-mgmt", "CustomRuleResponseSchema", ("artifact_type",)),
    ("ModelSecurityGroupResponseSchema", "model-security-mgmt", "ModelSecurityGroupResponseSchema", ("artifact_type",)),
    ("ModelSecurityRuleResponseSchema", "model-security-mgmt", "ModelSecurityRuleResponseSchema",
     ("analysis_type", "artifact_type")),
)
# Request fields added to strict frozen request roots through a versioned clone.
REQUEST_PROJECTIONS = (
    ("CustomRuleCreateRequestSchema", "model-security-mgmt", "CustomRuleCreateRequestSchema", ("artifact_type",)),
    ("GatewayIntegrationCreateRequestSchema", "ai-gateway", "CreateIntegrationRequest", ("tags",)),
    ("GatewayIntegrationUpdateRequestSchema", "ai-gateway", "UpdateIntegrationRequest", ("tags",)),
)
# Fields the frozen response root requires but the current specification no longer
# does. Requests keep the frozen requirement; a response may omit the field, and
# the unchanged public field type then holds its empty value.
RESPONSE_PRESENCE_WAIVERS = (
    ("ModelSecurityRuleResponseSchema", "model-security-mgmt", "ModelSecurityRuleResponseSchema",
     ("editable_fields", "constant_values", "default_values")),
)
# Response fields the published schema requires but its own example omits. Omission
# is visible in the public type (`Optional<T>`), so a missing `error` never reads
# as `false`; requests keep the frozen requirement:
# (frozen root, pinned specification, its SHA-256, component example, fields).
RESPONSE_OPTIONAL_FIELDS = (
    ("ScanResponseSchema", "contracts/sources/pan-dev/openapi-specs/prisma-airs/scan/scan-service_latest.yaml",
     "e97a5a75d5a6073c56af022452d65197c2c474597a569f628fe1d7de0f63e7c3", "ExampleAsyncScanResults",
     ("timeout", "error", "errors")),
)
# Optional response objects that may also arrive as `null` or `{}` before the
# service has a value. Both decode as `Patch::Null`. No published example shows
# this; it is a reviewed tolerance: (frozen root, field).
RESPONSE_EMPTY_OBJECTS = (("ScanIdResultSchema", "result"),)
# Required response fields that may arrive as `null`, visible as `Nullable<T>`. Omission
# and other types still fail, and requests keep the frozen requirement. AgentGuard has no
# published specification. The Model Security data plane publishes the skill scan of its
# `/v1/artifact-scans` route, and only a field that is nullable there qualifies. That is
# evidence from a sibling route, not a contract of this one; `observed` records what is
# known of the AgentGuard route itself. The sibling's `total_items` is nullable too and is
# deliberately not adopted, so a page without its total still fails:
# (frozen root, response roots that validate through it, source, sibling schema, {field: observed}).
RESPONSE_NULLABLE_FIELDS = (
    ("AgentGuardScanSchema", ("AgentGuardScanListSchema",), "model-security-dp", "ArtifactScanDetailResponseSchema", {
        "fingerprint": "`null` in at least one row of GET /v1/scans, recorded live by prisma-airs-cli on 2026-10-20",
        "artifact_type": "not recorded as `null` on the AgentGuard route",
    }),
)
# Required response fields that may arrive as `null` or not at all, visible as `Patch<T>`.
# A value must still match the frozen schema, and requests keep the frozen requirement.
# The pinned specification must not declare the field on the answer itself, so nothing
# published requires it, and each named sibling must publish the same setting as
# `nullable`. The detail's `nullable` stands beside a `$ref`, which OpenAPI 3.0 ignores;
# the MCP answers carry the evidence alone if need be. `observed` records what is known of the route itself:
# (frozen root, source, upstream schema, field, sibling schemas and fields, observed).
RESPONSE_PATCH_FIELDS = (
    ("GatewayIntegrationWorkspacesResponseSchema", "ai-gateway", "IntegrationWorkspacesResponse", "global_workspace_access",
     (("IntegrationDetailResponse", "global_workspace_access_settings"),
      ("McpIntegrationWorkspacesLegacyResponse", "global_workspace_access"),
      ("McpIntegrationWorkspacesListResponse", "global_workspace_access")),
     "`null` in GET /integrations/{id}/workspaces on 2026-12-23, for one of seven integrations and for a newly "
     "created one; a missing field was not observed"),
)
# Required fields of objects inside a response that the service leaves out when nobody
# set them, visible as `Optional<T>`. Only omission is accepted: `null` and other types
# still fail, the containing objects stay required, and requests keep the frozen
# requirement. The pinned specification alone does not justify this. It uses one schema
# for requests and answers, and an answer without `async` was observed although that
# schema requires it. So each row states what the pinned schema says about the field
# ("optional", "required" or "undeclared"), which fails when it changes, and `observed`
# records what is known of the route itself. A row without an observation of its own is a
# reviewed tolerance: (frozen root, source, ((path, upstream schema, {field: (published, observed)}), ...)).
SPARSE_GUARDRAIL = "missing in GET /guardrails/{id} on 2026-12-23, for a guardrail created with only `deny` in its actions"
RESPONSE_OPTIONAL_MEMBERS = (
    ("GatewayGuardrailDetailSchema", "ai-gateway", (
        (("actions",), "GuardrailActions", {
            "async": ("required", SPARSE_GUARDRAIL),
            "sequential": ("undeclared", SPARSE_GUARDRAIL),
            "deny": ("required", "a missing field was not observed; requests may leave it out like the other fields"),
        }),
        (("checks", "[]"), "GuardrailCheck", {"is_enabled": ("optional", SPARSE_GUARDRAIL)}),
    )),
)
# Frozen refinements whose clones reuse the original's reviewed binding
# (`nonempty_object` on the integration update request).
CLONED_SEMANTICS = {"s006366"}


def semantic_aliases():
    """Cloned semantic nodes and the frozen originals whose bindings they reuse."""
    return {CLONE_ID + sid: sid for sid in sorted(CLONED_SEMANTICS)}


# Frozen closed discriminated unions that must not fail a whole response when the
# service adds a variant: (frozen union root, response roots that validate through it).
# Request validation keeps using the closed frozen roots.
RESPONSE_OPEN_UNIONS = (
    ("DetectionRuleSchema", ("DataProfileResponseSchema", "PageDataProfileResponseSchema")),
)
# Frozen closed unions of stream events that must not end a stream when the service sends a
# new event type. The clone selects a variant by its literal tag, so a known type that does
# not fit its schema still fails, and names the field: (frozen root, source, upstream schema, tag).
RESPONSE_OPEN_EVENTS = (
    ("GatewayInferenceResponseStreamEventSchema", "ai-gateway", "ResponseStreamEvent", "type"),
)


def sha(data):
    return vo.sha(data)


def waiver(name, field):
    """Identity of the response-only wrapper around one cloned field."""
    return CLONE_ID + "waive_" + sha((name + "." + field).encode())[:16]


def patch_nodes(name, field, inner):
    """The optional wrapper around a nullable one that the generator types as `Patch<T>`."""
    nullable = waiver(name, field + ".null")
    return {waiver(name, field): {"kind": "ZodOptional", "inner": {"$ref": nullable}},
            nullable: {"kind": "ZodNullable", "inner": dict(inner)}}


def member_waiver(name, path, field):
    """Identity of the response-only wrapper around one field of a nested object."""
    return waiver(name, ".".join((*path, field)))


def references(value):
    if isinstance(value, dict):
        if "$ref" in value:
            yield value["$ref"]
        for child in value.values():
            yield from references(child)
    elif isinstance(value, list):
        for child in value:
            yield from references(child)


def remap(value, mapping):
    if isinstance(value, dict):
        return {key: mapping.get(child, child) if key == "$ref" else remap(child, mapping)
                for key, child in value.items()}
    if isinstance(value, list):
        return [remap(child, mapping) for child in value]
    return value


def typed_view(nodes):
    """Model-only view of the compiled graph.

    Upstream writes an open vocabulary as `Enum | string`. Validation keeps that
    union, so a request may carry any string. The typed model uses the named open
    enum itself, whose `Unknown(String)` variant holds every other value.
    """
    nodes = copy.deepcopy(nodes)
    mapping = {}
    for sid, node in nodes.items():
        if node["kind"] != "ZodUnion":
            continue
        kinds = [(variant["$ref"], nodes[variant["$ref"]]) for variant in node["variants"]]
        enums = [ref for ref, child in kinds if child["kind"] == "ZodEnum"]
        strings = [ref for ref, child in kinds if child["kind"] == "ZodString" and not child["checks"]]
        nulls = [ref for ref, child in kinds if child["kind"] == "ZodNull"]
        if len(enums) == 1 and len(strings) == 1 and len(enums) + len(strings) + len(nulls) == len(kinds):
            if nulls:
                nodes[sid] = {"kind": "ZodNullable", "inner": {"$ref": enums[0]}}
            else:
                mapping[sid] = enums[0]
    return remap(nodes, mapping)


def structural(value):
    """Drop documentation so only wire-relevant structure is compared."""
    if isinstance(value, list):
        return [structural(item) for item in value]
    if isinstance(value, dict):
        return {key: structural(item) for key, item in value.items()
                if key not in ("description", "summary", "title", "example", "examples", "tags")
                and not (key == "parameters" and item == [])}
    return value


def red_team_scope():
    """Prove the 5c22b41 Red Team documents add only the reviewed workspace scope."""
    import red_team_dataplane as helper
    pin = json.loads((ROOT / PAN / "source.json").read_text())
    active = {row["upstreamPath"]: row for row in
              json.loads((ROOT / "contracts/airs-active-sources.json").read_text())["sources"]}
    bindings = {}
    for row in json.loads((ROOT / "contracts/airs-operations.json").read_text())["operations"]:
        bindings[(row["source"], row["method"], row["path"])] = row["nativeBindings"]
    planes, scoped, plain = {}, set(), set()
    for plane, (current_path, base_path, count) in RED_TEAM.items():
        row = pin["files"][current_path]
        data = (ROOT / row["path"]).read_bytes()
        if sha(data) != row["sha256"]:
            raise ValueError("Vendored Red Team specification differs from its pin: " + current_path)
        current = vo.read_yaml(ROOT, ROOT / row["path"])
        base_row = active[base_path]
        base_file = ROOT / base_row["activeSpecificationPath"]
        if sha(base_file.read_bytes()) != base_row["activeSpecificationSha256"]:
            raise ValueError("Red Team generation pin changed: " + base_path)
        base = vo.read_yaml(ROOT, base_file)
        if current["info"]["version"] != base["info"]["version"]:
            raise ValueError("Red Team API version changed; a full re-pin is required: " + plane)
        reduced = copy.deepcopy(current)
        # The broker already declared a generic 403; the data and management
        # planes gain a typed WorkspaceScopeError body.
        typed_refusal = plane != "broker"
        error = reduced["components"]["schemas"].pop("WorkspaceScopeError", None)
        if (error is not None) != typed_refusal or (typed_refusal and structural(error) != {
                "type": "object", "required": ["code", "message"], "properties": {
                    "code": {"type": "string", "enum": ["missing_scope_header", "missing_scope_access"]},
                    "message": {"type": "string"}}}):
            raise ValueError("WorkspaceScopeError differs from the reviewed shape: " + plane)
        rows = []
        for method, path, op, _ in vo.operations(reduced):
            headers = [p for p in op.get("parameters", []) if p.get("in") == "header"]
            declared = bool(headers)
            if headers:
                if [structural(p) for p in headers] != [{"in": "header", "name": WORKSPACE_HEADER, "required": False,
                                                         "schema": {"type": "string"}}]:
                    raise ValueError("Unreviewed header parameter: " + path)
                op["parameters"] = [p for p in op["parameters"] if p.get("in") != "header"]
                if not op["parameters"]:
                    del op["parameters"]
                refused = op["responses"].pop("403", None) if typed_refusal else {}
                if typed_refusal and (refused is None or structural(refused) != {"content": {"application/json": {
                        "schema": {"$ref": "#/components/schemas/WorkspaceScopeError"}}}}):
                    raise ValueError("Scoped operation lacks the reviewed 403 response: " + path)
            elif typed_refusal and "403" in op["responses"]:
                raise ValueError("Unscoped operation gained a 403 response: " + path)
            native = bindings[(base_path, method, path)]
            for binding in native:
                (scoped if declared else plain).add((binding["class"], binding["method"], binding["source"]))
            rows.append({"operationId": op["operationId"], "method": method, "path": path,
                         "workspaceHeader": declared, "typedRefusal": declared and typed_refusal,
                         "nativeBindings": native})
        if len(rows) != count:
            raise ValueError("Red Team operation recount differs: " + plane)
        residual = RED_TEAM_RESIDUAL.get(plane, [])
        for item in residual:
            parts = [part.replace("~1", "/").replace("~0", "~") for part in item["pointer"].split("/")[1:]]
            holder = reduced
            for part in parts[:-1]:
                holder = holder[part]
            if parts[-1] not in holder:
                raise ValueError("Reviewed residual difference is absent: " + item["pointer"])
            del holder[parts[-1]]
        for section in ("paths", "components", "servers", "security", "openapi"):
            if structural(reduced.get(section)) != structural(base.get(section)):
                raise ValueError(f"Red Team {plane} {section} differs beyond the reviewed workspace scope")
        planes[plane] = {"upstreamPath": current_path, "path": row["path"], "sha256": row["sha256"],
                         "generationPin": base_row["activeSpecificationPath"],
                         "generationPinSha256": base_row["activeSpecificationSha256"],
                         "apiVersion": str(current["info"]["version"]), "operationCount": len(rows),
                         "scopedOperations": sum(r["workspaceHeader"] for r in rows),
                         "residualDifferences": residual, "operations": rows}
    if scoped & plain:
        raise ValueError("A native method serves both scoped and unscoped operations")
    # Every other public request method targets an endpoint outside these documents.
    directory = ROOT / "crates/scm-sdk/src/airs/red_team"
    methods = []
    for file in sorted(directory.glob("*.rs")):
        text = file.read_text()
        for cls in re.findall(r"(?m)^impl (\w+) \{", text):
            for member in re.findall(r"(?m)^    pub async fn (\w+)", helper.client_impl(text, cls)):
                key = (cls, member, "crates/scm-sdk/src/airs/red_team/" + file.name)
                body = helper.native_method(text, cls, member)
                sends = re.search(r"\.send_\w+\(", body) is not None
                unscoped = ".plain()" in body or "client: Client" in text.split("impl " + cls)[0].rsplit("pub struct " + cls, 1)[-1]
                expected = "scoped" if key in scoped else "plain"
                if sends and (expected == "plain") != unscoped:
                    raise ValueError(f"Workspace scope of {cls}.{member} differs from the pinned specification")
                methods.append({"class": cls, "method": member, "source": key[2],
                                "scope": expected if sends else "delegates",
                                "specified": key in scoped or key in plain})
    missing = (scoped | plain) - {(m["class"], m["method"], m["source"]) for m in methods}
    if missing:
        raise ValueError("Bound native method is missing: " + str(sorted(missing)))
    return {"schemaVersion": 1, "repository": pin["repository"], "commit": pin["commit"], "header": WORKSPACE_HEADER,
            "policy": "The header is sent only when the caller selects a workspace, and only on operations whose pinned specification declares it.",
            "errorSchema": {"name": "WorkspaceScopeError", "status": 403, "codes": ["missing_scope_header", "missing_scope_access"],
                            "native": "scm_sdk::airs::red_team::WorkspaceScopeError"},
            "counts": {"operations": sum(p["operationCount"] for p in planes.values()),
                       "scopedOperations": sum(p["scopedOperations"] for p in planes.values()),
                       "scopedNativeMethods": len(scoped), "plainNativeMethods": sum(m["scope"] == "plain" for m in methods)},
            "planes": planes, "nativeMethods": methods,
            "liveAcceptance": "Not established; no tenant was exercised."}


GATEWAY_SCOPE = ROOT / "crates/scm-sdk/src/airs/gateway/workspace_scope.json"
GATEWAY_PLANES = {"https://api.apps.paloaltonetworks.com/ai_gw/v2": "control",
                  "https://api.apps.paloaltonetworks.com/ai_gw/admin/v2": "admin",
                  "https://api.apps.paloaltonetworks.com/ai_gw": "admin-in-path",
                  "https://api.sase.paloaltonetworks.com/airs/workspace/v1": "workspace"}


def gateway_workspace_scope(source):
    """Which existing control-plane routes take the `workspace_id` query.

    The official document declares the parameter on 83 operations, 80 of them on
    the control plane, where it is required. Every control-plane route the SDK
    already binds is listed with that fact, so a client can add the caller's
    selected workspace exactly where upstream declares the parameter. Admin
    routes declare it only as an optional list filter, which their own options
    carry.
    """
    def shape(path):
        return re.sub(r"\{[^}]*\}", "{}", path)
    official, declaring = {}, collections.Counter()
    for method, path, op, inherited in source.ops:
        servers = op.get("servers") or source.spec["paths"][path].get("servers")
        plane = GATEWAY_PLANES[servers[0]["url"]] if servers else "gateway"
        declared = [vo.parameter(source.spec, value) for value in list(inherited) + op.get("parameters", [])]
        scoped = [p for p in declared if p["in"] == "query" and p["name"] == "workspace_id"]
        if scoped:
            declaring[plane] += 1
        if plane != "control":
            continue
        key = (method, shape(path))
        if key in official:
            raise ValueError("Official control-plane routes collide: " + str(key))
        official[key] = {"declared": bool(scoped), "required": bool(scoped and scoped[0].get("required"))}
    routes = {}
    for row in json.loads((ROOT / "contracts/native-gateway-bindings.json").read_text())["operations"]:
        key = (row["method"], shape(row["route"]))
        if row["plane"] not in ("gateway_data", "gateway_data_or_admin") or key not in official:
            continue
        routes[key] = {"method": row["method"], "path": key[1], "workspaceId": official[key]["declared"],
                       "required": official[key]["required"]}
    rows = [routes[key] for key in sorted(routes)]
    return {"schemaVersion": 1, "parameter": "workspace_id", "plane": "control",
            "officialOperationsDeclaring": dict(sorted(declaring.items())),
            "boundRoutes": len(rows), "boundRoutesDeclaring": sum(row["workspaceId"] for row in rows),
            "routes": rows}


def pinned(config):
    """Return the parsed document after proving the committed bytes are the reviewed pin."""
    pin = json.loads((ROOT / config["pin"] / "source.json").read_text())
    row = pin["files"][config["file"]]
    source = ROOT / row["path"]
    data = source.read_bytes()
    if source.is_symlink() or sha(data) != row["sha256"] or len(data) != row["bytes"]:
        raise ValueError("Vendored specification differs from its reviewed pin: " + row["path"])
    if pin.get("licensePath"):
        notice = ROOT / pin["licensePath"]
        if notice.is_symlink() or sha(notice.read_bytes()) != pin["licenseSha256"]:
            raise ValueError("Vendored license notice is missing or changed: " + pin["licensePath"])
    elif not pin.get("authorization"):
        raise ValueError("A source without a license needs a recorded owner authorization")
    spec = vo.read_yaml(ROOT, source)
    if spec["openapi"] != config["openapi"] or str(spec["info"]["version"]) != config["version"]:
        raise ValueError("Unexpected specification version: " + row["path"])
    return pin, row, spec


class Source:
    def __init__(self, name, config):
        self.name, self.config = name, config
        self.pin, self.row, self.spec = pinned(config)
        self.prefix = config["prefix"]
        self.ops = vo.operations(self.spec)
        if len(self.ops) != config["operations"]:
            raise ValueError(f"Operation recount differs from the reviewed pin: {name} {len(self.ops)}")
        keys = {method + " " + path for method, path, _, _ in self.ops}
        if set(config["new"]) - keys:
            raise ValueError("Reviewed operation is absent upstream: " + str(sorted(set(config["new"]) - keys)))
        replacements = dict(config.get("replacements") or {})
        self.patch_requests = {}
        for patch, (full, _) in (config.get("patch_requests") or {}).items():
            declared = self.spec["components"]["schemas"]
            members = declared[patch]["properties"]
            for member in members.values():
                wrapper = declared[member.get("$ref", "").rsplit("/", 1)[-1]] if "$ref" in member else {}
                if set(wrapper.get("properties", {})) != {"present", "undefined"}:
                    raise ValueError("Patch request member is not a JsonNullable wrapper: " + patch)
            if set(members) - set(declared[full]["properties"]):
                raise ValueError("Patch request member has no full-request counterpart: " + patch)
            replacement = {"type": "object", "required": list(declared[patch].get("required", [])),
                           "properties": {name: declared[full]["properties"][name] for name in members}}
            replacements["#/components/schemas/" + patch] = (vo.digest(declared[patch]), replacement)
            self.patch_requests[patch] = {"fullRequest": full, "upstreamSha256": vo.digest(declared[patch]),
                                          "members": sorted(members)}
        self.compiler = vo.Compiler(
            self.spec, config["ident"], nullish_optional=config.get("nullish", False),
            replacements=replacements, ordered_one_of=config.get("ordered_one_of", ()),
            presence_waivers=config.get("waivers", ()))
        self.roots, self.meta = {}, {}
        schemas = self.spec.get("components", {}).get("schemas", {})
        if config["components"] == "all":
            for component in schemas:
                self.compiler.component(component)
        for method, path, op, inherited in self.ops:
            if config["components"] == "all" or method + " " + path in config["new"]:
                roots, meta = vo.compile_operation(self.compiler, self.spec, self.prefix, method, path, op, inherited)
                self.roots.update(roots)
                self.meta[op["operationId"]] = meta
        for component in config.get("extra_components", ()):
            self.compiler.component(component)
        self.query_only = {}
        for method, path, op, inherited in self.ops:
            assigned = config.get("query_only", {}).get(method + " " + path)
            if assigned is None:
                continue
            if "operationId" in op or assigned in self.meta:
                raise ValueError("SDK-assigned operation name is no longer needed or collides: " + assigned)
            declared = [vo.parameter(self.spec, value) for value in list(inherited) + op.get("parameters", [])]
            query = {p["name"]: p["schema"] for p in declared if p["in"] == "query"}
            root = self.prefix + assigned + ":query"
            self.roots[root] = self.compiler.compile(
                {"type": "object", "properties": query, "additionalProperties": False,
                 "required": [p["name"] for p in declared if p["in"] == "query" and p.get("required")]},
                "#/operations/" + assigned + "/query")
            self.query_only[assigned] = {"method": method, "path": path, "querySchema": root,
                                         "queryKinds": {key: vo.scalar_kind(self.spec, value) for key, value in query.items()}}
        # One member of an otherwise uncompiled schema, as an optional view.
        self.projected = {}
        for component, field in config.get("projection_fields", ()):
            declared = schemas[component]
            pointer = f"#/components/schemas/{component}/properties/{field}"
            self.projected[(component, field)] = self.compiler.compile(declared["properties"][field], pointer)
        self.compiler.verify()
        self.components = {component: self.compiler.ident("#/components/schemas/" + component) for component in schemas
                           if self.compiler.ident("#/components/schemas/" + component) in self.compiler.nodes}
        self.roots.update({self.prefix + component: sid for component, sid in self.components.items()})
        # Inline object bodies and responses get a typed model named after their operation.
        self.inline = {}
        for operation, meta in self.meta.items():
            for part, suffix in (("requestSchema", "Request"), ("responseSchema", "Response")):
                sid = self.roots.get(meta[part]) if meta[part] else None
                if sid and sid not in self.components.values() and self.compiler.nodes[sid]["kind"] == "ZodObject":
                    name = operation[:1].upper() + operation[1:] + suffix
                    if name in self.components or name in self.inline:
                        raise ValueError("Inline model name collides: " + name)
                    self.inline[name] = sid
        self.generator = None
        self.model_nodes = typed_view(self.compiler.nodes)

    def property_schema(self, component, field):
        if (component, field) in self.projected:
            return self.projected[(component, field)]
        node = self.compiler.nodes[self.components[component]]
        if node["kind"] != "ZodObject" or field not in node["properties"]:
            raise ValueError(f"Upstream schema {component} does not declare {field}")
        return node["properties"][field]["schema"]["$ref"]

    def model_source(self, generator_class):
        """Typed models for every named upstream schema this source compiled."""
        inventory = {"schemas": {"definitions": self.model_nodes, "roots": []}, "exports": [
            {"name": component, "kind": "schema", "schema": {"$ref": sid},
             "classification": {"namespace": self.config["namespace"]}}
            for component, sid in {**self.components, **self.inline}.items()]}
        self.generator = generator_class(inventory)
        text = self.generator.generate(self.config["family"])[MODELS / "generated.rs"]
        for old, new in ((",JsonObject", ""), ("frozen schema", "vendor schema"),
                         ("#![allow(clippy::large_enum_variant)]", "#![allow(clippy::large_enum_variant, unused_imports)]"),
                         ("//! Generated native models. Regenerate with tools/generate_models.py.",
                          f"//! Generated from the pinned {self.config['title']} specification "
                          f"({self.pin['repository'].rsplit('/', 1)[-1]} {self.pin['commit'][:7]}).\n"
                          "//! Regenerate with tools/generate_models.py; see package NOTICE.")):
            text = text.replace(old, new)
        return text


class Overlay:
    def __init__(self):
        inventory = json.loads(TYPESCRIPT.read_text())
        self.baseline = inventory["schemas"]["definitions"]
        self.frozen = {entry["name"]: entry["schema"]["$ref"] for entry in inventory["exports"] if entry["kind"] == "schema"}
        self.sources = {name: Source(name, config) for name, config in SOURCES.items()}
        idents = [config["ident"] for config in SOURCES.values()] + [CLONE_ID]
        if len(set(idents)) != len(idents) or any(a != b and a.startswith(b) for a in idents for b in idents):
            raise ValueError("Vendor schema identity namespaces overlap")
        # Frozen nodes whose validation must change, with their complete ancestors.
        changed = {self.target(name) for name, _, _, _ in REQUEST_PROJECTIONS + RESPONSE_PRESENCE_WAIVERS}
        changed |= {self.target(row[0]) for row in RESPONSE_OPTIONAL_FIELDS + RESPONSE_EMPTY_OBJECTS + RESPONSE_NULLABLE_FIELDS + RESPONSE_PATCH_FIELDS}
        changed |= {self.member(name, path) for name, _, members in RESPONSE_OPTIONAL_MEMBERS for path, _, _ in members}
        for name, _ in RESPONSE_OPEN_UNIONS:
            union = self.baseline[self.frozen[name]]
            if union["kind"] != "ZodDiscriminatedUnion" or union.get("preserveUnknownResponse"):
                raise ValueError("Open-union review no longer applies: " + name)
            changed.add(self.frozen[name])
        changed |= {self.unwrapped(self.frozen[name]) for name, _, _, _ in RESPONSE_OPEN_EVENTS}
        closure = set(changed)
        while True:
            expanded = closure | {sid for sid, node in self.baseline.items() if closure.intersection(references(node))}
            if expanded == closure:
                break
            closure = expanded
        # A cloned refinement keeps its original's reviewed semantic binding.
        self.semantic = {CLONE_ID + sid: sid for sid in sorted(closure)
                         if self.baseline[sid]["kind"] in ("ZodDefault", "ZodEffects")}
        if set(self.semantic.values()) - CLONED_SEMANTICS:
            raise ValueError("Cloned frozen closure needs a reviewed semantic alias: "
                             + str(sorted(set(self.semantic.values()) - CLONED_SEMANTICS)))
        self.mapping = {sid: CLONE_ID + sid for sid in sorted(closure)}
        self.clone_roots = {CLONE_PREFIX + name: self.mapping[sid] for name, sid in self.frozen.items() if sid in closure}
        self.clone_nodes = {}
        for name, source, upstream, fields in RESPONSE_PRESENCE_WAIVERS:
            frozen, current = self.baseline[self.target(name)], self.sources[source].spec["components"]["schemas"][upstream]
            for field in fields:
                if frozen["properties"][field].get("inputPresence") != "rejects" or field in current.get("required", []):
                    raise ValueError(f"Presence waiver is not justified by the pinned specification: {name}.{field}")
                self.clone_nodes[waiver(name, field)] = {"kind": "ZodOptional", "inner": dict(frozen["properties"][field]["schema"]),
                                             "responseOnly": True}
        self.event_unions = {self.mapping[self.unwrapped(self.frozen[row[0]])]: self.event_union(*row) for row in RESPONSE_OPEN_EVENTS}
        self.examples = {}
        for name, path, digest, example, fields in RESPONSE_OPTIONAL_FIELDS:
            self.examples[name] = self.published_example(name, path, digest, example, fields)
            for field in fields:
                self.clone_nodes[waiver(name, field)] = {
                    "kind": "ZodOptional", "responseOnly": True,
                    "inner": dict(self.baseline[self.target(name)]["properties"][field]["schema"])}
        for name, field in RESPONSE_EMPTY_OBJECTS:
            entry = self.baseline[self.target(name)]["properties"][field]
            if (entry.get("inputPresence"), entry.get("inputNull")) != ("accepts", "rejects"):
                raise ValueError(f"Empty-object review no longer applies: {name}.{field}")
            self.clone_nodes[waiver(name, field)] = {
                "kind": "ZodNullable", "responseOnly": True, "emptyObjectAsNull": True,
                "inner": remap(entry["schema"], self.mapping)}
        for name, responses, source, upstream, fields in RESPONSE_NULLABLE_FIELDS:
            if any(self.target(response) not in closure for response in responses):
                raise ValueError("Nullable response root does not reach its frozen schema: " + name)
            for field in fields:
                self.nullable_evidence(name, source, upstream, field)
                self.clone_nodes[waiver(name, field)] = {
                    "kind": "ZodNullable", "responseOnly": True,
                    "inner": dict(self.baseline[self.target(name)]["properties"][field]["schema"])}
        for name, source, upstream, field, siblings, _ in RESPONSE_PATCH_FIELDS:
            self.patch_evidence(name, source, upstream, field, siblings)
            entry = self.baseline[self.target(name)]["properties"][field]
            for sid, node in patch_nodes(name, field, entry["schema"]).items():
                self.clone_nodes[sid] = {**node, "responseOnly": True}
        for name, source, path, upstream, field, disposition, _ in self.optional_members():
            self.member_evidence(name, source, path, upstream, field, disposition)
            self.clone_nodes[member_waiver(name, path, field)] = {
                "kind": "ZodOptional", "responseOnly": True,
                "inner": dict(self.baseline[self.member(name, path)]["properties"][field]["schema"])}
        for name, source, upstream, fields in REQUEST_PROJECTIONS + RESPONSE_PROJECTIONS:
            for field in fields:
                if field in self.baseline[self.target(name)]["properties"]:
                    raise ValueError(f"Frozen schema already declares {name}.{field}")
                self.sources[source].property_schema(upstream, field)

    def nullable_evidence(self, name, source, upstream, field):
        """The pinned sibling property that permits `null` where the frozen root does not."""
        entry = self.baseline[self.target(name)]["properties"][field]
        if (entry.get("inputPresence"), entry.get("inputNull")) != ("rejects", "rejects"):
            raise ValueError(f"Nullable response review no longer applies: {name}.{field}")
        published = self.sources[source].spec["components"]["schemas"][upstream]["properties"].get(field, {})
        if {"type": "null"} not in published.get("anyOf", []):
            raise ValueError(f"Nullable response field is not justified by the pinned specification: {name}.{field}")
        return published

    def patch_evidence(self, name, source, upstream, field, siblings):
        """The pinned siblings that publish `null` for a field the answer itself does not declare."""
        entry = self.baseline[self.target(name)]["properties"][field]
        if (entry.get("inputPresence"), entry.get("inputNull")) != ("rejects", "rejects"):
            raise ValueError(f"Patch response review no longer applies: {name}.{field}")
        schemas = self.sources[source].spec["components"]["schemas"]
        answer = [schemas[upstream], *schemas[upstream].get("allOf", [])]
        if (any("$ref" in part for part in answer) or not any("properties" in part for part in answer)
                or any(field in part.get("properties", {}) or field in part.get("required", []) for part in answer)):
            raise ValueError(f"The pinned specification declares the field now; review it: {upstream}.{field}")
        if not siblings:
            raise ValueError(f"Patch response field needs a published sibling: {name}.{field}")
        published = []
        for schema, member in siblings:
            parts = [schemas[schema], *schemas[schema].get("allOf", [])]
            found = [part["properties"][member] for part in parts if member in part.get("properties", {})]
            if len(found) != 1 or found[0].get("nullable") is not True:
                raise ValueError(f"Patch response field is not justified by the pinned specification: {schema}.{member}")
            published.append({"schema": schema, "field": member, "published": found[0]})
        return published

    @staticmethod
    def optional_members():
        """One row for each field of `RESPONSE_OPTIONAL_MEMBERS`."""
        for name, source, members in RESPONSE_OPTIONAL_MEMBERS:
            for path, upstream, fields in members:
                for field, (disposition, observed) in fields.items():
                    yield name, source, path, upstream, field, disposition, observed

    def member_evidence(self, name, source, path, upstream, field, disposition):
        """What the pinned schema of a nested object publishes about a field the frozen one requires."""
        entry = self.baseline[self.member(name, path)]["properties"][field]
        if (entry.get("inputPresence"), entry.get("inputNull")) != ("rejects", "rejects"):
            raise ValueError(f"Optional member review no longer applies: {name}.{field}")
        schema = self.sources[source].spec["components"]["schemas"][upstream]
        if schema.get("type") != "object" or "properties" not in schema or {"allOf", "$ref"} & set(schema):
            raise ValueError("Optional member schema is not a plain object: " + upstream)
        published = schema["properties"].get(field)
        required = field in schema.get("required", [])
        actual = "required" if required else "undeclared" if published is None else "optional"
        if actual != disposition:
            raise ValueError(f"The pinned specification says something else now; review it: {upstream}.{field}")
        return published

    def unwrapped(self, sid):
        """The node behind any lazy references."""
        while self.baseline[sid]["kind"] == "ZodLazy":
            sid = self.baseline[sid]["target"]["$ref"]
        return sid

    def event_union(self, name, source, upstream, tag):
        """The frozen event union, dispatched by the literal tag each variant requires."""
        union = self.baseline[self.unwrapped(self.frozen[name])]
        if union["kind"] != "ZodUnion":
            raise ValueError("Open-event review no longer applies: " + name)
        mapping = []
        for variant in union["variants"]:
            node = self.baseline[self.unwrapped(variant["$ref"])]
            entry = node.get("properties", {}).get(tag, {})
            literal = self.baseline[self.unwrapped(entry["schema"]["$ref"])] if entry else {}
            if (node["kind"], literal.get("kind"), entry.get("inputPresence")) != ("ZodObject", "ZodLiteral", "rejects"):
                raise ValueError("Stream event variant has no required literal tag: " + name)
            mapping.append({"value": literal["value"], "schema": dict(variant)})
        tags = [row["value"] for row in mapping]
        schemas = self.sources[source].spec["components"]["schemas"]
        published = [schemas[row["$ref"].rsplit("/", 1)[-1]]["properties"][tag]["enum"] for row in schemas[upstream]["anyOf"]]
        if len(set(tags)) != len(tags) or not all(isinstance(value, str) and value for value in tags) or [[value] for value in tags] != published:
            raise ValueError("Stream event tags differ from the pinned specification: " + name)
        return {"kind": "ZodDiscriminatedUnion", "discriminator": tag, "variants": copy.deepcopy(union["variants"]),
                "discriminatorMapping": mapping, "preserveUnknownResponse": True}

    def published_example(self, name, path, digest, example, fields):
        """The pinned example that omits the fields its own schema requires."""
        if sha((ROOT / path).read_bytes()) != digest:
            raise ValueError("Pinned specification changed: " + path)
        components = vo.read_yaml(ROOT, ROOT / path)["components"]
        required = components["schemas"][name.removesuffix("Schema")]["required"]
        value = components["examples"][example]["value"]
        frozen = self.baseline[self.target(name)]["properties"]
        for field in fields:
            if (frozen[field].get("inputPresence") != "rejects" or field not in required
                    or any(field in row["result"] for row in value)):
                raise ValueError(f"Optional response field is not justified by the pinned example: {name}.{field}")
        if any(field not in row["result"] for row in value for field in set(required) - set(fields)):
            raise ValueError("The pinned example omits an unreviewed required field: " + name)
        return value

    def target(self, name):
        """The object node of a frozen root, behind any refinement or presence wrapper."""
        sid = self.frozen[name]
        while self.baseline[sid]["kind"] in ("ZodEffects", "ZodDefault", "ZodOptional", "ZodNullable"):
            sid = self.baseline[sid]["inner"]["$ref"]
        if self.baseline[sid]["kind"] != "ZodObject":
            raise ValueError("Frozen root is not an object: " + name)
        return sid

    def member(self, name, path):
        """The object node a path reaches from a frozen root; `[]` steps into an array."""
        sid = self.target(name)
        for step in path:
            node = self.baseline[sid]
            sid = (node["element"] if step == "[]" else node["properties"][step]["schema"])["$ref"]
        if self.baseline[sid]["kind"] != "ZodObject":
            raise ValueError(f"Frozen member is not an object: {name}.{'.'.join(path)}")
        return sid

    # -- validation graph -------------------------------------------------
    def nodes(self):
        merged = {}
        for source in self.sources.values():
            if set(merged) & set(source.compiler.nodes):
                raise ValueError("Vendor schema identities collide")
            merged.update(source.compiler.nodes)
        return merged

    def roots(self):
        merged = dict(self.clone_roots)
        for source in self.sources.values():
            if set(merged) & set(source.roots):
                raise ValueError("Vendor root names collide")
            merged.update(source.roots)
        return merged

    def optional(self, sid, nodes):
        """An optional view of a compiled property schema; reuse it when already optional."""
        if nodes[sid]["kind"] == "ZodOptional" and not nodes[sid].get("responseOnly"):
            return sid, None
        wrapper = CLONE_ID + "opt_" + sha(sid.encode())[:16]
        return wrapper, {"kind": "ZodOptional", "inner": {"$ref": sid}}

    def extend_graph(self, graph):
        result = copy.deepcopy(graph)
        additions, roots = self.nodes(), self.roots()
        if set(additions) & set(result["nodes"]) or set(roots) & set(result["roots"]):
            raise ValueError("Adoption and existing graph namespaces collide")
        for name, sid in self.frozen.items():
            if sid in self.mapping and graph["roots"].get(name) != sid:
                raise ValueError("Frozen root identity changed: " + name)
        result["nodes"].update(additions)
        for sid, clone in self.mapping.items():
            if clone in result["nodes"]:
                raise ValueError("Frozen clone identity collision")
            result["nodes"][clone] = remap(graph["nodes"][sid], self.mapping)
        result["nodes"].update(copy.deepcopy(self.clone_nodes))
        for name, _, _, fields in RESPONSE_PRESENCE_WAIVERS:
            properties = result["nodes"][self.mapping[self.target(name)]]["properties"]
            for field in fields:
                properties[field] = {**properties[field], "schema": {"$ref": waiver(name, field)}, "inputPresence": "accepts"}
        for name, _, _, _, fields in RESPONSE_OPTIONAL_FIELDS:
            properties = result["nodes"][self.mapping[self.target(name)]]["properties"]
            for field in fields:
                properties[field] = {**properties[field], "schema": {"$ref": waiver(name, field)}, "inputPresence": "accepts"}
        for name, field in RESPONSE_EMPTY_OBJECTS:
            properties = result["nodes"][self.mapping[self.target(name)]]["properties"]
            properties[field] = {**properties[field], "schema": {"$ref": waiver(name, field)}, "inputNull": "accepts"}
        for name, _, _, _, fields in RESPONSE_NULLABLE_FIELDS:
            properties = result["nodes"][self.mapping[self.target(name)]]["properties"]
            for field in fields:
                properties[field] = {**properties[field], "schema": {"$ref": waiver(name, field)}, "inputNull": "accepts"}
        for name, _, _, field, _, _ in RESPONSE_PATCH_FIELDS:
            properties = result["nodes"][self.mapping[self.target(name)]]["properties"]
            properties[field] = {**properties[field], "schema": {"$ref": waiver(name, field)},
                                 "inputPresence": "accepts", "inputNull": "accepts"}
        for name, _, path, _, field, _, _ in self.optional_members():
            properties = result["nodes"][self.mapping[self.member(name, path)]]["properties"]
            properties[field] = {**properties[field], "schema": {"$ref": member_waiver(name, path, field)},
                                 "inputPresence": "accepts"}
        for name, source, upstream, fields in REQUEST_PROJECTIONS:
            properties = result["nodes"][self.mapping[self.target(name)]]["properties"]
            for field in fields:
                child, wrapper = self.optional(self.sources[source].property_schema(upstream, field), result["nodes"])
                if wrapper is not None:
                    result["nodes"][child] = wrapper
                properties[field] = {"schema": {"$ref": child}, "inputPresence": "accepts", "inputNull": "rejects"}
        for name, _ in RESPONSE_OPEN_UNIONS:
            result["nodes"][self.mapping[self.frozen[name]]]["preserveUnknownResponse"] = True
        result["nodes"].update(copy.deepcopy(self.event_unions))
        result["roots"].update(roots)
        if any(result["nodes"][sid] != node for sid, node in graph["nodes"].items()):
            raise ValueError("Adoption changed a historical node")
        return result

    # -- typed models -----------------------------------------------------
    def model_outputs(self, generator_class):
        return {MODELS / (source.config["module"] + ".rs"): source.model_source(generator_class)
                for source in self.sources.values()}

    def augment_models(self, generator):
        """Add typed views to frozen models without touching frozen validation."""
        vendor = {}
        for source in self.sources.values():
            vendor.update(source.model_nodes)
        if set(vendor) & set(generator.nodes):
            raise ValueError("Adoption model node identity collision")
        generator.nodes.update(copy.deepcopy(vendor))
        for source in self.sources.values():
            if source.generator is None:
                raise ValueError("Vendor models must be generated before frozen models are augmented")
            generator.external_types.update({sid: f"super::{source.config['module']}::{name}"
                                             for sid, name in source.generator.names.items()})
            generator.external_modules.add(source.config["module"])
        additions = []
        for kind, rows in (("response", RESPONSE_PROJECTIONS), ("request", REQUEST_PROJECTIONS)):
            for name, source, upstream, fields in rows:
                sid = self.target(name)
                generator.nodes[sid] = copy.deepcopy(generator.nodes[sid])
                for field in fields:
                    child, wrapper = self.optional(self.sources[source].property_schema(upstream, field), generator.nodes)
                    if wrapper is not None:
                        generator.nodes[child] = wrapper
                    generator.nodes[sid]["properties"][field] = {"schema": {"$ref": child}, "vendorProjection": True}
                    additions.append({"frozenSchema": sid, "frozenRoot": name, "field": field, "kind": kind,
                                      "source": source, "upstreamSchema": upstream})
        for name, _, _, fields in RESPONSE_PRESENCE_WAIVERS:
            sid = self.target(name)
            generator.nodes[sid] = copy.deepcopy(generator.nodes[sid])
            for field in fields:
                generator.nodes[sid]["properties"][field]["responsePresenceWaiver"] = True
        relaxed = [(name, field, "ZodOptional") for name, _, _, _, fields in RESPONSE_OPTIONAL_FIELDS for field in fields]
        empty = [(name, field, "ZodNullable") for name, field in RESPONSE_EMPTY_OBJECTS]
        relaxed += empty
        relaxed += [(name, field, "ZodNullable") for name, _, _, _, fields in RESPONSE_NULLABLE_FIELDS for field in fields]
        for name, field, kind in relaxed:
            sid = self.target(name)
            generator.nodes[sid] = copy.deepcopy(generator.nodes[sid])
            entry = generator.nodes[sid]["properties"][field]
            generator.nodes[waiver(name, field)] = {"kind": kind, "inner": entry["schema"]}
            entry["schema"] = {"$ref": waiver(name, field)}
            if (name, field, kind) in empty:
                entry["emptyObjectAsNull"] = True
        for name, _, _, field, _, _ in RESPONSE_PATCH_FIELDS:
            sid = self.target(name)
            generator.nodes[sid] = copy.deepcopy(generator.nodes[sid])
            entry = generator.nodes[sid]["properties"][field]
            generator.nodes.update(patch_nodes(name, field, entry["schema"]))
            entry["schema"] = {"$ref": waiver(name, field)}
        for name, _, path, _, field, _, _ in self.optional_members():
            sid = self.member(name, path)
            generator.nodes[sid] = copy.deepcopy(generator.nodes[sid])
            entry = generator.nodes[sid]["properties"][field]
            generator.nodes[member_waiver(name, path, field)] = {"kind": "ZodOptional", "inner": entry["schema"]}
            entry["schema"] = {"$ref": member_waiver(name, path, field)}
        # Typed models validate against their versioned clone, so `parse` and
        # `build_validated` accept exactly what the clients accept.
        overridden = [name for name, _, _, _ in REQUEST_PROJECTIONS + RESPONSE_PRESENCE_WAIVERS]
        overridden += [name for _, responses in RESPONSE_OPEN_UNIONS for name in responses]
        overridden += [row[0] for row in RESPONSE_OPTIONAL_FIELDS + RESPONSE_EMPTY_OBJECTS]
        overridden += [root for name, responses, _, _, _ in RESPONSE_NULLABLE_FIELDS for root in (name, *responses)]
        overridden += [row[0] for row in RESPONSE_PATCH_FIELDS + RESPONSE_OPTIONAL_MEMBERS]
        nested = {self.member(name, path) for name, _, members in RESPONSE_OPTIONAL_MEMBERS for path, _, _ in members}
        for sid in [self.frozen[name] for name in overridden] + sorted(nested):
            if sid in generator.schema_overrides:
                raise ValueError("Schema override collision: " + sid)
            generator.schema_overrides[sid] = self.mapping[sid]
        self.additions = additions
        return additions

    def module_declarations(self, condition=lambda families: ""):
        return "".join(f"/// Current {source.config['title']} model contracts.\n"
                       + condition([source.config["family"]]) + f"pub mod {source.config['module']};\n"
                       for source in self.sources.values())

    def module_families(self):
        """Model family of each vendored module, which decides its `models-*` feature."""
        return {source.config["module"]: source.config["family"] for source in self.sources.values()}

    # -- ledgers ----------------------------------------------------------
    def existing_bindings(self, source):
        if "existing" in source.config:
            return {tuple(key.split(" ", 1)): value for key, value in source.config["existing"].items()}
        rows = json.loads((ROOT / "contracts/airs-operations.json").read_text())["operations"]
        return {(row["method"], row["path"]): row["nativeBindings"] for row in rows
                if row["source"] == source.config["file"]}

    def operations(self):
        import red_team_dataplane as helper
        result = {}
        for name, source in self.sources.items():
            existing = self.existing_bindings(source)
            rows = []
            for method, path, op, _ in source.ops:
                key, operation = method + " " + path, op.get("operationId")
                if key not in source.config["new"] and source.config.get("scope") == "adopted_only":
                    continue
                meta = source.meta.get(operation, {})
                row = {"operationId": operation, "method": method, "path": path,
                       "deprecated": bool(op.get("deprecated")),
                       "headerParameters": meta.get("headerParameters", [])}
                if key in source.config["new"]:
                    module, cls, member = source.config["new"][key]
                    path_rs = f"{source.config['client']}/{module}.rs"
                    file = ROOT / path_rs
                    body = helper.native_method(file.read_text(), cls, member) if file.is_file() else ""
                    wanted = [part for part, key in (("query", "requiredQuery"), ("body", "requestSchema"), ("response", "responseSchema"))
                              if (part == "query" and meta["queryKinds"]) or (part != "query" and meta[key])]
                    # A method that uses a pinned root must name its own operation,
                    # and every root it names must exist in the compiled graph.
                    bound = bool(body) and (not wanted or f'"{operation}"' in body)
                    for used, part in re.findall(r'_root!\(\s*"([^"]+)",\s*"(query|body|response)"', body):
                        if used + ":" + part not in {key.removeprefix(source.prefix) for key in source.roots}:
                            raise ValueError(f"{cls}.{member} names a root that was not compiled: {used}:{part}")
                    for used in re.findall(r'_root!\(\s*"([^"]+)"\s*\)', body):
                        if source.prefix + used not in source.roots:
                            raise ValueError(f"{cls}.{member} names a schema that was not compiled: {used}")
                    for used in re.findall(r'_query\(\s*"([^"]+)"', body):
                        if used not in source.meta or not source.meta[used]["queryKinds"]:
                            raise ValueError(f"{cls}.{member} validates a query the operation does not declare: {used}")
                    row.update(binding="vendor", nativeClass=cls, nativeMethod=member, source=path_rs,
                               implemented=bound, querySchema=meta["querySchema"] if meta["queryKinds"] else None,
                               requestSchema=meta["requestSchema"], requestContentType=meta["requestContentType"],
                               responseSchema=meta["responseSchema"], successStatus=meta["successStatus"],
                               schemaParts=wanted, liveAcceptance="unverified")
                elif (method, path) in existing:
                    row.update(binding="frozen", nativeBindings=existing[(method, path)], implemented=True,
                               liveAcceptance="unverified")
                else:
                    raise ValueError(f"Upstream operation has no reviewed disposition: {name} {key}")
                rows.append(row)
            result[name] = {"source": source.row["path"], "sourceSha256": source.row["sha256"],
                            "upstreamOperationCount": len(source.ops), "operationCount": len(rows),
                            "newOperations": sum(row["binding"] == "vendor" for row in rows),
                            "implemented": sum(row["implemented"] for row in rows), "operations": rows}
        return result

    def contracts(self):
        """Runtime query contracts for operations bound to vendor roots."""
        result = {}
        for source in self.sources.values():
            new = {op["operationId"] for method, path, op, _ in source.ops if method + " " + path in source.config["new"]}
            if not new:
                continue
            result[ROOT / source.config["contract"]] = {
                operation: {"queryKinds": meta["queryKinds"], "querySchema": meta["querySchema"]}
                for operation, meta in sorted({**source.meta, **source.query_only}.items())
                if (operation in new or operation in source.query_only) and meta["queryKinds"]}
        result[GATEWAY_SCOPE] = gateway_workspace_scope(self.sources["ai-gateway"])
        return result

    def ledger(self):
        operations = self.operations()
        return {
            "schemaVersion": 1,
            "pins": {name: {"repository": source.pin["repository"], "commit": source.pin["commit"],
                            "path": source.row["path"], "sha256": source.row["sha256"],
                            "apiVersion": source.config["version"], "rootPrefix": source.prefix,
                            "modelModule": "crates/scm-sdk/src/models/" + source.config["module"] + ".rs",
                            "compiledNodes": len(source.compiler.nodes), "namedSchemas": len(source.components)}
                     for name, source in self.sources.items()},
            "generator": {"tools/spec_adoption.py": sha(Path(__file__).read_bytes()),
                          "tools/vendor_openapi.py": sha((ROOT / "tools/vendor_openapi.py").read_bytes())},
            "frozenBaselineCommit": "4a80dbdb3dc14365e1c25d838ac0bd139485d48c",
            "operations": operations,
            "frozenClones": {"rootPrefix": CLONE_PREFIX, "roots": self.clone_roots, "nodes": self.mapping,
                             "requestProjections": [{"frozenRoot": name, "source": source, "upstreamSchema": upstream, "fields": list(fields)}
                                                    for name, source, upstream, fields in REQUEST_PROJECTIONS],
                             "responsePresenceWaivers": [{"frozenRoot": name, "source": source, "upstreamSchema": upstream, "fields": list(fields)}
                                                         for name, source, upstream, fields in RESPONSE_PRESENCE_WAIVERS],
                             "responseOptionalFields": [
                                 {"frozenRoot": name, "path": path, "sha256": digest, "fields": list(fields),
                                  "example": {"name": example, "value": self.examples[name]}}
                                 for name, path, digest, example, fields in RESPONSE_OPTIONAL_FIELDS],
                             "responseEmptyObjects": [{"frozenRoot": name, "field": field, "publishedExample": False}
                                                      for name, field in RESPONSE_EMPTY_OBJECTS],
                             "responseNullableFields": [
                                 {"frozenRoot": name, "responseRoots": list(responses), "source": source, "upstreamSchema": upstream,
                                  "fields": [{"field": field, "published": self.nullable_evidence(name, source, upstream, field),
                                              "observed": observed} for field, observed in fields.items()]}
                                 for name, responses, source, upstream, fields in RESPONSE_NULLABLE_FIELDS],
                             "responsePatchFields": [
                                 {"frozenRoot": name, "source": source, "upstreamSchema": upstream, "field": field,
                                  "declaredUpstream": False,
                                  "siblings": self.patch_evidence(name, source, upstream, field, siblings), "observed": observed}
                                 for name, source, upstream, field, siblings, observed in RESPONSE_PATCH_FIELDS],
                             "responseOptionalMembers": [
                                 {"frozenRoot": name, "source": source, "path": list(path), "upstreamSchema": upstream, "field": field,
                                  "declaration": disposition,
                                  "published": self.member_evidence(name, source, path, upstream, field, disposition), "observed": observed}
                                 for name, source, path, upstream, field, disposition, observed in self.optional_members()],
                             "responseOpenUnions": [{"frozenRoot": name, "responseRoots": list(responses)}
                                                    for name, responses in RESPONSE_OPEN_UNIONS],
                             "responseOpenEvents": [
                                 {"frozenRoot": name, "source": source, "upstreamSchema": upstream, "tag": tag,
                                  "known": [row["value"] for row in self.event_union(name, source, upstream, tag)["discriminatorMapping"]]}
                                 for name, source, upstream, tag in RESPONSE_OPEN_EVENTS]},
            "modelAdditions": getattr(self, "additions", None),
            "reviewedLowerings": {name: {
                "orderedOneOf": sorted(source.compiler.used_one_of),
                "replacements": sorted(source.compiler.used_replacements),
                "patchRequests": source.patch_requests,
                "unenforcedConstraints": sorted(source.compiler.unenforced, key=lambda row: (row["pointer"], row["keyword"])),
            } for name, source in self.sources.items()},
            "compatibility": {
                "historicalRoots": "Frozen roots, nodes and fixtures are byte-identical and keep 0.34.0 acceptance.",
                "requests": "Vendor request and query roots reject undeclared members and out-of-vocabulary values before authentication.",
                "responses": "Responses keep the shared tolerant policy: unknown fields and enum values are preserved; string formats, lengths and numeric bounds are not enforced on service data.",
                "liveAcceptance": "Not established by generated contracts or local fixtures.",
            },
        }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--require-complete", action="store_true")
    args = parser.parse_args()
    overlay = Overlay()
    if args.check:
        from generate_models import Generator
        for source in overlay.sources.values():
            source.model_source(Generator)
        graph = json.loads((ROOT / "crates/scm-sdk/src/validation/schema_graph.json").read_text())
        historical = copy.deepcopy(graph)
        for sid in set(overlay.nodes()) | set(overlay.mapping.values()) | set(overlay.clone_nodes):
            historical["nodes"].pop(sid, None)
        for sid in [sid for sid in historical["nodes"] if sid.startswith(CLONE_ID)]:
            historical["nodes"].pop(sid)
        for name in overlay.roots():
            historical["roots"].pop(name, None)
        if overlay.extend_graph(historical) != graph:
            raise ValueError("Adoption runtime graph differs")
        committed = json.loads(LEDGER.read_text())
        current = overlay.ledger()
        current["modelAdditions"] = committed["modelAdditions"]
        if committed != current:
            raise ValueError("Adoption ledger is stale; regenerate with tools/generate_models.py")
        for path, value in overlay.contracts().items():
            if json.loads(path.read_text()) != value:
                raise ValueError("Runtime query contract is stale: " + str(path.relative_to(ROOT)))
    scope = json.dumps(red_team_scope(), indent=2, ensure_ascii=False) + "\n"
    if args.check:
        if RED_TEAM_SCOPE.read_text() != scope:
            raise ValueError("Red Team workspace scope ledger is stale")
    else:
        RED_TEAM_SCOPE.write_text(scope)
    counts = {name: {"operations": row["operationCount"], "new": row["newOperations"], "implemented": row["implemented"]}
              for name, row in overlay.operations().items()}
    if args.require_complete and any(row["implemented"] != row["operations"] for row in counts.values()):
        raise ValueError("Adopted operations require implemented native methods: " + json.dumps(counts))
    print(json.dumps({"checked": args.check, "sources": counts}))


if __name__ == "__main__":
    main()
