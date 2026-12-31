# Standard workflow

## 0. Intake (RCTF)

Every non-trivial task brief states:

- **Role**: capability/persona required, not a vendor identity.
- **Context**: project, branch, constraints, prior evidence, out-of-scope systems.
- **Task**: concrete objective and acceptance criteria.
- **Format**: artifacts, tests, report, commit/PR expectations.

Load context by route rather than volume. Read applicable `AGENTS.md` instructions, consult the project map when maintained, locate the authoritative source for the affected behavior, then load only applicable skills and references. See [context engineering](context-engineering.md) for freshness and delegation rules.

Clarify only material ambiguity. Do not ask the user to repeat information already available and verified.

## 1. Classify and set scope

Classify as `tiny`, `normal`, `high-risk`, or `production/irreversible`. Identify data, auth, payments, secrets, dependencies, infrastructure, affected projects, and rollback. Preserve unrelated changes. Do not cross repository/brand boundaries.

## 2. Specify and plan (SDD)

For normal/high-risk work, record the behavior and non-goals, acceptance examples, domain invariants, design choices, migration/compatibility, security abuse cases, test plan, rollout and rollback. Keep a small bugfix spec proportionate. Reuse the project's existing spec format; do not impose a second framework's artifact tree.

Use an architecture/context note (ArDD-style) when architecture knowledge materially affects correctness. Treat it as complementary context, not a replacement for a change-specific spec.

Gate: human approval for high-impact scope, destructive data operations, production changes, secrets/identity, or unclear reversibility. Routine local changes may proceed autonomously within the approved task.

## 3. Branch and isolate

Use a project-owned repository and neutral branch prefix (`feature/`, `fix/`, `secure/`, `docs/`, `chore/`, `release/`). No agent/tool prefixes. Use worktrees only for meaningful parallelism or isolation; no worktree ceremony for a small single-file fix. Never overwrite pre-existing user changes.

## 4. Implement with tests

Use TDD when practical: add a test that fails for the intended reason, implement the smallest change, then refactor. For legacy or hard-to-test behavior, first characterize current behavior and document why strict red-first is impractical. Use BDD/ATDD examples for cross-role/user workflow acceptance. Avoid tests that merely restate implementation details.

## 5. Verify and review

Run focused tests, then relevant full suite/build/lint/type/security/dependency checks. Verify migrations, backward compatibility and generated artifacts. Report commands and exact results, including exclusions and environment caveats. Never weaken tests or claim unrun checks passed.

### Production artifact and runtime parity

For every production change, verify the **running artifact**, not only the source checkout or successful build:

1. Record the source commit. If the source is not a Git checkout, record a deterministic source-tree SHA-256 and the exact path; if the tree is dirty, also record a diff/patch SHA-256. Never invent a commit or treat an untracked live directory as a reproducible source revision.
2. Build an immutable/tagged candidate and record its digest plus the source identity embedded in the build (for example, OCI labels or a build-info endpoint/file).
3. After rollout, query each changed service/container and confirm the running digest and source identity match that candidate. Check health and a real user-facing/readiness path; a mutable tag, container `running`, or source-file inspection alone is not evidence of deployed code.
4. Preserve the prior artifact and exact rollback command. Verify rollback prerequisites before release; do not run broad prune or volume cleanup.
5. Capture exact commands, outputs, timestamps, affected/excluded services, and evidence references in `templates/release-evidence.json`. Run `python3 scripts/check_release_evidence.py <file>`. The validator checks completeness and identity consistency only; a human/agent must independently inspect the evidence and live runtime.

If artifact identity cannot be established, do not call the change deployed or fixed. For an emergency hotfix, make the source reproducible first (commit or deterministic tree+diff hashes), create a fresh backup appropriate to the blast radius, and document the narrowly scoped authorization and post-deploy review. This is not permission to bypass CI or other owner gates.

### Monitoring and notification changes

When a defect involves health checks, alerting, mail routing, retries, or noise, acceptance includes the **signal lifecycle**, not just a green process:

- Reproduce the failure with a safe fixture and test its classification (including programmer/configuration errors versus expected dependency outages).
- Verify the alert destination/tenant boundary, content, cooldown/deduplication, and no duplicate send on repeated identical failures. Use a fake outbox/test mailbox; do not generate production test mail unless explicitly authorized.
- Exercise recovery/acknowledgment and prove the failure state clears without repeated “recovery” mail.
- After production rollout, run an immediate health probe and observe at least one naturally scheduled check. For a recurring-alert fix, observe for at least one full alert cooldown or state the shorter evidence window and keep the iteration open until the cooldown window is covered.

Never mute the alert or lengthen its cooldown as the primary fix for a false positive. Correct the faulty signal and retain actionable, deduplicated notification behavior.

### Automatic discovery and client auto-configuration

When a change adds or repairs automatic configuration or service discovery (email
autoconfig/autodiscover, DNS SRV records, `.well-known` endpoints, SSO discovery, mDNS,
or similar), a single URL or DNS record returning success is not evidence that the
client's automatic mode works. Acceptance must cover the lookup matrix the target
clients actually use:

1. Serve and verify **every lookup path** target clients try, including primary and
   fallback endpoints (for Mozilla/Thunderbird autoconfig, both
   `autoconfig.<domain>/mail/config-v1.1.xml` and
   `<domain>/.well-known/autoconfig/mail/config-v1.1.xml`, plus RFC 6186 SRV records
   where relevant). A missing fallback endpoint is a real defect, even when the
   primary endpoint returns 200.
2. Validate what the client consumes: DNS answers through public resolvers, TLS
   certificate and SNI through any proxy/WAF, redirects, content type, XML/JSON
   schema, and the advertised host, port, TLS mode, and authentication settings.
3. Exercise the real client or its documented lookup/parser and confirm automatic
   setup succeeds from an external network. `curl` or a synthetic check against one
   endpoint is supporting evidence only, not proof of automatic mode.
4. Record the endpoints checked, exact responses, client result, and cache/proxy
   caveats in the task evidence. If a real client cannot be exercised, mark automatic
   mode **not validated** and keep the work open instead of reporting it fixed.

### Iteration validation gate (including agent skills and workflow changes)

An iteration is not complete merely because files were installed, instructions were written, coverage is green, or an agent says it followed them. Before closing a change that introduces or changes a skill, adapter, workflow, automation, or CI path:

1. **Load**: confirm the active runtime can discover and read the intended skill/instructions (not just that a file exists on disk).
2. **Exercise**: run the actual applicable workflow on a bounded, representative task or safe fixture. For instruction-only skills, “run” means follow their prescribed steps against that fixture and capture the resulting evidence; do not execute arbitrary bundled code as a substitute.
3. **Observe**: check expected intermediate and final behavior, including failure/negative paths where material. For ongoing services or monitoring, observe health over the declared window or perform a bounded simulation that exercises detection, alerting, recovery/acknowledgment and cleanup; one successful start is not proof of monitoring.
4. **Verify**: run automated checks and inspect outputs/diffs independently. State exact commands/results and limits. If the workflow cannot safely be exercised, mark it **not validated**, explain the concrete blocker and leave the iteration open rather than claiming completion.

Use proportionate fixtures and avoid production side effects or real secrets. The gate validates the end-to-end path that changed; it does not require replaying every unrelated workflow on every small task.

High-risk changes receive an independent review focused on spec compliance, code quality and security. Parallel agents are optional and risk/value-based, with non-overlapping RCTF briefs and a single integrator. The integrator must verify delegated claims independently and remains accountable for the final result.

For delegated work, the integrator reconciles every handoff and independently verifies material claims before closeout. Parallel output does not divide final accountability. See [technical debt management](debt-management.md) for the closeout classification and required record for any accepted debt.

When an agent fails repeatedly or requires the same human correction, classify the cause and improve the relevant capability, context, test, or tool boundary. Do not add broad global instructions from a single local failure. The [context engineering guide](context-engineering.md) defines the evidence-to-harness feedback loop.

## 6. Integrate and release

Commit reviewable units with conventional, meaningful messages. CI must pass before merge/release. Deploy progressively (staging/canary where available), observe health, and keep a tested or explicitly verified rollback. Human approval is required for production/destructive actions unless a separate explicit standing authorization covers the exact action.

## 7. Close the loop

Update specs/runbooks/ADRs only when the durable truth changed. Record evidence, known gaps, residual risks, and next step. Close the iteration only after the applicable workflow-validation gate above passes. Do not add process artifacts for a trivial edit.

Before closing normal, high-risk, or production work, reconcile material findings and deferrals from the diff, test/security outputs, runtime checks, and agent handoffs. Classify each as resolved, explicitly accepted debt, justified non-debt/out-of-scope, or blocking. **No iteration closes with hidden or ownerless debt.** Accepted debt needs an accountable owner, evidence, mitigation, closure criteria, review/expiry date, and risk acceptance. Known critical/high security exposure or failed safety gates block release unless the applicable authority explicitly accepts the exact, time-bounded risk under the higher-level policy. Expired debt is re-triaged and never auto-renewed. Tiny tasks stay in the fast lane and do not require extra debt artifacts. Follow [technical debt management](debt-management.md).

### Key Learnings (localized task learnings)

At task close, include a short, clearly labeled learnings section when the work produced durable, non-obvious knowledge, a corrected assumption, a gotcha, a decision, or a reusable workflow lesson. Use the user's language: `## Key Learnings:` in English or `## Aprendizajes clave:` in Spanish (and an equivalent natural heading in another language). Number concise, factual items grounded in evidence from this task; include what changed/was learned and why it matters. Do not invent lessons, repeat the task summary, disclose secrets, or pad the section with generic advice. If the task produced no durable learning, omit the section rather than fabricate one. Where an integrated memory system is available, use its supported passive-capture mechanism; the visible section is still required and is not proof that persistence succeeded.

## Fast lane

For typo/docs-only/obviously local trivial changes: inspect scope → edit → quick relevant check → report. Still preserve unrelated work, use neutral branch names if branching, and do not skip security gates when the change touches a security boundary.
