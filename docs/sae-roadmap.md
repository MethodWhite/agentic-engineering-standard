# SAE delivery roadmap

This roadmap breaks SAE into reviewable phases. Each phase has an acceptance gate. A phase stays open when its evidence is missing, even when its source changes are merged.

## Working setup

- **Canonical source:** this Git checkout, with the public remote `MethodWhite/agentic-engineering-standard`.
- **Codex workspace:** a dedicated Codex Project should point to this local checkout so tasks, context, and phase tracking stay separate from application repositories.
- **CI:** CircleCI is the only CI system for this repository. The checked-in configuration is `.circleci/config.yml`. No GitHub Actions workflow is maintained here.
- **Release boundary:** CI validates source. It has no deploy job, production credentials, mail/DNS changes, or production access.
- **Phase ownership:** the project owner prioritizes and accepts phase gates. A single integrator owns each implementation iteration and its evidence.

## Phases

| Phase | Deliverable | Acceptance gate | Status |
|---|---|---|---|
| 0. Rust foundation and bounded autonomy | Catalog/scaffold baseline, provider-neutral `RuntimeProvider`, mode switching, bounded loop, authority ceiling, evidence report | Rust and Python tests pass; approval and budget stops are tested; no live provider is claimed | Implemented in source; PR #6 is open |
| 1. Project and CI continuity | Dedicated Codex Project linked to this checkout; CircleCI project follows the repo; one CI source of truth | Codex loads repo `AGENTS.md`; CircleCI validates `.circleci/config.yml` and reports green Rust/Python checks on PR and main; no Actions workflow remains | Config added; external activation and Codex Project registration pending |
| 2. Scope adapters and install plans | Explicit project, PC, and auto setup plans with preview, ownership boundaries, and rollback | Fixtures cover clean, existing-user-config, symlink, conflict, and partial-failure cases; output is idempotent and preserves user-owned files | Planned |
| 3. Runtime-provider safety boundary | Provider protocol, per-call timeouts, cancellation, model/token/cost/delegation budgets, redaction, and safe retries | Contract tests prove scope preservation, no privilege increase, timeout/cancel behavior, and no retry around human approval | Planned |
| 4. First safe runtime integration | One reviewed provider exercised against a disposable repository and fake tools | Load-to-outcome fixture passes, including prompt-injection/tool-output boundaries, forbidden actions, audit evidence, and recovery | Planned |
| 5. Skills and MCP selection/install lifecycle | Reviewed catalog choices, provenance records, permission previews, validation, and removal/rollback | No implicit activation; source/hash/license and permission review is recorded; load and removal are exercised in a disposable project | Planned |
| 6. Multi-agent, planning, and memory adapters | Optional, provider-neutral adapters for delegation, planning, and memory | RCTF handoffs preserve scope and uncertainty; one integrator reconciles work; poisoned/stale memory and forged delegation cases are rejected | Planned |
| 7. Platform and release readiness | Linux, Windows, and macOS adapters and a portable release process | Representative fixtures pass on each supported OS; release evidence identifies source, artifact, runtime, backup, rollback, health, and alert paths | Planned |

## Phase 1 activation checklist

The repository configuration is only one part of activation. Complete these account-level steps in the authorized interfaces:

1. Add this exact local checkout as a separate Codex Project and confirm it resolves to the public Git remote above.
2. Connect `MethodWhite/agentic-engineering-standard` to CircleCI and select the repository's `.circleci/config.yml`.
3. Run CircleCI's config validation, then confirm both jobs pass for a pull request and a main-branch commit.
4. After the CircleCI check name is observed, decide whether to require it in branch protection. Do not configure a required status from an assumed or unobserved job name.
5. Keep GitHub Actions disabled for this repo. Do not add a second workflow as a fallback.

This environment can edit and push the repository, but it has no CircleCI project-management connection and no Codex Project-creation operation. Therefore account-level activation cannot be reported as done from this checkout alone.

## Phase closeout

For every phase, link the specification or PR, record commands and exact results, identify the accountable owner, list unresolved boundaries, and state whether the workflow was exercised end to end. Keep unknown or unsafe paths blocked. Do not claim full SAE autonomy until a reviewed runtime provider has passed a representative safe fixture.
