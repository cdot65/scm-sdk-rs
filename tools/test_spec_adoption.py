import copy
import json
import pathlib
import subprocess
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import spec_adoption as adoption  # noqa: E402
import vendor_openapi as vo  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[1]


def spec(schemas):
    return {"components": {"schemas": schemas}}


class CompilerTests(unittest.TestCase):
    def compiler(self, schemas, **options):
        return vo.Compiler(spec(schemas), "s_test_", **options)

    def kind(self, compiler, sid):
        return compiler.nodes[sid]["kind"]

    def test_unfamiliar_keywords_formats_and_shapes_fail_closed(self):
        for schema in (
            {"type": "string", "contentEncoding": "base64"},
            {"type": "string", "format": "made-up"},
            {"type": "integer", "format": "uuid"},
            {"type": "object", "properties": {"a": {}}, "patternProperties": {}},
            {"type": "array"},
            {"enum": [1, 2]},
            {"not": {"type": "string"}},
            {"$ref": "#/components/schemas/A", "minLength": 1},
        ):
            with self.subTest(schema=schema), self.assertRaises(ValueError):
                self.compiler({"A": {"type": "string"}, "T": schema}).component("T")
        with self.assertRaises(ValueError):
            vo.Compiler(spec({}), "x_not_native_")
        with self.assertRaises(ValueError):
            self.compiler({"T": {"$ref": "#/components/schemas/Missing"}}).component("T")

    def test_nullable_keeps_the_named_schema_identity(self):
        schemas = {"Color": {"type": "string", "enum": ["red", "blue"]},
                   "T": {"type": "object", "required": ["a", "b"], "properties": {
                       "a": {"anyOf": [{"$ref": "#/components/schemas/Color"}, {"type": "null"}]},
                       "b": {"type": "string", "nullable": True},
                       "c": {"enum": ["x", None]}}}}
        compiler = self.compiler(schemas)
        node = compiler.nodes[compiler.component("T")]
        a = compiler.nodes[node["properties"]["a"]["schema"]["$ref"]]
        self.assertEqual(a, {"kind": "ZodNullable", "inner": {"$ref": compiler.ident("#/components/schemas/Color")}})
        self.assertEqual(self.kind(compiler, node["properties"]["b"]["schema"]["$ref"]), "ZodNullable")
        optional = compiler.nodes[node["properties"]["c"]["schema"]["$ref"]]
        self.assertEqual(optional["kind"], "ZodOptional")
        self.assertEqual(self.kind(compiler, optional["inner"]["$ref"]), "ZodNullable")

    def test_nullish_policy_applies_to_optional_members_only(self):
        schemas = {"T": {"type": "object", "required": ["a"], "properties": {
            "a": {"type": "string"}, "b": {"type": "string"}, "c": {"type": "string", "nullable": True}}}}
        compiler = self.compiler(schemas, nullish_optional=True)
        node = compiler.nodes[compiler.component("T")]

        def chain(sid):
            kinds = []
            while compiler.nodes[sid]["kind"] in ("ZodOptional", "ZodNullable"):
                kinds.append(compiler.nodes[sid]["kind"])
                sid = compiler.nodes[sid]["inner"]["$ref"]
            return kinds
        self.assertEqual(chain(node["properties"]["a"]["schema"]["$ref"]), [])
        self.assertEqual(chain(node["properties"]["b"]["schema"]["$ref"]), ["ZodOptional", "ZodNullable"])
        self.assertEqual(chain(node["properties"]["c"]["schema"]["$ref"]), ["ZodOptional", "ZodNullable"])

    def test_bounds_are_request_only_and_reviewed_patterns_are_enforced(self):
        schemas = {"T": {"type": "object", "properties": {
            "n": {"type": "integer", "minimum": 1, "maximum": 9, "format": "int32"},
            "s": {"type": "string", "minLength": 1, "maxLength": 4, "pattern": "^[a-zA-Z0-9_-]+$"},
            "p": {"type": "string", "pattern": "^[a-f0-9]{64}$"},
            "u": {"type": "array", "items": {"type": "string"}, "uniqueItems": True}}}}
        compiler = self.compiler(schemas)
        node = compiler.nodes[compiler.component("T")]

        def inner(name):
            return compiler.nodes[compiler.nodes[node["properties"][name]["schema"]["$ref"]]["inner"]["$ref"]]
        self.assertEqual([check.get("requestOnly") for check in inner("n")["checks"]], [None, True, True])
        self.assertEqual([check["kind"] for check in inner("s")["checks"]], ["min", "max", "regex"])
        self.assertTrue(all(check.get("requestOnly") for check in inner("s")["checks"][:2]))
        self.assertEqual(inner("p")["checks"], [])
        self.assertEqual(sorted((row["keyword"], row["value"]) for row in compiler.unenforced),
                         [("pattern", "^[a-f0-9]{64}$"), ("uniqueItems", True)])

    def test_one_of_needs_proof_of_exclusivity_or_a_review(self):
        tagged = {"oneOf": [
            {"type": "object", "required": ["type"], "properties": {"type": {"type": "string", "enum": ["a"]}}},
            {"type": "object", "required": ["type"], "properties": {"type": {"const": "b"}}}]}
        by_type = {"oneOf": [{"type": "string"}, {"type": "array", "items": {}}, {"type": "object", "additionalProperties": True}]}
        ambiguous = {"oneOf": [
            {"type": "object", "properties": {"a": {"type": "string"}}},
            {"type": "object", "properties": {"b": {"type": "string"}}}]}
        for schema in (tagged, by_type):
            compiler = self.compiler({"T": schema})
            self.assertEqual(self.kind(compiler, compiler.component("T")), "ZodUnion")
            compiler.verify()
        with self.assertRaises(ValueError):
            self.compiler({"T": ambiguous}).component("T")
        reviewed = self.compiler({"T": ambiguous}, ordered_one_of=["#/components/schemas/T"])
        reviewed.component("T")
        reviewed.verify()
        unused = self.compiler({"T": tagged}, ordered_one_of=["#/components/schemas/T"])
        unused.component("T")
        with self.assertRaises(ValueError):
            unused.verify()

    def test_discriminated_unions_require_literal_tags_and_complete_mappings(self):
        def schemas(tag_b="b", mapping=("a", "b")):
            return {"A": {"type": "object", "required": ["type"], "properties": {"type": {"const": "a"}}},
                    "B": {"type": "object", "required": ["type"], "properties": {"type": {"const": tag_b}}},
                    "T": {"oneOf": [{"$ref": "#/components/schemas/A"}, {"$ref": "#/components/schemas/B"}],
                          "discriminator": {"propertyName": "type", "mapping": {
                              name: "#/components/schemas/" + name.upper() for name in mapping}}}}
        compiler = self.compiler(schemas())
        node = compiler.nodes[compiler.component("T")]
        self.assertEqual(node["kind"], "ZodDiscriminatedUnion")
        self.assertTrue(node["preserveUnknownResponse"])
        for broken in (schemas(tag_b="c"), schemas(mapping=("a",))):
            with self.assertRaises(ValueError):
                self.compiler(broken).component("T")
        bare = schemas()
        del bare["T"]["discriminator"]["mapping"]
        with self.assertRaises(ValueError):
            self.compiler(bare).component("T")

    def test_inheritance_is_flattened_and_self_inheritance_is_refused(self):
        schemas = {"Base": {"type": "object", "required": ["id"], "properties": {"id": {"type": "string"}}},
                   "Child": {"allOf": [{"$ref": "#/components/schemas/Base"},
                                       {"type": "object", "required": ["name"], "properties": {"name": {"type": "string"}}}]},
                   "Loop": {"oneOf": [{"$ref": "#/components/schemas/Leaf"}]},
                   "Leaf": {"allOf": [{"$ref": "#/components/schemas/Loop"}, {"type": "object", "properties": {}}]}}
        compiler = self.compiler(schemas)
        child = compiler.nodes[compiler.component("Child")]
        self.assertEqual(sorted(child["properties"]), ["id", "name"])
        self.assertTrue(all(compiler.nodes[entry["schema"]["$ref"]]["kind"] == "ZodString"
                            for entry in child["properties"].values()))
        with self.assertRaises(ValueError):
            self.compiler(schemas).component("Leaf")

    def test_recursion_is_lazy_and_at_least_one_of_keeps_members_optional(self):
        schemas = {"Tree": {"type": "object", "properties": {
            "children": {"type": "array", "items": {"$ref": "#/components/schemas/Tree"}}}},
            "Update": {"type": "object", "anyOf": [{"required": ["a"]}, {"required": ["b"]}],
                       "properties": {"a": {"type": "string"}, "b": {"type": "string"}}}}
        compiler = self.compiler(schemas)
        tree = compiler.component("Tree")
        compiler.component("Update")
        compiler.verify()
        lazies = [node for node in compiler.nodes.values() if node["kind"] == "ZodLazy"]
        self.assertEqual(lazies, [{"kind": "ZodLazy", "target": {"$ref": tree}}])
        update = compiler.nodes[compiler.ident("#/components/schemas/Update")]
        self.assertTrue(all(compiler.nodes[entry["schema"]["$ref"]]["kind"] == "ZodOptional"
                            for entry in update["properties"].values()))
        self.assertEqual([row["keyword"] for row in compiler.unenforced], ["anyOfRequired"])

    def test_replacements_are_pinned_to_the_upstream_text_they_replace(self):
        upstream = {"type": "object", "properties": {"present": {"type": "boolean"}}}
        replacement = {"type": "string"}
        pointer = "#/components/schemas/T"
        compiler = self.compiler({"T": upstream}, replacements={pointer: (vo.digest(upstream), replacement)})
        self.assertEqual(self.kind(compiler, compiler.component("T")), "ZodString")
        compiler.verify()
        changed = dict(upstream, description="changed upstream")
        with self.assertRaises(ValueError):
            self.compiler({"T": changed}, replacements={pointer: (vo.digest(upstream), replacement)}).component("T")
        unused = self.compiler({"T": upstream}, replacements={"#/components/schemas/Other": (vo.digest(upstream), replacement)})
        unused.component("T")
        with self.assertRaises(ValueError):
            unused.verify()

    def test_presence_waivers_stay_required_for_requests(self):
        schemas = {"T": {"type": "object", "required": ["a", "b"],
                         "properties": {"a": {"type": "string"}, "b": {"type": "string"}}}}
        compiler = self.compiler(schemas, presence_waivers=[("#/components/schemas/T", "a")])
        node = compiler.nodes[compiler.component("T")]
        waived = compiler.nodes[node["properties"]["a"]["schema"]["$ref"]]
        self.assertEqual((waived["kind"], waived["responseOnly"]), ("ZodOptional", True))
        self.assertEqual(self.kind(compiler, node["properties"]["b"]["schema"]["$ref"]), "ZodString")
        compiler.verify()

    def test_operations_compile_strict_queries_bodies_and_single_success_shapes(self):
        document = spec({"Body": {"type": "object", "required": ["name"], "properties": {"name": {"type": "string"}}}})
        operation = {"operationId": "createThing", "parameters": [
            {"name": "limit", "in": "query", "schema": {"type": "integer", "minimum": 1}},
            {"name": "tags", "in": "query", "required": True, "schema": {"type": "array", "items": {"type": "string"}}},
            {"name": "id", "in": "path", "required": True, "schema": {"type": "string"}},
            {"name": "x-scope", "in": "header", "schema": {"type": "string"}}],
            "requestBody": {"content": {"application/merge-patch+json": {"schema": {"$ref": "#/components/schemas/Body"}}}},
            "responses": {"201": {"content": {"application/json": {"schema": {"$ref": "#/components/schemas/Body"}}}},
                          "400": {"description": "bad"}}}
        compiler = vo.Compiler(document, "s_test_")
        roots, meta = vo.compile_operation(compiler, document, "vendor:test:", "POST", "/things/{id}", operation)
        self.assertEqual(sorted(roots), ["vendor:test:createThing:body", "vendor:test:createThing:query",
                                         "vendor:test:createThing:response"])
        query = compiler.nodes[roots["vendor:test:createThing:query"]]
        self.assertEqual(query["unknownFields"], "strict")
        self.assertEqual(meta["queryKinds"], {"limit": "integer", "tags": "array:string"})
        self.assertEqual((meta["successStatus"], meta["requestContentType"], meta["requiredQuery"]),
                         (201, "application/merge-patch+json", ["tags"]))
        self.assertEqual(meta["headerParameters"], [{"name": "x-scope", "required": False}])
        ambiguous = copy.deepcopy(operation)
        ambiguous["operationId"] = "other"
        ambiguous["responses"]["200"] = {"content": {"application/json": {"schema": {"type": "string"}}}}
        with self.assertRaises(ValueError):
            vo.compile_operation(compiler, document, "vendor:test:", "POST", "/things/{id}", ambiguous)


class AdoptionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.overlay = adoption.Overlay()
        cls.graph = json.loads((ROOT / "crates/scm-sdk/src/validation/schema_graph.json").read_text())

    def test_pins_reject_changed_bytes_and_unauthorized_unlicensed_sources(self):
        config = adoption.SOURCES["model-security-dp"]
        original = adoption.vo.sha
        try:
            adoption.sha = lambda data: "0" * 64
            with self.assertRaises(ValueError):
                adoption.pinned(config)
        finally:
            adoption.sha = original
        gateway = json.loads((ROOT / adoption.GW / "source.json").read_text())
        self.assertIsNone(gateway["license"])
        self.assertEqual(gateway["authorization"]["date"], "2026-12-12")
        pan = json.loads((ROOT / adoption.PAN / "source.json").read_text())
        self.assertEqual((pan["license"], pan["commit"]), ("MIT", adoption.PAN_COMMIT))
        self.assertEqual(len(pan["files"]), 7)

    def test_every_source_matches_its_reviewed_operation_counts(self):
        counts = {name: (len(source.ops), len(source.config["new"])) for name, source in self.overlay.sources.items()}
        self.assertEqual(counts, {"model-security-dp": (27, 9), "model-security-mgmt": (35, 12),
                                  "dlp-v2": (52, 32), "dlp-v1": (5, 5), "ai-gateway": (207, 12)})
        ledger = self.overlay.operations()
        self.assertEqual(sum(row["newOperations"] for row in ledger.values()), 70)
        for row in ledger.values():
            self.assertEqual(row["implemented"], row["operationCount"])
        with self.assertRaises(ValueError):
            adoption.Source("dlp-v1", dict(adoption.SOURCES["dlp-v1"], operations=6))

    def test_historical_graph_nodes_and_roots_are_untouched(self):
        historical = copy.deepcopy(self.graph)
        added = set(self.overlay.nodes()) | set(self.overlay.mapping.values()) | set(self.overlay.clone_nodes)
        added |= {sid for sid in historical["nodes"] if sid.startswith(adoption.CLONE_ID)}
        for sid in added:
            historical["nodes"].pop(sid)
        for name in self.overlay.roots():
            historical["roots"].pop(name)
        self.assertEqual(self.overlay.extend_graph(historical), self.graph)
        self.assertFalse(any(name.startswith(("vendor:model-security", "vendor:dlp", "vendor:ai-gateway", "adopted:"))
                             for name in historical["roots"]))
        frozen = self.overlay.baseline
        for name in ("ModelSecurityRuleResponseSchema", "CustomRuleCreateRequestSchema", "DetectionRuleSchema"):
            sid = self.overlay.frozen[name]
            self.assertEqual(self.graph["roots"][name], sid)
            self.assertEqual(self.graph["nodes"][sid]["kind"], frozen[sid]["kind"])

    def test_rule_response_waiver_is_response_only_on_the_clone(self):
        clone = self.graph["nodes"][self.graph["roots"]["adopted:2026-12:ModelSecurityRuleResponseSchema"]]
        frozen = self.graph["nodes"][self.graph["roots"]["ModelSecurityRuleResponseSchema"]]
        for field in ("editable_fields", "constant_values", "default_values"):
            waived = self.graph["nodes"][clone["properties"][field]["schema"]["$ref"]]
            self.assertEqual((waived["kind"], waived["responseOnly"]), ("ZodOptional", True))
            self.assertEqual(waived["inner"], frozen["properties"][field]["schema"])
        self.assertEqual(clone["properties"]["name"], frozen["properties"]["name"])
        # The waiver is justified only while upstream no longer requires the fields.
        current = self.overlay.sources["model-security-mgmt"].spec["components"]["schemas"]["ModelSecurityRuleResponseSchema"]
        self.assertFalse({"editable_fields", "constant_values", "default_values"} & set(current["required"]))

    def test_scan_result_tolerance_is_response_only_and_justified_by_the_published_example(self):
        nodes, roots = self.graph["nodes"], self.graph["roots"]
        clone, frozen = nodes[roots["adopted:2026-12:ScanResponseSchema"]], nodes[roots["ScanResponseSchema"]]
        changed = {field for field in frozen["properties"] if nodes[clone["properties"][field]["schema"]["$ref"]].get("responseOnly")}
        self.assertEqual(changed, {"timeout", "error", "errors"})
        for field in changed:
            wrapper = nodes[clone["properties"][field]["schema"]["$ref"]]
            self.assertEqual((wrapper["kind"], wrapper["inner"]), ("ZodOptional", frozen["properties"][field]["schema"]))
        for field in set(frozen["properties"]) - changed:
            self.assertEqual(clone["properties"][field], frozen["properties"][field])
        result = nodes[nodes[roots["adopted:2026-12:ScanIdResultSchema"]]["properties"]["result"]["schema"]["$ref"]]
        self.assertEqual((result["kind"], result["responseOnly"], result["emptyObjectAsNull"]), ("ZodNullable", True, True))
        self.assertEqual([sid for sid, node in nodes.items() if "emptyObjectAsNull" in node],
                         [adoption.waiver("ScanIdResultSchema", "result")])
        name, path, digest, example, fields = adoption.RESPONSE_OPTIONAL_FIELDS[0]
        for wrong in ((name, path, "0" * 64, example, fields), (name, path, digest, example, (*fields, "action")),
                      (name, path, digest, example, fields[:2])):
            with self.assertRaises(ValueError):
                self.overlay.published_example(*wrong)
        text = (ROOT / "crates/scm-sdk/src/airs/scan/scanner.rs").read_text()
        self.assertEqual((text.count('"adopted:2026-12:ScanResponseSchema"'), text.count('"adopted:2026-12:ScanIdResultSchema[]"')), (2, 1))

    def test_agentguard_nulls_are_response_only_and_justified_by_the_sibling_schema(self):
        nodes, roots = self.graph["nodes"], self.graph["roots"]
        clone, frozen = nodes[roots["adopted:2026-12:AgentGuardScanSchema"]], nodes[roots["AgentGuardScanSchema"]]
        ((name, responses, source, upstream, fields),) = adoption.RESPONSE_NULLABLE_FIELDS
        self.assertEqual((name, responses, set(fields)), ("AgentGuardScanSchema", ("AgentGuardScanListSchema",), {"fingerprint", "artifact_type"}))
        for field, entry in frozen["properties"].items():
            if field not in fields:
                self.assertEqual(clone["properties"][field], entry)
                continue
            self.assertEqual((entry["inputPresence"], entry["inputNull"]), ("rejects", "rejects"))
            self.assertEqual((clone["properties"][field]["inputPresence"], clone["properties"][field]["inputNull"]), ("rejects", "accepts"))
            self.assertEqual(nodes[clone["properties"][field]["schema"]["$ref"]],
                             {"kind": "ZodNullable", "responseOnly": True, "inner": entry["schema"]})
        # The sibling schema requires the identity and state of a scan, and says nothing of the batch fields.
        published = self.overlay.sources[source].spec["components"]["schemas"][upstream]
        self.assertLessEqual({"uuid", "tsg_id", "created_at", "updated_at", "name", "status"}, set(published["required"]))
        for field in ("uuid", "tsg_id", "created_at", "updated_at", "name", "status", "is_batch", "child_scan_uuids"):
            with self.assertRaises(ValueError):
                self.overlay.nullable_evidence(name, source, upstream, field)
        # Already nullable in the frozen contract: nothing to waive.
        with self.assertRaises(ValueError):
            self.overlay.nullable_evidence(name, source, upstream, "eval_outcome")
        text = (ROOT / "crates/scm-sdk/src/airs/agentguard/client.rs").read_text()
        self.assertEqual((text.count('"adopted:2026-12:AgentGuardScanListSchema"'), text.count('"AgentGuardScanListSchema"')), (1, 0))

    def test_integration_workspaces_patch_is_response_only_and_justified_by_the_siblings(self):
        nodes, roots = self.graph["nodes"], self.graph["roots"]
        ((name, source, upstream, field, siblings, _),) = adoption.RESPONSE_PATCH_FIELDS
        self.assertEqual((name, field), ("GatewayIntegrationWorkspacesResponseSchema", "global_workspace_access"))
        clone, frozen = nodes[roots["adopted:2026-12:" + name]], nodes[roots[name]]
        for other, entry in frozen["properties"].items():
            if other != field:
                self.assertEqual(clone["properties"][other], entry)
        self.assertEqual((frozen["properties"][field]["inputPresence"], frozen["properties"][field]["inputNull"]), ("rejects", "rejects"))
        relaxed = clone["properties"][field]
        self.assertEqual((relaxed["inputPresence"], relaxed["inputNull"]), ("accepts", "accepts"))
        optional = nodes[relaxed["schema"]["$ref"]]
        self.assertEqual((optional["kind"], optional["responseOnly"]), ("ZodOptional", True))
        self.assertEqual(nodes[optional["inner"]["$ref"]],
                         {"kind": "ZodNullable", "inner": frozen["properties"][field]["schema"], "responseOnly": True})
        self.assertEqual(len(self.overlay.patch_evidence(name, source, upstream, field, siblings)), 3)
        for wrong in ((name, source, "McpIntegrationWorkspacesListResponse", field, siblings),  # declares the field
                      (name, source, upstream, field, ()),
                      (name, source, upstream, field, (("BulkUpdateWorkspacesRequest", field),)),  # not nullable
                      (name, source, upstream, "total", siblings)):  # already optional
            with self.assertRaises(ValueError):
                self.overlay.patch_evidence(*wrong)
        text = (ROOT / "crates/scm-sdk/src/airs/gateway/integrations.rs").read_text()
        self.assertEqual((text.count(f'"adopted:2026-12:{name}"'), text.count(f'"{name}"')), (1, 0))

    def test_event_union_clone_dispatches_by_tag_and_stays_closed_in_the_frozen_contract(self):
        nodes, roots = self.graph["nodes"], self.graph["roots"]
        ((name, source, upstream, tag),) = adoption.RESPONSE_OPEN_EVENTS
        clone, frozen = (nodes[nodes[roots[root]]["target"]["$ref"]] for root in ("adopted:2026-12:" + name, name))
        self.assertEqual((frozen["kind"], clone["kind"]), ("ZodUnion", "ZodDiscriminatedUnion"))
        self.assertNotIn("preserveUnknownResponse", frozen)
        self.assertTrue(clone["preserveUnknownResponse"])
        # The same variants, untouched and in the same order.
        self.assertEqual(clone["variants"], frozen["variants"])
        self.assertEqual([row["schema"] for row in clone["discriminatorMapping"]], frozen["variants"])
        known = [row["value"] for row in clone["discriminatorMapping"]]
        self.assertEqual((len(known), len(set(known))), (32, 32))
        # Every event that ends an answer is a known one.
        self.assertLessEqual({"response.completed", "response.failed", "response.incomplete"}, set(known))
        for wrong in ((name, source, upstream, "item_id"), (name, source, "Response", tag),
                      ("GatewayGuardrailDetailSchema", source, upstream, tag)):
            with self.assertRaises((ValueError, KeyError)):
                self.overlay.event_union(*wrong)
        text = (ROOT / "crates/scm-sdk/src/airs/gateway/runtime.rs").read_text()
        self.assertEqual((text.count(f'"adopted:2026-12:{name}"'), text.count(f'"{name}"')), (1, 0))

    def test_guardrail_members_are_response_only_and_follow_the_pinned_declarations(self):
        nodes, roots = self.graph["nodes"], self.graph["roots"]
        ((name, source, members),) = adoption.RESPONSE_OPTIONAL_MEMBERS
        self.assertEqual(name, "GatewayGuardrailDetailSchema")
        clone, frozen = nodes[roots["adopted:2026-12:" + name]], nodes[roots[name]]
        for field, entry in frozen["properties"].items():
            expected = dict(entry, schema=clone["properties"][field]["schema"]) if field in ("actions", "checks") else entry
            self.assertEqual(clone["properties"][field], expected)
        checks = [nodes[node["properties"]["checks"]["schema"]["$ref"]]["element"]["$ref"] for node in (clone, frozen)]
        actions = [node["properties"]["actions"]["schema"]["$ref"] for node in (clone, frozen)]
        for (current, original), relaxed in ((actions, {"async", "sequential", "deny"}), (checks, {"is_enabled"})):
            current, original = nodes[current], nodes[original]
            self.assertEqual({field for field in original["properties"] if current["properties"][field] != original["properties"][field]}, relaxed)
            for field in relaxed:
                entry, before = current["properties"][field], original["properties"][field]
                self.assertEqual((before["inputPresence"], entry["inputPresence"], entry["inputNull"]), ("rejects", "accepts", "rejects"))
                self.assertEqual(nodes[entry["schema"]["$ref"]],
                                 {"kind": "ZodOptional", "responseOnly": True, "inner": before["schema"]})
        rows = list(self.overlay.optional_members())
        self.assertEqual({row[4]: row[5] for row in rows},
                         {"async": "required", "sequential": "undeclared", "deny": "required", "is_enabled": "optional"})
        for _, _, path, upstream, field, disposition, _ in rows:
            self.overlay.member_evidence(name, source, path, upstream, field, disposition)
            for wrong in {"required", "undeclared", "optional"} - {disposition}:
                with self.assertRaises(ValueError):
                    self.overlay.member_evidence(name, source, path, upstream, field, wrong)
        with self.assertRaises(ValueError):  # already optional in the frozen contract
            self.overlay.member_evidence(name, source, ("checks", "[]"), "GuardrailCheck", "name", "optional")
        with self.assertRaises(ValueError):
            self.overlay.member(name, ("checks",))
        text = (ROOT / "crates/scm-sdk/src/airs/gateway/guardrails.rs").read_text()
        self.assertEqual((text.count(f'"adopted:2026-12:{name}"'), text.count(f'"{name}"')), (1, 0))

    def test_open_union_clone_serves_responses_while_requests_stay_closed(self):
        union = self.graph["nodes"][self.graph["roots"]["adopted:2026-12:DetectionRuleSchema"]]
        self.assertTrue(union["preserveUnknownResponse"])
        self.assertNotIn("preserveUnknownResponse", self.graph["nodes"][self.graph["roots"]["DetectionRuleSchema"]])
        text = (ROOT / "crates/scm-sdk/src/dlp/data_profiles.rs").read_text()
        self.assertEqual(text.count('"adopted:2026-12:DataProfileResponseSchema"'), 4)
        self.assertEqual(text.count('"AdvancedDataProfileRequestSchema"'), 2)
        self.assertEqual(text.count('"DataProfilePatchRequestSchema"'), 1)

    def test_cloned_refinement_keeps_its_reviewed_semantic_binding(self):
        self.assertEqual(adoption.semantic_aliases(), {"s_adopt2612_s006366": "s006366"})
        semantics = json.loads((ROOT / "crates/scm-sdk/src/validation/semantics.json").read_text())
        self.assertEqual(semantics["s_adopt2612_s006366"], semantics["s006366"])
        self.assertEqual(semantics["s006366"], {"binding": "nonempty_object"})

    def test_red_team_documents_add_only_the_reviewed_workspace_scope(self):
        scope = adoption.red_team_scope()
        self.assertEqual(scope["counts"], {"operations": 94, "scopedOperations": 88,
                                           "scopedNativeMethods": 88, "plainNativeMethods": 20})
        self.assertEqual({plane: (row["operationCount"], row["scopedOperations"]) for plane, row in scope["planes"].items()},
                         {"data": (47, 43), "management": (42, 40), "broker": (5, 5)})
        self.assertEqual(json.loads(adoption.RED_TEAM_SCOPE.read_text()), scope)
        original = adoption.RED_TEAM_RESIDUAL
        try:
            adoption.RED_TEAM_RESIDUAL = {}
            with self.assertRaises(ValueError):
                adoption.red_team_scope()
        finally:
            adoption.RED_TEAM_RESIDUAL = original

    def test_gateway_workspace_scope_lists_bound_control_plane_routes(self):
        scope = adoption.gateway_workspace_scope(self.overlay.sources["ai-gateway"])
        self.assertEqual(scope["officialOperationsDeclaring"], {"admin": 2, "admin-in-path": 1, "control": 80})
        self.assertEqual((scope["boundRoutes"], scope["boundRoutesDeclaring"]), (43, 43))
        self.assertEqual(json.loads(adoption.GATEWAY_SCOPE.read_text()), scope)

    def test_reviewed_lowerings_are_recorded(self):
        ledger = json.loads(adoption.LEDGER.read_text())["reviewedLowerings"]
        self.assertEqual(len(ledger["model-security-mgmt"]["orderedOneOf"]), 6)
        self.assertEqual(len(ledger["dlp-v2"]["replacements"]), 6)
        self.assertEqual(sorted(ledger["dlp-v2"]["patchRequests"]), ["DocumentTypePatchRequest", "EndpointPolicyPatchRequest"])
        self.assertFalse(ledger["ai-gateway"]["orderedOneOf"])
        self.assertIn("anyOfRequired", {row["keyword"] for row in ledger["ai-gateway"]["unenforcedConstraints"]})

    def test_committed_ledgers_fixtures_and_graph_are_current(self):
        subprocess.run([sys.executable, "tools/spec_adoption.py", "--check", "--require-complete"],
                       cwd=ROOT, check=True, capture_output=True)
        subprocess.run(["node", "tools/spec-adoption-fixtures.mjs", "--check"], cwd=ROOT, check=True, capture_output=True)
        corpus = json.loads((ROOT / adoption.ADOPTION / "wire-fixtures.json").read_text())
        self.assertEqual(len({case["operationId"] for case in corpus["cases"]}), 70)
        self.assertEqual(corpus["sourceSha256"], {name: source.row["sha256"] for name, source in self.overlay.sources.items()})


if __name__ == "__main__":
    unittest.main()
