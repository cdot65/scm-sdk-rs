# Private-material admission is a separate protected operation

Ordinary same-repository or fork PR jobs receive no registered production or tenant
needle values. They must not execute a PR-provided scanner against secure values.
This restriction applies even to read-only jobs and scripts claiming to redact
outputs. Source-controlled scanner code, imports, Git configuration or lifecycle
hooks can exfiltrate values. Repository Actions secret scope is not isolation.

The original `scripts/check-private-material.py` remains source material, not a
new-history admission authority. It imports candidate-relative helpers, derives
its subject root from its own location and invokes PATH/config-dependent Git.
Its old `--check` verifies freshness/ancestry of historical evidence; it does not
repeat private matching. The original current-HEAD tenant allowance cannot prove
historical exceptions for a new parentless root. Preserve all original receipt
heads, timestamps and outcomes unchanged; never transplant or relabel them.

A future protected operator proof needs a separately reviewed and pinned scanner,
its complete import/runtime closure and an isolated execution/authorization policy.
The scanner reads an approved candidate archive/tree only as bytes and paths. It
must not import/execute candidate code or honor candidate Git hooks/config. Bind
safe extraction, full source and published-package coverage, source archive/tree
hashes and scanner/runtime identities before obtaining narrowly scoped secure
comparison values through the protected broker. Secure values stay in memory;
never write them, their hashes, registration documents or sensitive diagnostics
into logs, workspace, artifacts, receipts or ordinary-job environment/mounts.

Record only approved source/tool/input identities, authenticated counts/statuses,
coverage limits and cleanup outcomes. Any necessary historical tenant exception
must be independently approved against an immutable prior source binding; the
candidate's own HEAD cannot grant it. Missing coverage, ambiguous state, leaked
values or failed cleanup/denial checks block admission. Do not label a technical
scan as live API authorization or package release acceptance.

The protected service must prove ordinary PRs cannot request its credentials,
worker, cache or operation, including workflows asking for privileged labels or
secret names. Verify effective policy/backend denial and worker cleanup rather
than trusting labels or a self-authored receipt. No protected scan was executed
for this source preparation, and no comparison values were accessed. Admission
remains blocked until the actual fixed-tool protocol and receipt are verified.
