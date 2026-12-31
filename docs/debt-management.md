# Technical debt management

## Objective

Technical debt is a future cost or risk created when a system knowingly or accidentally diverges from an appropriate level of security, correctness, reliability, maintainability, accessibility, performance, or operational readiness. It is different from ordinary planned work that does not compensate for a known defect or shortcut.

No process can promise that technical debt will never appear. Technical debt can recur as requirements, dependencies, and operating conditions change. The operational objective is **zero hidden, ownerless, or unbounded debt at iteration close**. Work may discover debt; the workflow must make it visible, bounded, and actionable.

## Closeout classification

Before closing a normal, high-risk, or production iteration, the accountable owner reconciles the change diff, test and security findings, deployment evidence, agent handoffs, and newly introduced `TODO`, `FIXME`, `XXX`, skip, or suppression markers that are material to the change. Classify every material item as one of:

1. **Resolved** with evidence.
2. **Accepted technical debt** with a complete record and explicit risk acceptance.
3. **Not debt / not in scope** with a short reason and an identified owner for the separate work, where relevant.
4. **Blocking**. Keep the iteration open when acceptance or safety gates are unmet.

Do not copy every ordinary backlog item into a debt register. Use the project's canonical issue tracker, ADR, risk register, or release/closeout record. Do not create a second tracker when one already exists.

The optional [accepted-debt record template](../templates/technical-debt.md) can be copied into that existing record.

## Required record for accepted debt

Each accepted item must have:

- stable reference in the canonical tracker or closeout record
- concise description and affected component/boundary
- impact, likelihood or observed condition, and evidence
- current mitigation or explicit statement that none exists
- concrete closure action and acceptance criteria
- one accountable owner
- review date and an expiry or re-approval date
- acceptance authority appropriate to the risk

When the record expires, the owner must close it, re-triage it, or obtain fresh explicit acceptance. Expiry never silently renews. If no issue tracker is available, keep the same fields in the iteration report and transfer the item to the canonical tracker as part of closeout.

Known active critical/high security exposure, data loss/corruption, broken authorization boundaries, or failed production safety gates block release by default. P0/P1 findings under the project's severity policy require resolution or the applicable authority's explicit exception before release. Any exceptional release requires the applicable owner/security authority to accept the exact risk, document time-bounded mitigation and review date, and follow higher-level policy. A test failure is not debt acceptance by itself.

## Small-task proportionality

Tiny edits and the fast lane do not require a debt register or extra artifact. Fix small debt in the same change when practical. If a tiny task uncovers material unresolved debt, either promote the task to the appropriate risk class and record it, or leave it unclosed with a clear blocker. Proportionality changes the amount of process, not whether a material known risk is concealed.

## Multi-agent debt control

Multi-agent work is optional and value-driven. Use it when independent workstreams, distinct expertise, or adversarial review can improve evidence or elapsed time. Do not use agents to satisfy a quota or for a trivial change.

For delegated work:

- name one accountable integrator who owns the final scope, debt reconciliation, and closeout
- give each agent a bounded RCTF brief with allowed paths/resources, forbidden actions, acceptance evidence, and output format
- partition files or worktrees to prevent overlapping edits; agree before crossing a boundary
- require each handoff to include changed paths or read-only scope, commands/results, handoff evidence, limitations, and unresolved findings
- reconcile all handoffs into the canonical debt record; an agent summary is not validation
- independently verify every material claim and run the integrated checks
- preserve human authorization gates for shared-state, production, secrets, and destructive actions

See [agent and tool governance](agents-and-tools.md) for delegation and authority rules.

## Closeout checklist

- [ ] Material findings and deferrals from the diff, tests, security review, runtime checks, and agent handoffs have been reconciled.
- [ ] No known material debt is hidden or ownerless.
- [ ] Every accepted debt record has an accountable owner, evidence, mitigation, closure criteria, review date, and required risk acceptance.
- [ ] Expired items are re-triaged rather than silently carried forward.
- [ ] Blocking debt remains open; the report names the exact gate and evidence needed to unblock it.
- [ ] The user-facing report distinguishes completed work, accepted debt, blockers, and unvalidated areas.

