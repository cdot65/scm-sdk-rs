# Errors and sanitized diagnostics

`Error` exposes native `ErrorKind`, HTTP status, static operation, allowlisted
correlation and service codes, retry delay, and `RemoteOutcome`. The frozen AIRS
taxonomy is available separately through `error_type()` and `ErrorType::as_str()`.
Native categories remain more specific than the seven AIRS classifications.

`failure_kind()` distinguishes HTTP rejection from failure at the network
boundary. A broken response body can retain HTTP 200 and still be a network
failure. Validation, cancellation, and deadline categories remain independently
available; a status does not by itself establish the failure's origin.

## Contract diagnostics

Import diagnostic types from `scm_sdk::error`; that module is their canonical
public namespace. They are deliberately grouped with the error accessor rather
than added as new crate-root aliases.

`diagnostic()` explicitly exposes an optional `ValidationDiagnostic`. Its stage
distinguishes `RequestValidation`, `ResponseJson`, `ResponseValidation` and
`ResponseModel`. The first decisive issue can include a canonical embedded schema
node, a structured path, a reason, and expected/received JSON kinds. The node ID
from `schema()` is opaque and meaningful only within the exact embedded graph;
it is not a stable public schema name or a cross-version matching key. Record
the SDK/source identity alongside it when troubleshooting. Regenerating the graph
can change these IDs.

`reason()` and `expected()` are best-effort hints, not a complete explanation of
the schema. Composite unions/intersections/pipelines may have no single expected
kind; unmatched alternatives and refinements can therefore report `Constraint`
with `expected() == None`. No allowed scalar values are retained to make that
hint more specific. Missing and null are distinct. Accepted payloads and primary error kinds retain their existing
policy; post-send decoding diagnostics preserve status, correlation and remote
outcome. Stage coverage applies to native contract validation, buffered contract
response decoding and typed contract-model parsing. JSON/model failures in those
paths can provide a stage without a field issue. Typed Gateway streams provide the
same diagnostics for an event as a buffered response, and a Responses event without a
usable `type` names that field. Raw/text/WebSocket decode
paths, other stream failures and refusals before a contract walk (including an empty alternative-schema
list) may have no diagnostic; this is not a promise of stage metadata on every
SDK error.

A successful `Scanner` answer with the same field twice in one JSON object fails
at `ResponseJson`, without a field issue; see
[SCANNING.md](SCANNING.md#a-field-sent-twice).

Field segments come from the trusted embedded schema. Array indices are numeric;
arbitrary record keys use `MapMember`, and unexpected fields identify their known
containing object. Input key names and scalar values are never retained. Paths
are capped at 64 segments, retaining the root prefix and omitting the leaf suffix
when longer. Field names are capped at 128 bytes; an overlong trusted name becomes
`MapMember`. `truncated()` signals either loss. Failed union/ordered alternatives
run with diagnostic collection disabled and do not leak misleading branch paths.
Each validation context has a separate fixed allowance of one final diagnostic,
up to 64 trusted wrapper lookups and 64 path segments of at most 128 bytes each.
This bounded metadata allowance does not change the existing acceptance work/copy
budgets or charge speculative branches for metadata they discard. An exhausted
validation budget still returns `Limit`; the buffered engine adds only the
`ResponseValidation` stage to a post-send limit. The engine copies only the
value-free diagnostic from the validator into a fresh error; it discards any
other validator details. The buffered response then attaches its actual status,
correlation, operation and remote outcome, preserving the existing transport
metadata policy.
Preflight/work-limit failures may have no field diagnostic. Ordinary error and
diagnostic formatting remains redacted; applications choose how to render the
explicit metadata getters.

## Problem details

`problem()` returns optional `ProblemDetails` with `title()`, `detail()`,
`errors()` and `redacted()`. Only exact frozen protocol and validation phrases
and known field names survive. Other text becomes `[withheld]`, unknown
extensions are discarded, and at most 20 field errors are retained. Legacy
message/error envelopes are not reinterpreted as problem documents.
`ProblemDetails::parse` bounds input to 1 MiB; transport uses the smaller
configured error-body limit, default 64 KiB. Malformed JSON is not a problem.

Retry metadata prefers a valid `Retry-After` header and then finite, nonnegative
JSON `retry_after` guidance in milliseconds, seconds, or minutes. Past HTTP
dates yield zero delay. Values outside native `Duration` are omitted. Body
guidance is diagnostic metadata: it does not enable replay or extend the
operation budget. Safe-read and explicit runtime replay policies remain separate.
Allowlisted service codes include the SCM `data.errorCode` envelope.

### The `_errors` form of SCM

According to the frozen specifications, SCM configuration and operations services answer
a refused request with
`{"_errors": [{"code", "message", "details", "help"}], "_request_id"}`. This has not been
confirmed with the body of a real refusal. Of this form:

- `service_code()` is the `code` of the first entry.
- `request_id()` is `_request_id`, unless a response header gave an ID.
- `problem()` has the `message` of the first entry as its `detail()`, if it is exactly one
  of the messages in the frozen SCM specifications, such as `Object Not Present`. Any
  other message becomes `[withheld]` and sets `redacted()`, because it can quote
  configuration.

`details`, `help` and further entries are discarded. An answer that also has a key of
another error form is read only as that form: nothing is taken from `_errors` or
`_request_id`, even if that form gives no code.

## Application errors and formatting

`Error::custom(message, error_type, metadata)` accepts an explicit application
message, optional AIRS classification, and checked `ErrorMetadata`. The message
is bounded to 8 KiB before copying and is erased when its last owned buffer drops.
`message()` is explicit access to that application message; ordinary native
errors use their safe `Display` description. No arbitrary service message is
automatically retained. Metadata getters are available on both types.

Ordinary `Debug` and `Display` omit messages, problem text, IDs, codes, URLs,
payloads, backtraces, and upstream error chains. Explicit data getters and
serialization of a sanitized problem are separate diagnostic access points.
Optional diagnostics are shared behind an allocation; the native error remains
small, and a regression test bounds its size to 128 bytes.

Rust `std::error::Error` and `Display` replace JavaScript exception inheritance.
`name()` identifies `ScmSdkError`; `capture_backtrace()` explicitly captures a
native backtrace available through `backtrace()`. No stack is captured by default,
no global stack settings are changed, and arbitrary upstream `cause` chains are
not retained. Applications control their own backtrace and diagnostic sinks.

After a write, stream, or realtime failure, inspect `remote_outcome()`. Local
cancellation releases local resources and cannot establish whether a server
committed work or billed inference. Reconcile remote state before retrying an
uncertain mutation.
