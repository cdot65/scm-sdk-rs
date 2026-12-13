#!/usr/bin/env node
// Independent wire fixtures for the operations adopted by tools/spec_adoption.py.
// Every value is sampled from the pinned upstream document and checked by AJV
// against that same document, never against the SDK's compiled graph or models.
// The adoption ledger contributes only the native call names.
import fs from 'node:fs';
import {createRequire} from 'node:module';
const require = createRequire(new URL('./package.json', import.meta.url));
const yaml = require('js-yaml');
if (require('js-yaml/package.json').version !== '4.3.2') throw Error('Unreviewed YAML parser');
const Ajv2020 = require('ajv/dist/2020.js').default;
const formats = require('ajv-formats');
const root = new URL('../', import.meta.url);
const METHODS = ['get', 'post', 'put', 'patch', 'delete'];
const uuid = n => '550e8400-e29b-41d4-a716-' + String(n).padStart(12, '0');

// Reviewed specimens for shapes a generic sampler cannot produce: upstream
// schemas that inherit from their own union, and values with documented patterns.
const BODY = {
  create_peripheral: {type: 'usb', name: 'fixture-usb', vendor_id: '046d', product_id: 'c52b'},
  update_peripheral: {type: 'printer', name: 'fixture-printer', printer_type: 'network', ip_address: '192.0.2.10'},
};
const FIELD = {
  fingerprint: 'a'.repeat(64),
  checksum_crc32c: 'AAAAAA==',
  // The incident query API types these numeric and boolean values as strings.
  token: 'fixture-query-token',
  offset: '0',
  pageSize: '50',
  include_data_profiles: 'true',
};
// Upstream schemas AJV cannot evaluate because a branch inherits from the union
// that contains it. Their specimens are checked against the concrete branch.
const SELF_INHERITING = {
  PeripheralRequest: {usb: 'UsbPeripheralRequest', printer: 'PrinterPeripheralRequest', network_share: 'NetworkSharePeripheralRequest'},
};

function resolve(spec, schema) {
  const names = [];
  while (schema && schema.$ref) {
    const name = schema.$ref.split('/').at(-1);
    names.push(name);
    schema = spec.components.schemas[name];
  }
  return [schema, names];
}

// mode: 'full' fills every property; 'minimal' keeps required properties only
// and prefers null where a required value may be null.
function sample(spec, input, mode, key, trail = []) {
  const [s, names] = resolve(spec, input);
  if (names.some(name => trail.includes(name))) return undefined;
  trail = trail.concat(names);
  if (key && key in FIELD && (s.type === 'string' || !s.type)) return FIELD[key];
  if ('const' in s) return s.const;
  if (s.enum) return s.enum.find(value => value !== null) ?? null;
  if (s.properties && s.anyOf && s.anyOf.every(branch => Object.keys(branch).join() === 'required')) {
    // "At least one of": satisfy the first alternative.
    const {anyOf, ...object} = s;
    return sample(spec, {...object, required: [...(s.required ?? []), ...anyOf[0].required]}, mode, key, trail);
  }
  const branches = s.anyOf || s.oneOf;
  if (branches) {
    const nullable = branches.some(branch => branch.type === 'null');
    if (mode === 'minimal' && nullable) return null;
    for (const branch of branches) {
      if (branch.type === 'null') continue;
      const value = sample(spec, branch, mode, key, trail);
      if (value !== undefined) return value;
    }
    return undefined;
  }
  if (mode === 'minimal' && s.nullable === true) return null;
  if (s.allOf) {
    const merged = {};
    for (const branch of [...s.allOf, {...s, allOf: undefined}]) {
      const [resolved] = resolve(spec, branch);
      const [, branchNames] = resolve(spec, branch);
      if (branchNames.some(name => trail.includes(name))) continue;
      const part = sample(spec, {...resolved, type: 'object', required: [...(resolved.required ?? []), ...(s.required ?? [])]}, mode, key, trail.concat(branchNames));
      if (part && typeof part === 'object') Object.assign(merged, part);
    }
    return merged;
  }
  const type = Array.isArray(s.type) ? s.type.find(one => one !== 'null') : s.type;
  if (type === 'null') return null;
  if (type === 'boolean') return false;
  if (type === 'integer' || type === 'number') return Math.max(s.minimum ?? 0, 0);
  if (type === 'string') {
    const formatted = {uuid: uuid(7), 'date-time': '2026-12-12T00:00:00Z', date: '2026-12-12', duration: 'PT1S',
      uri: 'https://fixture.example/resource', email: 'fixture@example.com', binary: 'fixture'};
    if (s.format in formatted) return formatted[s.format];
    if (s.pattern === '^[a-zA-Z0-9_-]+$') return 'fixture_value'.slice(0, s.maxLength ?? 1000);
    if (s.pattern) throw Error('Unreviewed pattern needs a FIELD specimen: ' + key + ' ' + s.pattern);
    return 'example'.repeat(Math.ceil((s.minLength ?? 1) / 7)).slice(0, s.maxLength ?? 1000);
  }
  if (type === 'array') {
    const item = sample(spec, s.items ?? {}, mode, key, trail);
    const count = mode === 'minimal' ? (s.minItems ?? 0) : Math.max(s.minItems ?? 0, 1);
    return item === undefined ? [] : Array.from({length: count}, () => structuredClone(item));
  }
  if (type === 'object' || s.properties || s.additionalProperties) {
    const required = new Set(s.required ?? []);
    const result = {};
    for (const [name, child] of Object.entries(s.properties ?? {})) {
      if (mode === 'minimal' && !required.has(name)) continue;
      const value = sample(spec, child, mode, name, trail);
      if (value !== undefined) result[name] = value;
      else if (required.has(name)) return undefined;
    }
    if (!s.properties && typeof s.additionalProperties === 'object' && mode === 'full') {
      const name = s.propertyNames?.format === 'uuid' ? uuid(9) : 'example';
      const value = sample(spec, s.additionalProperties, mode, name, trail);
      if (value !== undefined) result[name] = value;
    }
    return result;
  }
  return mode === 'minimal' ? {} : {preserved: true};
}

