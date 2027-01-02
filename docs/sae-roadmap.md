# SAE delivery roadmap

This roadmap breaks SAE into reviewable phases. Each phase has an acceptance gate. A phase stays open when its evidence is missing, even when its source changes are merged.

## Working setup

- **Canonical source:** this Git checkout, with the public remote `MethodWhite/agentic-engineering-standard`.
- **Codex workspace:** a dedicated Codex Project should point to this local checkout so tasks, context, and phase tracking stay separate from application repositories.
- **CI:** CircleCI is the only CI system for this repository. The checked-in configuration is `.circleci/config.yml`, and its executor images use verified multi-architecture digests. No GitHub Actions workflow is maintained here.
- **Release boundary:** CI validates source. It has no deploy job, production credentials, mail/DNS changes, or production access.
- **Phase ownership:** the project owner prioritizes and accepts phase gates. A single integrator owns each implementation iteration and its evidence.

## Phases

| Phase | Deliverable | Acceptance gate | Status |
|---|---|---|---|
| 0. Rust foundation and bounded autonomy | Catalog/scaffold baseline, provider-neutral `RuntimeProvider`, mode switching, bounded loop, authority ceiling, evidence report | Rust and Python tests pass; approval and budget stops are tested; no live provider is claimed | Implemented in source; PR #6 is open |
| 1. Project and CI continuity | Dedicated Codex Project linked to this checkout; CircleCI project follows the repo; one CI source of truth | Codex loads repo `AGENTS.md`; CircleCI validates `.circleci/config.yml` and reports green Rust/Python checks on PR and main; no Actions workflow remains | CircleCI passed twice on the PR branch and both contexts are required on `main`; Codex Project registration and a main-branch run remain |
| 2. Scope adapters and install plans | Explicit project, PC, and auto setup plans with preview, ownership boundaries, rollback, and provider-neutral integration layer | Fixtures cover clean, existing-user-config, symlink, conflict, and partial-failure cases; provider selection is independent from the SAE core; output is idempotent and preserves user-owned files | Planned |
| 3. Runtime-provider safety boundary | Provider protocol, cooperative per-call deadlines/cancellation, controller call and delegation budgets, model/token/cost budgets, redaction, and safe retries | Contract tests prove scope preservation, no privilege increase, cooperative deadline/cancel/delegation behavior, and no retry around human approval | In progress. Cooperative context, post-return deadline checks, bounded controller-to-provider call count and delegation reservations, default provider-error redaction, and explicitly bounded planning retries are implemented in source. Provider enforcement of cooperative reservations, hard interruption, provider-internal model/token/cost budgets, secure diagnostic-sink policy, and mutation-safe retry guarantees remain open |
| 4. First safe runtime integration | One reviewed provider exercised against a disposable repository and fake tools | Load-to-outcome fixture passes, including prompt-injection/tool-output boundaries, forbidden actions, audit evidence, and recovery | Planned |
| 5. Skills and MCP selection/install lifecycle | Reviewed catalog choices, provenance records, permission previews, validation, and removal/rollback | No implicit activation; source/hash/license and permission review is recorded; load and removal are exercised in a disposable project | Planned |
| 6. Multi-agent, planning, and memory adapters | Optional, provider-neutral adapters for delegation, planning, and memory | RCTF handoffs preserve scope and uncertainty; one integrator reconciles work; poisoned/stale memory and forged delegation cases are rejected | Planned |
| 7. Platform and release readiness | Linux, Windows, and macOS adapters and a portable release process | Representative fixtures pass on each supported OS; release evidence identifies source, artifact, runtime, backup, rollback, health, and alert paths | Planned |

## Guided alternatives and installation model

SAE should help the operator choose capabilities that fit the current project's host and trust boundaries. It can explain a managed service and a self-hosted option such as Forgejo, then build a target-specific preview for the selected path. **Forgejo is a self-hosted Git-forge option**, recorded in the catalog as `candidate-review`. The reference is pinned to the v18.0 installation docs. It must stay opt-in until its current release, license, container image, storage, network exposure, identity, backup, and upgrade path have been reviewed for the target.

The guide handles each install/configuration action as a separate, inspectable step:

1. Detect relevant local tools and project signals without collecting credentials.
2. Explain compatible options, trade-offs, required ports/storage, data flow, maintenance, and exit path.
3. Preview exact files, commands, permissions, and external effects for the chosen option.
4. Apply only reversible local changes within the granted mode. Stop for secrets, shared-state, production, firewall, DNS, or destructive actions until the exact approval gate is met.
5. Verify the installed version, configuration, effective runtime behavior, and failure path.
6. Provide a tested rollback or removal plan and preserve state/data unless deletion is separately approved.

Git hosting and continuous integration are separate choices. Forgejo does not imply Forgejo Actions. CircleCI remains a separate CI choice for this repository, and no GitHub Actions workflow is maintained here. A later phase may add reviewed CI options to the capability catalog without activating them automatically.

The **provider-neutral integration layer** should make connection setup straightforward across GitHub, GitLab, Forgejo, and Bitbucket, plus separately selected CI providers such as CircleCI, GitLab CI, Jenkins, or Buildkite. These are candidate examples, not claims that connectors already exist. The core consumes a stable adapter contract, while each provider adapter owns its API version, auth flow, permission mapping, webhook/event shape, rate limits, retry rules, and capability validation.

The **CI provider is selected per project**. SAE should present options supported by reviewed adapters, explain what each provider can and cannot do, and **generate only the workflow for the selected provider**. It should not create workflows for every detected vendor. CircleCI is selected for the standard repository only. **Do not create GitHub Actions here**. Other SAE projects may choose a different reviewed provider when their owner selects it.

An integration wizard should read the configured Git remote and ask only when the provider or desired operation is ambiguous. It should compare supported actions, show required permissions and data flows, and offer a least-privilege connection path. Credentials stay in the OS or provider credential store. There must be **no token in repository files, prompts, or logs**. Read access, branch writes, PR creation, CI triggering, status reporting, and deployment access are distinct permissions. A connection for source review cannot silently gain write or production capabilities. Each provider needs a disposable fixture that exercises connection, denial, retry, revocation, and the exact requested operation.

## Phase 1 activation checklist

- [ ] Add this exact local checkout as a separate Codex Project and confirm it resolves to the public Git remote above. This checkout's Codex integration does not expose a Project-creation operation.
- [x] Connect `MethodWhite/agentic-engineering-standard` to CircleCI and select `.circleci/config.yml`.
- [x] Observe two passing PR pipelines, with both `rust-quality` and `python-quality` successful.
- [x] Protect `main` with strict required statuses `ci/circleci: python-quality` and `ci/circleci: rust-quality`. No pull-request review requirement was added in this change.
- [x] Remove the GitHub Actions workflow from this repository. Other projects choose their CI provider independently through SAE's reviewed adapter catalog.
- [ ] Observe a successful `main`-branch pipeline after the PR is merged.

The current PR branch has passing CircleCI evidence and `main` now requires both exact CircleCI contexts before merge. The separate Codex Project and a post-merge main-branch run remain open phase gates.

## Phase closeout

For every phase, link the specification or PR, record commands and exact results, identify the accountable owner, list unresolved boundaries, and state whether the workflow was exercised end to end. Keep unknown or unsafe paths blocked. Do not claim full SAE autonomy until a reviewed runtime provider has passed a representative safe fixture.
