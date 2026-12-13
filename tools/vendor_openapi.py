#!/usr/bin/env python3
"""Lower reviewed vendor OpenAPI schemas to the native validation graph.

This generalizes the Red Team dataplane compiler (tools/red_team_dataplane.py)
for the sources adopted by tools/spec_adoption.py. It accepts OpenAPI 3.0 and
3.1 schema vocabulary that those pinned sources actually use. An unfamiliar
keyword, format or shape fails compilation; nothing is silently ignored.
Constraints the native validator does not enforce are recorded per pointer so
the adoption ledger can state them.
"""
import copy
import hashlib
import json
import subprocess

METHODS = ("get", "post", "put", "patch", "delete")
ANNOTATIONS = {"title", "description", "example", "examples", "default", "readOnly", "writeOnly",
               "deprecated", "externalDocs", "xml"}
# Recorded, not enforced before a request: the service remains the authority.
UNENFORCED = {"pattern", "uniqueItems", "maxProperties", "minProperties"}
FORMATS = {"uuid": "uuid", "date-time": "rfc3339", "date": "date", "duration": "duration"}
# Numeric width hints add nothing to the JSON number contract.
WIDTH_FORMATS = {"int32", "int64", "double", "float"}
# Reviewed string formats with no native check; recorded as unenforced.
OPAQUE_FORMATS = {"binary", "byte", "uri", "url", "email", "password", "hostname", "ipv4", "ipv6"}
# Patterns with a reviewed implementation in validation.rs's regex registry.
NATIVE_REGEX = {r"^[a-zA-Z0-9_-]+$"}
OBJECT_KEYS = {"properties", "required", "additionalProperties", "propertyNames"}
ARRAY_KEYS = {"items", "minItems", "maxItems"}
STRING_KEYS = {"format", "minLength", "maxLength"}
NUMBER_KEYS = {"minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum", "multipleOf", "format"}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def digest(value):
    return sha(canonical(value).encode())


def read_yaml(root, path):
    """Parse with the single reviewed YAML parser version; never a system parser."""
    script = ("const fs=require('fs'),y=require('./tools/node_modules/js-yaml');"
              "if(require('./tools/node_modules/js-yaml/package.json').version!=='4.3.2')throw Error('Unreviewed parser');"
              "process.stdout.write(JSON.stringify(y.load(fs.readFileSync(process.argv[1],'utf8'))));")
    return json.loads(subprocess.check_output(["node", "-e", script, str(path)], cwd=root, text=True))


def operations(spec):
    """Every (METHOD, path, operation, path-level parameters) in document order."""
    result = []
    for path, item in spec["paths"].items():
        for method in METHODS:
            if method in item:
                result.append((method.upper(), path, item[method], item.get("parameters", [])))
        if set(item) - set(METHODS) - {"parameters", "summary", "description", "servers"}:
            raise ValueError("Unsupported path item member at " + path)
    return result


def meaningful(schema):
    return {key for key in schema if key not in ANNOTATIONS and not key.startswith("x-")}