// OpenAPI 3.0 `nullable` is not JSON Schema. Rewrite it so the independent
// validator sees the same contract: the value, or null.
function withoutNullable(node) {
  if (Array.isArray(node)) return node.map(withoutNullable);
  if (!node || typeof node !== 'object') return node;
  const copy = Object.fromEntries(Object.entries(node).map(([key, value]) => [key, withoutNullable(value)]));
  if (copy.nullable !== true) {
    delete copy.nullable;
    return copy;
  }
  delete copy.nullable;
  if (Array.isArray(copy.enum) && !copy.enum.includes(null)) copy.enum = [...copy.enum, null];
  const {description, title, ...rest} = copy;
  return {...(description === undefined ? {} : {description}), ...(title === undefined ? {} : {title}),
    anyOf: [rest, {type: 'null'}]};
}

function parameter(spec, value) {
  return value.$ref ? spec.components.parameters[value.$ref.split('/').at(-1)] : value;
}

function wire(value) {
  return Array.isArray(value) ? value.map(String) : [String(value)];
}

const ledgerPath = new URL('contracts/spec-adoption/2026-12/adoption.json', root);
const ledger = JSON.parse(fs.readFileSync(ledgerPath));
const cases = [];
const counts = {};
for (const [source, operations] of Object.entries(ledger.operations)) {
  const spec = withoutNullable(yaml.load(fs.readFileSync(new URL(operations.source, root), 'utf8')));
  const ajv = new Ajv2020({strict: false, allErrors: true, validateSchema: false});
  formats(ajv);
  const validate = (schema, value, label) => {
    const [resolved, names] = resolve(spec, schema);
    const special = names.map(name => SELF_INHERITING[name]).find(Boolean);
    let target = schema;
    if (special) {
      // Validate the branch's own members; its base contributes only the tag.
      const branch = spec.components.schemas[special[value.type]];
      if (!branch) throw Error(label + ': unknown discriminator');
      target = {type: 'object', required: branch.required, properties: branch.allOf.find(part => part.properties).properties};
    } else if (resolved !== schema) target = schema;
    const test = ajv.compile({...target, components: spec.components});
    if (!test(value)) throw Error(label + ': ' + JSON.stringify(test.errors).slice(0, 600));
  };
  // springdoc publishes JSON Merge Patch members as `{present, undefined}` wrapper
  // objects. The reviewed wire shape takes each member from the full request schema.
  const patches = ledger.reviewedLowerings[source].patchRequests ?? {};
  const patchSchema = schema => {
    const name = schema?.$ref?.split('/').at(-1);
    if (!(name in patches)) return schema;
    const full = spec.components.schemas[patches[name].fullRequest];
    return {type: 'object', required: spec.components.schemas[name].required ?? [],
      properties: Object.fromEntries(patches[name].members.map(member => [member, full.properties[member]]))};
  };
  const bound = new Map(operations.operations.filter(row => row.binding === 'vendor').map(row => [row.operationId, row]));
  for (const [path, item] of Object.entries(spec.paths)) for (const method of METHODS) {
    const op = item[method];
    if (!op || !bound.has(op.operationId)) continue;
    const binding = bound.get(op.operationId);
    const declared = [...(item.parameters ?? []), ...(op.parameters ?? [])].map(value => parameter(spec, value));
    const success = Object.entries(op.responses).filter(([status]) => /^2\d\d$/.test(status)).sort();
    const [status, response] = success[0];
    const responseSchema = response.content?.['application/json']?.schema;
    const content = op.requestBody?.content ?? {};
    const jsonKind = ['application/json', 'application/merge-patch+json'].find(kind => kind in content);
    const bodySchema = jsonKind ? patchSchema(content[jsonKind].schema) : undefined;
    for (const mode of ['full', 'minimal']) {
      const pathParameters = {}, query = {};
      let concrete = path, index = 0;
      for (const p of declared) {
        if (p.in === 'header') continue;
        if (p.in === 'path') {
          const value = p.schema.format === 'uuid' || /uuid$/i.test(p.name) ? uuid(++index) : String(sample(spec, p.schema, 'full', p.name));
          validate(p.schema, p.schema.type === 'integer' ? Number(value) : value, op.operationId + ' ' + p.name);
          pathParameters[p.name] = value;
          concrete = concrete.replace('{' + p.name + '}', encodeURIComponent(value));
        } else if (p.in === 'query') {
          if (mode === 'minimal' && !p.required) continue;
          const value = sample(spec, p.schema, 'full', p.name);
          validate(p.schema, value, op.operationId + ' ' + p.name);
          query[p.name] = value;
        } else throw Error('Unimplemented parameter location: ' + p.in);
      }
      const row = {name: op.operationId + '__' + mode, source, operationId: op.operationId,
        call: {className: binding.nativeClass, member: binding.nativeMethod},
        method: method.toUpperCase(), path: concrete, pathParameters, query,
        queryWire: Object.fromEntries(Object.entries(query).map(([k, v]) => [k, wire(v)])),
        status: Number(status)};
      if (bodySchema) {
        const body = op.operationId in BODY && mode === 'full' ? structuredClone(BODY[op.operationId])
          : sample(spec, bodySchema, mode);
        if (op.operationId in BODY && mode === 'minimal') Object.assign(body, {type: BODY[op.operationId].type});
        validate(bodySchema, body, op.operationId + ' body ' + mode);
        row.body = body;
        row.contentType = jsonKind;
      } else if (content['multipart/form-data']) {
        // The JSON metadata part is sampled and validated; file parts are test bytes.
        const parts = content['multipart/form-data'].schema;
        const json = sample(spec, parts.properties.json, mode);
        validate(parts.properties.json, json, op.operationId + ' json part ' + mode);
        row.contentType = 'multipart/form-data';
        row.multipart = {json, fileParts: mode === 'full'
          ? Object.keys(parts.properties).filter(name => parts.properties[name].format === 'binary') : []};
      } else if (Object.keys(content).length) throw Error('Unsampled request content: ' + op.operationId);
      if (responseSchema) {
        const body = sample(spec, responseSchema, mode);
        validate(responseSchema, body, op.operationId + ' response ' + mode);
        row.responseBody = body;
      }
      // Skip a second case that would repeat the first one exactly.
      const previous = cases.at(-1);
      if (mode === 'minimal' && previous && previous.operationId === row.operationId
          && JSON.stringify({...previous, name: 0}) === JSON.stringify({...row, name: 0})) continue;
      cases.push(row);
      counts[source] = (counts[source] ?? 0) + 1;
    }
  }
  const sampled = new Set(cases.filter(row => row.source === source).map(row => row.operationId));
  if (sampled.size !== bound.size) throw Error('Fixture operations differ from the adopted set: ' + source);
}
const pins = Object.fromEntries(Object.entries(ledger.operations).map(([source, row]) => [source, row.sourceSha256]));
const text = JSON.stringify({schemaVersion: 1, sourceSha256: pins,
  source: 'Pinned upstream OpenAPI documents and independent AJV 2020; the adoption ledger supplies native call names only',
  cases}, null, 2) + '\n';
const target = new URL('contracts/spec-adoption/2026-12/wire-fixtures.json', root);
if (process.argv.includes('--check')) {
  if (fs.readFileSync(target, 'utf8') !== text) throw Error('Independent wire fixture drift');
} else fs.writeFileSync(target, text);
console.log(JSON.stringify({independentWireCases: cases.length, bySource: counts}));
