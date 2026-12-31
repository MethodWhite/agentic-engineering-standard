# Blameless incident / release-failure review

Use for a material production defect, failed release/rollback, security finding, or recurring alert. Keep it evidence-based and proportionate; omit sections that do not apply and do not include secrets or unnecessary customer data.

## Incident and impact

- Project/service and explicitly excluded neighboring systems:
- Start/end time and timezone:
- User/business impact and data/security impact:
- Detection source and first reliable evidence:

## Timeline and identity chain

| Time | Event/evidence | Source revision or tree hash | Artifact digest | Runtime/service |
|---|---|---|---|---|
| | | | | |

## What happened

- Trigger and observable symptom:
- Root cause (causal mechanism, not a person):
- Contributing conditions / why existing tests or monitoring did not catch it:
- Alert routing, deduplication, and recovery behavior (if applicable):
- Containment, rollback, and restoration actions:

## Constructive process critique

- Which workflow gate was missing, too vague, or skipped?
- What evidence did we assume instead of checking directly?
- Smallest durable prevention: regression test, release check, runbook, monitoring change, or access boundary:
- How this applies across Codex/OpenCode/other runtimes without duplicating policy:

## Follow-up and closure evidence

| Action / testable outcome | Owner role | Target date | Verification command/evidence | Status |
|---|---|---|---|---|
| | | | | |

- Residual risk / accepted exception and expiry:
- Post-release observation window completed:
- Release evidence manifest / related runbook:

Do not close the review based only on “service is up.” Verify the changed path, the affected tenant/service boundary, and at least one relevant failure/recovery path. If an observation window remains open, state that clearly.