class Compiler:
    """Compile one pinned document into namespaced graph nodes.

    `replacements` maps a schema pointer to (sha256 of the upstream schema,
    reviewed replacement). The digest makes a replacement fail closed when the
    upstream text it stands in for changes. `ordered_one_of` lists the oneOf
    pointers reviewed as safe to try in order without a discriminator.
    `presence_waivers` lists (pointer, field) pairs that remain required for
    requests while a response may omit them.
    """

    def __init__(self, spec, prefix, *, nullish_optional=False, replacements=None,
                 ordered_one_of=(), presence_waivers=()):
        if not prefix.startswith("s"):
            raise ValueError("Schema identities must share the native 's' namespace")
        self.spec, self.prefix, self.nullish = spec, prefix, nullish_optional
        self.replacements = dict(replacements or {})
        self.ordered_one_of = set(ordered_one_of)
        self.waivers = set(presence_waivers)
        self.nodes, self.inputs, self.active = {}, {}, []
        self.unenforced = []
        self.used_replacements, self.used_one_of, self.used_waivers = set(), set(), set()

    # -- identities -------------------------------------------------------
    def ident(self, pointer):
        return self.prefix + sha(pointer.encode())[:24]

    def node(self, pointer, value):
        sid = self.ident(pointer)
        if sid in self.nodes and self.nodes[sid] != value:
            raise ValueError("Schema pointer collision: " + pointer)
        self.nodes[sid] = value
        return sid

    def resolve(self, ref):
        if not ref.startswith("#/components/schemas/"):
            raise ValueError("Only local component schema references are supported: " + ref)
        name = ref.removeprefix("#/components/schemas/")
        if name not in self.spec["components"]["schemas"]:
            raise ValueError("Dangling schema reference: " + ref)
        return self.spec["components"]["schemas"][name]

    def component(self, name):
        pointer = "#/components/schemas/" + name
        return self.compile(self.resolve(pointer), pointer)

    def record(self, pointer, keyword, value):
        row = {"pointer": pointer, "keyword": keyword, "value": value}
        if row not in self.unenforced:
            self.unenforced.append(row)

    # -- compilation ------------------------------------------------------
    def compile(self, schema, pointer):
        if pointer in self.replacements:
            expected, replacement = self.replacements[pointer]
            if digest(schema) != expected:
                raise ValueError("Upstream schema changed under a reviewed replacement: " + pointer)
            self.used_replacements.add(pointer)
            schema = replacement
        if pointer in self.inputs and self.inputs[pointer] != schema:
            raise ValueError("Schema pointer reused with different input: " + pointer)
        self.inputs[pointer] = copy.deepcopy(schema)
        if self.ident(pointer) in self.nodes:
            return self.ident(pointer)
        if pointer in self.active:
            raise ValueError("Unguarded schema recursion at " + pointer)
        self.active.append(pointer)
        try:
            return self._compile(schema, pointer)
        finally:
            self.active.pop()

    def _compile(self, s, pointer):
        if not isinstance(s, dict):
            raise ValueError(f"Unsupported schema shape at {pointer}: {s!r}")
        if s.get("nullable") is True:
            inner = self.compile({k: v for k, v in s.items() if k != "nullable"}, pointer + "/nonnull")
            return self.node(pointer, {"kind": "ZodNullable", "inner": {"$ref": inner}})
        s = {k: v for k, v in s.items() if k != "nullable"}
        keys = meaningful(s)
        if "$ref" in s:
            if keys - {"$ref"}:
                raise ValueError("Unimplemented reference siblings at " + pointer)
            ref = s["$ref"]
            target = self.resolve(ref)
            if ref in self.active:
                # A component that reaches itself is entered lazily at this site.
                return self.node(pointer + "/lazy", {"kind": "ZodLazy", "target": {"$ref": self.ident(ref)}})
            return self.compile(target, ref)
        if "allOf" in s:
            return self._object(self._merge_all_of(s, pointer, [pointer]), pointer)
        if "const" in s:
            if keys - {"const", "type"}:
                raise ValueError("Unimplemented const siblings at " + pointer)
            return self.node(pointer, {"kind": "ZodLiteral", "value": s["const"]})
        if "enum" in s:
            if keys - {"enum", "type"}:
                raise ValueError("Unimplemented enum siblings at " + pointer)
            values = [value for value in s["enum"] if value is not None]
            if not values or not all(isinstance(value, str) for value in values):
                raise ValueError("Non-string enum needs an explicit replacement at " + pointer)
            enum = {"kind": "ZodEnum", "values": list(dict.fromkeys(values))}
            if None not in s["enum"]:
                return self.node(pointer, enum)
            inner = self.node(pointer + "/vocabulary", enum)
            return self.node(pointer, {"kind": "ZodNullable", "inner": {"$ref": inner}})
        if "properties" in s and all(set(branch) == {"required"} for branch in s.get("anyOf", [{}])):
            # `anyOf: [{required: [a]}, {required: [b]}]` on an object means "at
            # least one of". The members stay optional; the rule is recorded.
            self.record(pointer, "anyOfRequired", [branch["required"] for branch in s["anyOf"]])
            s = {key: value for key, value in s.items() if key != "anyOf"}
            return self._object(s, pointer)
        if "anyOf" in s or "oneOf" in s:
            return self._union(s, keys, pointer)
        typ = s.get("type")
        if isinstance(typ, list):
            if len(typ) == 1:
                return self._compile({**s, "type": typ[0]}, pointer)
            branches = [{**{k: v for k, v in s.items() if k not in ANNOTATIONS}, "type": one} for one in typ]
            return self._union({"anyOf": branches}, {"anyOf"}, pointer)
        if typ == "object" or (typ is None and keys & OBJECT_KEYS):
            return self._object(s, pointer)
        if typ == "array":
            if keys - {"type"} - ARRAY_KEYS - UNENFORCED or "items" not in s:
                raise ValueError("Unimplemented array schema at " + pointer)
            node = {"kind": "ZodArray", "element": {"$ref": self.compile(s["items"], pointer + "/items")}}
            for source, target in (("minItems", "minLength"), ("maxItems", "maxLength")):
                if source in s:
                    node[target] = {"value": s[source]}
            if s.get("uniqueItems"):
                self.record(pointer, "uniqueItems", True)
            return self.node(pointer, node)
        if typ in ("integer", "number"):
            if keys - {"type"} - NUMBER_KEYS:
                raise ValueError("Unimplemented number schema at " + pointer)
            if "format" in s and s["format"] not in WIDTH_FORMATS:
                raise ValueError("Unsupported number format at " + pointer)
            checks = [{"kind": "int"}] if typ == "integer" else []
            for key, kind in (("minimum", "min"), ("maximum", "max")):
                exclusive = s.get("exclusive" + key.capitalize())
                if key in s:
                    checks.append({"kind": kind, "value": s[key], "inclusive": exclusive is not True, "requestOnly": True})
                if exclusive is not None and not isinstance(exclusive, bool):
                    checks.append({"kind": kind, "value": exclusive, "inclusive": False, "requestOnly": True})
            if "multipleOf" in s:
                self.record(pointer, "multipleOf", s["multipleOf"])
            return self.node(pointer, {"kind": "ZodNumber", "checks": checks, "coerce": False})
        if typ == "string":
            if keys - {"type"} - STRING_KEYS - UNENFORCED:
                raise ValueError("Unimplemented string schema at " + pointer)
            checks = [{"kind": kind, "value": s[key], "unit": "code_points", "requestOnly": True}
                      for key, kind in (("minLength", "min"), ("maxLength", "max")) if key in s]
            fmt = s.get("format")
            if fmt in FORMATS:
                checks.append({"kind": FORMATS[fmt]})
            elif fmt in OPAQUE_FORMATS:
                self.record(pointer, "format", fmt)
            elif fmt is not None:
                raise ValueError(f"Unsupported string format {fmt!r} at {pointer}")
            if "pattern" in s:
                if s["pattern"] in NATIVE_REGEX:
                    checks.append({"kind": "regex", "regex": {"$regexp": s["pattern"], "flags": ""}})
                else:
                    self.record(pointer, "pattern", s["pattern"])
            return self.node(pointer, {"kind": "ZodString", "checks": checks, "coerce": False})
        if typ in ("boolean", "null"):
            if keys - {"type"}:
                raise ValueError("Unimplemented scalar siblings at " + pointer)
            return self.node(pointer, {"kind": "ZodBoolean" if typ == "boolean" else "ZodNull"})
        if typ is None and not keys:
            return self.node(pointer, {"kind": "ZodUnknown"})
        raise ValueError(f"Unimplemented schema type {typ!r} at {pointer}")

    def _merge_all_of(self, s, pointer, trail):
        """Flatten object inheritance; any other allOf use needs a replacement."""
        merged = {"type": "object", "properties": {}, "required": []}
        own = {k: v for k, v in s.items() if k != "allOf"}
        for index, branch in enumerate(list(s["allOf"]) + [own]):
            where = pointer if branch is own else f"{pointer}/allOf/{index}"
            while "$ref" in branch:
                if meaningful(branch) - {"$ref"}:
                    raise ValueError("Unimplemented allOf reference siblings at " + where)
                where = branch["$ref"]
                if where in trail or where in self.active:
                    raise ValueError("Cyclic allOf inheritance needs a reviewed replacement: " + pointer)
                branch = self.resolve(where)
                trail = trail + [where]
            if "allOf" in branch and branch is not own:
                branch = self._merge_all_of(branch, where, trail)
            keys = meaningful(branch) - {"allOf"}
            if keys - {"type", "discriminator"} - OBJECT_KEYS or branch.get("type", "object") != "object":
                raise ValueError("allOf branch is not a plain object at " + where)
            if "discriminator" in branch:
                self.record(where, "discriminator", branch["discriminator"].get("propertyName"))
            merged["properties"].update(branch.get("properties", {}))
            merged["required"] += [name for name in branch.get("required", []) if name not in merged["required"]]
            if "additionalProperties" in branch:
                if merged.get("additionalProperties", branch["additionalProperties"]) != branch["additionalProperties"]:
                    raise ValueError("Conflicting allOf additionalProperties at " + pointer)
                merged["additionalProperties"] = branch["additionalProperties"]
        return merged

    def _union(self, s, keys, pointer):
        if keys - {"anyOf", "oneOf", "discriminator", "type"} or ("anyOf" in s and "oneOf" in s):
            raise ValueError("Unimplemented union siblings at " + pointer)
        key = "oneOf" if "oneOf" in s else "anyOf"
        variants = [{"$ref": self.compile(branch, f"{pointer}/{key}/{index}")} for index, branch in enumerate(s[key])]
        present = [v["$ref"] for v in variants if self.nodes[v["$ref"]]["kind"] != "ZodNull"]
        if len(present) == 1 and "discriminator" not in s:
            # `T | null` keeps T's own identity so a named schema stays one type.
            if len(present) == len(variants):
                return present[0]
            return self.node(pointer, {"kind": "ZodNullable", "inner": {"$ref": present[0]}})
        # A union of string vocabularies has one wire type. Flatten it so an open
        # enum in the first serde branch cannot swallow a later branch's value.
        vocabulary, nulls = [], False
        for variant in variants:
            branch = self.nodes[variant["$ref"]]
            if branch["kind"] == "ZodNull":
                nulls = True
            elif branch["kind"] == "ZodEnum":
                vocabulary.extend(branch["values"])
            elif branch["kind"] == "ZodLiteral" and isinstance(branch["value"], str):
                vocabulary.append(branch["value"])
            else:
                break
        else:
            if vocabulary and key == "anyOf":
                enum = {"kind": "ZodEnum", "values": list(dict.fromkeys(vocabulary))}
                if not nulls:
                    return self.node(pointer, enum)
                inner = self.node(pointer + "/vocabulary", enum)
                return self.node(pointer, {"kind": "ZodNullable", "inner": {"$ref": inner}})
        node = {"kind": "ZodUnion", "variants": variants}
        if "discriminator" in s:
            d = s["discriminator"]
            if set(d) - {"propertyName", "mapping"} or not d.get("mapping"):
                raise ValueError("Discriminator needs an explicit mapping or a reviewed replacement: " + pointer)
            mapping = []
            for value, ref in d["mapping"].items():
                target = self.compile({"$ref": ref}, f"{pointer}/discriminator/{value}")
                mapping.append({"value": value, "schema": {"$ref": target}})
            if {m["schema"]["$ref"] for m in mapping} != {v["$ref"] for v in variants} or len(mapping) != len(variants):
                raise ValueError("Discriminator must cover every variant exactly once: " + pointer)
            for item in mapping:
                target = self.nodes[item["schema"]["$ref"]]
                if target["kind"] != "ZodObject" or d["propertyName"] not in target["properties"]:
                    raise ValueError("Discriminator target must declare its property: " + pointer)
                tag = self.nodes[target["properties"][d["propertyName"]]["schema"]["$ref"]]
                while tag["kind"] in ("ZodOptional", "ZodNullable"):
                    tag = self.nodes[tag["inner"]["$ref"]]
                if tag.get("kind") != "ZodLiteral" or tag.get("value") != item["value"]:
                    raise ValueError("Discriminator mapping and literal differ: " + pointer)
            node.update(kind="ZodDiscriminatedUnion", discriminator=d["propertyName"],
                        discriminatorMapping=mapping, preserveUnknownResponse=True)
        elif key == "oneOf" and len(present) > 1 and not self._exclusive(present):
            if pointer not in self.ordered_one_of:
                raise ValueError("oneOf without a discriminator needs a reviewed ordering: " + pointer)
            self.used_one_of.add(pointer)
        return self.node(pointer, node)

    def _wire_type(self, sid):
        node = self.nodes[sid]
        while node["kind"] in ("ZodOptional", "ZodNullable", "ZodLazy"):
            # A lazy branch points at a schema that is still being compiled.
            node = self.nodes.get((node.get("inner") or node.get("target"))["$ref"], {"kind": None})
        return {"ZodString": "string", "ZodEnum": "string", "ZodNumber": "number", "ZodBoolean": "boolean",
                "ZodArray": "array", "ZodObject": "object", "ZodRecord": "object"}.get(node["kind"]), node

    def _exclusive(self, variants):
        """Whether at most one variant can accept a value, so order cannot matter.

        True when every variant has a different JSON type, or when every variant
        is an object that requires one shared member with a distinct single value.
        """
        kinds = [self._wire_type(sid) for sid in variants]
        types = [kind for kind, _ in kinds]
        if None not in types and len(set(types)) == len(types):
            return True
        if any(node["kind"] != "ZodObject" for _, node in kinds):
            return False
        shared = set.intersection(*(set(node["properties"]) for _, node in kinds))
        for name in sorted(shared):
            tags = []
            for _, node in kinds:
                tag = self.nodes[node["properties"][name]["schema"]["$ref"]]
                value = (tag.get("value") if tag["kind"] == "ZodLiteral"
                         else tag["values"][0] if tag["kind"] == "ZodEnum" and len(tag["values"]) == 1 else None)
                if not isinstance(value, str):
                    break
                tags.append(value)
            else:
                if len(set(tags)) == len(tags):
                    return True
        return False

    def _object(self, s, pointer):
        keys = meaningful(s)
        if keys - {"type", "discriminator"} - OBJECT_KEYS - UNENFORCED:
            raise ValueError(f"Unimplemented object schema at {pointer}: {sorted(keys)}")
        for keyword in ("maxProperties", "minProperties"):
            if keyword in s:
                self.record(pointer, keyword, s[keyword])
        if "discriminator" in s:
            self.record(pointer, "discriminator", s["discriminator"].get("propertyName"))
        props = s.get("properties", {})
        extra = s.get("additionalProperties", True)
        if not props and extra is not False:
            names = s.get("propertyNames", {})
            if not {"$ref", "type", "enum", "const", "anyOf", "oneOf"} & set(names):
                names = {"type": "string", **names}
            key = self.compile(names, pointer + "/propertyNames")
            value = self.compile(extra if isinstance(extra, dict) else {}, pointer + "/additionalProperties")
            return self.node(pointer, {"kind": "ZodRecord", "key": {"$ref": key}, "value": {"$ref": value},
                                       "preserveReservedKeys": True})
        if "propertyNames" in s:
            raise ValueError("Property name checks on mixed objects need a replacement: " + pointer)
        required = set(s.get("required", []))
        if not required.issubset(props):
            raise ValueError("Required property is not declared at " + pointer)
        fields = {}
        for name, field in props.items():
            child = self.compile(field, f"{pointer}/properties/{name}")
            if name not in required:
                if self.nullish and not self._accepts_null(child):
                    child = self.node(f"{pointer}/nullish/{name}", {"kind": "ZodNullable", "inner": {"$ref": child}})
                child = self.node(f"{pointer}/optional/{name}", {"kind": "ZodOptional", "inner": {"$ref": child}})
            elif (pointer, name) in self.waivers:
                self.used_waivers.add((pointer, name))
                child = self.node(f"{pointer}/optional/{name}", {"kind": "ZodOptional", "inner": {"$ref": child},
                                                                "responseOnly": True})
            fields[name] = {"schema": {"$ref": child}}
        catchall = (self.compile(extra, pointer + "/additionalProperties") if isinstance(extra, dict)
                    else self.node(pointer + "/catchall", {"kind": "ZodNever"}))
        return self.node(pointer, {"kind": "ZodObject", "properties": fields,
                                   "unknownFields": "strict" if extra is False else "passthrough",
                                   "catchall": {"$ref": catchall}, "preserveReservedKeys": True})

    def _accepts_null(self, sid, seen=()):
        if sid in seen or sid not in self.nodes:
            return False
        node = self.nodes[sid]
        if node["kind"] in ("ZodNullable", "ZodNull", "ZodUnknown", "ZodAny"):
            return True
        if node["kind"] in ("ZodOptional", "ZodLazy"):
            return self._accepts_null((node.get("inner") or node.get("target"))["$ref"], seen + (sid,))
        if node["kind"] == "ZodUnion":
            return any(self._accepts_null(v["$ref"], seen + (sid,)) for v in node["variants"])
        return False

    def verify(self):
        """Every reviewed exception is used and every reference resolves."""
        if self.used_replacements != set(self.replacements):
            raise ValueError("Unused schema replacement: " + str(sorted(set(self.replacements) - self.used_replacements)))
        if self.used_one_of != self.ordered_one_of:
            raise ValueError("Unused ordered oneOf review: " + str(sorted(self.ordered_one_of - self.used_one_of)))
        if self.used_waivers != self.waivers:
            raise ValueError("Unused presence waiver: " + str(sorted(self.waivers - self.used_waivers)))

        def refs(value):
            if isinstance(value, dict):
                if "$ref" in value:
                    yield value["$ref"]
                for child in value.values():
                    yield from refs(child)
            elif isinstance(value, list):
                for child in value:
                    yield from refs(child)
        for sid, node in self.nodes.items():
            for ref in refs(node):
                if ref not in self.nodes:
                    raise ValueError(f"Compiled node {sid} references a missing schema {ref}")


