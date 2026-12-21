# Standard workflow

## 0. Intake (RCTF)

Every non-trivial task brief states:

- **Role**: capability/persona required, not a vendor identity.
- **Context**: project, branch, constraints, prior evidence, out-of-scope systems.
- **Task**: concrete objective and acceptance criteria.
- **Format**: artifacts, tests, report, commit/PR expectations.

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

### Iteration validation gate (including agent skills and workflow changes)

An iteration is not complete merely because files were installed, instructions were written, coverage is green, or an agent says it followed them. Before closing a change that introduces or changes a skill, adapter, workflow, automation, or CI path:

1. **Load**: confirm the active runtime can discover and read the intended skill/instructions (not just that a file exists on disk).
2. **Exercise**: run the actual applicable workflow on a bounded, representative task or safe fixture. For instruction-only skills, “run” means follow their prescribed steps against that fixture and capture the resulting evidence; do not execute arbitrary bundled code as a substitute.
3. **Observe**: check expected intermediate and final behavior, including failure/negative paths where material. For ongoing services or monitoring, observe health over the declared window or perform a bounded simulation that exercises detection, alerting, recovery/acknowledgment and cleanup; one successful start is not proof of monitoring.
4. **Verify**: run automated checks and inspect outputs/diffs independently. State exact commands/results and limits. If the workflow cannot safely be exercised, mark it **not validated**, explain the concrete blocker and leave the iteration open rather than claiming completion.

Use proportionate fixtures and avoid production side effects or real secrets. The gate validates the end-to-end path that changed; it does not require replaying every unrelated workflow on every small task.

High-risk changes receive an independent review focused on spec compliance, code quality and security. Parallel agents are optional and risk/value-based, with non-overlapping RCTF briefs and a single integrator.

## 6. Integrate and release

Commit reviewable units with conventional, meaningful messages. CI must pass before merge/release. Deploy progressively (staging/canary where available), observe health, and keep a tested or explicitly verified rollback. Human approval is required for production/destructive actions unless a separate explicit standing authorization covers the exact action.

## 7. Close the loop

Update specs/runbooks/ADRs only when the durable truth changed. Record evidence, known gaps, residual risks, and next step. Close the iteration only after the applicable workflow-validation gate above passes. Do not add process artifacts for a trivial edit.

### Key Learnings (localized task learnings)

At task close, include a short, clearly labeled learnings section when the work produced durable, non-obvious knowledge, a corrected assumption, a gotcha, a decision, or a reusable workflow lesson. Use the user's language: `## Key Learnings:` in English or `## Aprendizajes clave:` in Spanish (and an equivalent natural heading in another language). Number concise, factual items grounded in evidence from this task; include what changed/was learned and why it matters. Do not invent lessons, repeat the task summary, disclose secrets, or pad the section with generic advice. If the task produced no durable learning, omit the section rather than fabricate one. Where an integrated memory system is available, use its supported passive-capture mechanism; the visible section is still required and is not proof that persistence succeeded.

## Fast lane

For typo/docs-only/obviously local trivial changes: inspect scope → edit → quick relevant check → report. Still preserve unrelated work, use neutral branch names if branching, and do not skip security gates when the change touches a security boundary.
