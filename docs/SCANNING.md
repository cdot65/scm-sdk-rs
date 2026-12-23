# Typed AIRS scanning

`airs::scan::Scanner` implements the four frozen scan operations: synchronous
scanning, asynchronous batch submission, result queries by scan ID, and report
queries by report ID. Construct it from a shared `Client` with scan authentication,
or choose an explicit `Region` with `Scanner::for_region`. It never reads an
environment variable, tenant registration, or credential file itself.

`Content::builder` accepts prompt, response, code, context, and tool-event data.
At least one primary field or tool event is required; context alone is insufficient.
Text fields are bounded at 2 MiB each and context at 100 MiB, measured as UTF-8
bytes. The client's request byte bound applies independently. Setters validate a
candidate and preserve the existing content if the change fails.

Content accepts typed JSON, a byte slice, a bounded caller-owned synchronous
reader, or an explicitly selected async file path. File errors omit paths and
operating-system text. The baseline Content helper's undeclared fields are dropped.
Direct typed scan requests and async batches also enforce these content invariants;
this is deliberately stricter than the TypeScript raw async path. Standalone schema
normalization continues to match the frozen Zod contract.

Async submissions contain 1–20 objects. ID queries accept 1–5 values; scan IDs must
be UUIDs. Report identifiers may use opaque values but cannot inject comma-separated
entries or controls. Query encoding preserves supplied order and duplicates.
Result rows remain in server order and retain one-to-many relationships. A receipt
does not imply that a scan completed or produced exactly one row.

Typed request validation and normalization finish before authentication or dispatch.
HMAC signs the final immutable JSON bytes. Every scan request also includes
`service-name: api` and `User-Agent: PAN-AIRS/<crate-version>-rust-sdk`, even with
a caller-supplied transport. The native User-Agent identifies this crate rather
than the frozen TypeScript package; its vendor prefix is retained. Complete
header-name sets are asserted, including absence of body headers on GETs.
Submissions never automatically replay,
including after an authentication failure or an ambiguous transport failure.
Use remote-outcome metadata and application reconciliation when a write may have
reached the server.

The published specification requires `timeout`, `error`, and `errors` in every
result, but its own example of finished results omits them. `ScanResponse` therefore
exposes them as `Optional`: `Optional::Unset` means that the service did not send
the field. Do not read it as `false` or as an empty list. `action`, `category`,
`report_id`, and `scan_id` stay required, and a result with content that lacks one
fails the whole answer rather than looking like a verdict. An explicit `null` in
any of these fields is also rejected.

`ScanIdResult.result` is a `Patch`. `Patch::Value` is a result with a verdict.
`Patch::Null` is a result that arrived as `null` or `{}`; `Patch::Unset` is one that
was omitted. Both mean that there is no verdict yet, and the row's `status` stays
available. An empty object is normalized, so it serializes again as `null`.

```rust,ignore
for row in scanner.query_by_scan_ids(&ids, None).await? {
    let Patch::Value(result) = &row.result else {
        continue; // no verdict yet: query again later
    };
    let completed_without_error = result.error == Optional::Value(false)
        && result.timeout == Optional::Value(false)
        && matches!(&result.errors, Optional::Value(errors) if errors.is_empty());
    // `false` covers both a reported problem and a field that was not sent.
    // The verdict itself is in `result.action` and `result.category`.
}
```

This tolerance applies to responses only. The frozen `ScanResponseSchema` and
`ScanIdResultSchema` roots keep their TypeScript 0.34.0 acceptance. That the service
sends `null` or `{}` for an unfinished scan is an assumption, not an observation.

Unknown response fields and enum vocabulary survive decoding. Scan action/category
are strings in the frozen source and retain unfamiliar values. Applications must
make an explicit enforcement decision; this SDK never maps an unfamiliar outcome
to an allow decision. Ordinary model and content formatting redacts payload data.

## A field sent twice

If a scan answer has the same field twice in one JSON object, at any depth, the
SDK reports it as unreadable: `ErrorKind::Decode`, with the stage `ResponseJson`
where a diagnostic exists. JSON parsers commonly keep only the last field, so
`"action": "block"` followed by `"action": "allow"` would reach the caller as
`allow`. Names are compared after JSON unescaping; `"\u0061ction"` is `"action"`.
Two equal values are rejected as well. The same name in two different objects is
fine. The error contains neither the name nor a value. The remote outcome is
`Unknown`, as for every answer that cannot be read, and nothing is sent again.
The scan may have run and may have been billed.

The rule holds for successful answers to a `Client` with scan authentication:
the four `Scanner` operations, and `send_json` and `send_optional_json` on that
client. It does not hold for:

- `send_text`, `send_bytes` and streams, which return what was received;
- the body of an HTTP error, which is an error in any case and is read only for
  bounded error metadata;
- a client without scan authentication, even if it calls the scan API with
  `send_json`, for example with a bearer token; use `Scanner`;
- other services, including AgentGuard and AI Gateway. They keep the last field,
  as before. It is not known whether one of them sends a field twice today; if
  one does, a stricter SDK would break callers whose requests now succeed. The
  scan API is different because its answer is the safety decision itself, so an
  unreadable answer is safer than a wrong one.

The packaged [scan example](../crates/scm-sdk/examples/scan.rs) compiles with the
scan feature. The independent scanner integration suite exercises all four frozen wire fixtures,
literal HMAC computation, invalid-input rejection, uncertain outcomes, and safe
formatting. Live scan qualification belongs to Phase 8 and is recorded separately.