def parameter(spec, value):
    if "$ref" in value:
        ref = value["$ref"]
        if not ref.startswith("#/components/parameters/"):
            raise ValueError("Unsupported parameter reference: " + ref)
        value = spec["components"]["parameters"][ref.removeprefix("#/components/parameters/")]
    if set(value) - ANNOTATIONS - {"name", "in", "required", "schema", "style", "explode", "allowEmptyValue"}:
        raise ValueError("Unsupported parameter member: " + str(sorted(value)))
    return value


def scalar_kind(spec, schema):
    """Wire type of one query value: integer, number, boolean, string or array:<kind>."""
    while "$ref" in schema:
        schema = spec["components"]["schemas"][schema["$ref"].split("/")[-1]]
    branches = schema.get("anyOf") or schema.get("oneOf")
    if branches:
        kinds = {scalar_kind(spec, branch) for branch in branches if branch.get("type") != "null"}
        if len(kinds) != 1:
            raise ValueError("Query parameter mixes wire types")
        return kinds.pop()
    typ = schema.get("type", "string")
    if typ == "array":
        return "array:" + scalar_kind(spec, schema.get("items", {}))
    if typ not in ("integer", "number", "boolean", "string"):
        raise ValueError("Unsupported query parameter type: " + str(typ))
    return typ


def compile_operation(compiler, spec, prefix, method, path, op, inherited=()):
    """Compile one operation's query, body and success response into named roots."""
    name = op["operationId"]
    pointer = "#/operations/" + name
    declared = [parameter(spec, value) for value in list(inherited) + op.get("parameters", [])]
    query = {p["name"]: p["schema"] for p in declared if p["in"] == "query"}
    required = [p["name"] for p in declared if p["in"] == "query" and p.get("required")]
    roots = {prefix + name + ":query": compiler.compile(
        {"type": "object", "properties": query, "required": required, "additionalProperties": False},
        pointer + "/query")}
    meta = {"operationId": name, "method": method, "path": path,
            "pathParameters": [p["name"] for p in declared if p["in"] == "path"],
            "headerParameters": [{"name": p["name"], "required": bool(p.get("required"))}
                                 for p in declared if p["in"] == "header"],
            "queryKinds": {key: scalar_kind(spec, schema) for key, schema in query.items()},
            "requiredQuery": required, "querySchema": prefix + name + ":query",
            "requestSchema": None, "requestContentType": None, "multipart": None,
            "responseSchema": None, "successStatus": None, "responseContentType": None}
    if any(p["in"] not in ("query", "path", "header") for p in declared):
        raise ValueError("Unsupported parameter location in " + name)
    body = op.get("requestBody")
    if body is not None:
        if "$ref" in body:
            body = spec["components"]["requestBodies"][body["$ref"].split("/")[-1]]
        content = body.get("content", {})
        kinds = sorted(content)
        json_kinds = [kind for kind in kinds if kind in ("application/json", "application/merge-patch+json")]
        if len(json_kinds) == 1 and len(kinds) == 1:
            roots[prefix + name + ":body"] = compiler.compile(content[json_kinds[0]]["schema"], pointer + "/body")
            meta.update(requestSchema=prefix + name + ":body", requestContentType=json_kinds[0])
        elif kinds == ["multipart/form-data"]:
            meta.update(requestContentType="multipart/form-data", multipart=content["multipart/form-data"].get("schema"))
        elif kinds:
            raise ValueError(f"Unsupported request content in {name}: {kinds}")
        meta["requestBodyRequired"] = bool(body.get("required"))
    success = {}
    for status, reply in op["responses"].items():
        if "$ref" in reply:
            reply = spec["components"]["responses"][reply["$ref"].split("/")[-1]]
        if str(status).startswith("2"):
            success[str(status)] = reply
    if not success:
        raise ValueError("Operation has no success response: " + name)
    shapes = {}
    for status, reply in success.items():
        content = reply.get("content", {})
        if not content:
            shapes[status] = (None, None)
        elif list(content) == ["application/json"] or "application/json" in content and len(content) == 1:
            shapes[status] = ("application/json", content["application/json"].get("schema"))
        else:
            kinds = sorted(content)
            shapes[status] = (kinds[0] if len(kinds) == 1 else kinds, content[kinds[0]].get("schema") if "application/json" in kinds else None)
    distinct = {canonical(shape) for shape in shapes.values()}
    if len(distinct) != 1:
        raise ValueError(f"Multiple success shapes need an explicit adapter: {name} {sorted(shapes)}")
    status = sorted(shapes)[0]
    kind, schema = shapes[status]
    meta.update(successStatus=int(status), successStatuses=sorted(int(code) for code in shapes),
                responseContentType=kind)
    if kind == "application/json" and schema is not None:
        roots[prefix + name + ":response"] = compiler.compile(schema, pointer + "/response")
        meta["responseSchema"] = prefix + name + ":response"
    return roots, meta
