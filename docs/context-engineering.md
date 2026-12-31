# Context engineering for agentic work

Give an agent the smallest trustworthy context set that lets it act correctly. Keep the repository, its tests, and its reviewed artifacts as the project record. Treat context files as a map to that record, not a replacement for it.

## Quick path

1. Load applicable owner/global and project `AGENTS.md` instructions.
2. Read a project `CONTEXT.md` only when the project maintains one.
3. Identify authoritative files and current state for the task. Verify volatile or high-impact facts at their source.
4. Select the smallest applicable skill set. Read each selected `SKILL.md` and only its needed references.
5. For substantial or delegated work, include relevant paths, scope, evidence, and exact skill paths in the RCTF brief.
6. Record durable changes in their canonical project artifact. Update context maps when the map itself became stale.

Do not load every skill, agent profile, memory, or project document by default. There is no universal file taxonomy or fixed context-token quota. Start with the active runtime's discovery rules and measure usefulness against task outcomes.

## Context layers

| Layer | Owns | Load rule |
|---|---|---|
| User/organization policy | Durable security, workflow, authority, and response rules | Always load in the runtime that supports it. Keep project adapters thin. |
| `AGENTS.md` and native adapters | Actionable repository instructions, boundaries, commands, and links to deeper guidance | Load by the runtime's documented precedence. Root files set shared rules. Nested files add only subtree-specific guidance. |
| Project `CONTEXT.md` | Stable orientation, domain terms, architecture map, sources of truth, and where to look | Optional. Add when repeated onboarding or a multi-domain repository makes a short map valuable. |
| Skills | Conditional procedures and specialized knowledge | Discover by metadata, select by task and touched surface, then load the complete selected skill and needed references. |
| Agent profiles | Reusable role, authority, tools, scope, and output contract | Define only for recurring roles using the optional [profile template](../templates/agent-profile.md). Profiles do not grant permissions beyond the user/runtime. |
| Task artifacts | Current objective, accepted criteria, decisions, progress, tests, handoffs, and blockers | Use the existing issue/spec/plan/closeout record. For large resumable work, keep one current task state there. |
| Persistent memory | Searchable, cross-session durable discoveries and decisions | Optional. Use for continuity, label uncertainty/staleness, and verify against current repository or runtime evidence. |

### Keep file responsibilities distinct

- `AGENTS.md` says **how the agent must work here** and points to sources. It should not become a repository encyclopedia or a transcript.
- `CONTEXT.md` says **what this project is and where its truth lives**. It should not redefine authority, duplicate workflow policy, or claim volatile runtime state without an evidence source and check time.
- A skill says **how to perform a conditional procedure**. An agent profile says **which role acts, with which scoped capabilities and output contract**.
- A task record says **what is currently being done and what remains**. Persistent memory helps retrieve prior durable information but is not a live task tracker.

Do not add `CONTEXT.md` when the README and existing architecture docs already provide a clear route. Do not create a second tracker, a parallel agent registry, or copied skill summaries just to satisfy this document.

## Routing and ordering skills

Use this selection order:

1. Match the current task and intended actions, including review, production, security, and delegation duties.
2. Prefer the project-specific skill when it governs the changed surface; then add only the applicable global skills.
3. Load mandatory security/release skills for the risk tier before implementation. Do not let a broad coding skill suppress them.
4. Resolve each selection to its canonical, exact `SKILL.md` path and review status. Read supporting files only when that skill step needs them.
5. Give each delegate the exact skill paths it must load. Do not paraphrase a skill in a handoff when the full source is accessible.

The standard's [`skills/registry.json`](../skills/registry.json) is the reviewed source/profile catalog for acquisition and coverage. It is not proof that a runtime discovered a skill and is not a generated index of every skill installed on a workstation.

### Skill index

For projects with enough skills that routing becomes unreliable, maintain one generated or mechanically checked project-local skill index containing each skill's name, full trigger description, scope, exact path, and source/revision. Refresh it whenever skills are added, removed, renamed, or moved. Keep full `SKILL.md` files authoritative. Avoid maintaining duplicate hand-written catalogs.

## Project context map

When a project needs `CONTEXT.md`, use [`templates/CONTEXT.md`](../templates/CONTEXT.md) as a starting point. Prefer concise links to authoritative sources and exact repository paths over copied explanations. Include only stable knowledge that materially reduces repeated exploration.

For material decisions, link the ADR/spec/issue that owns the decision. For commands, point to the tested script or CI job. For facts that change over time, state the evidence source and when it was last checked, or link to a live status mechanism. Mark unknowns as unknown. Do not turn assumptions, generated summaries, model output, or old memory into verified fact.

Review the map when architecture, domain boundaries, primary commands, data ownership, security invariants, or source-of-truth paths change. If the change does not affect orientation, leave `CONTEXT.md` alone.

## Delegation and resumable state

An isolated agent cannot rely on the orchestrator's unshared memory or open files. Give it a bounded RCTF brief containing verified context, exact editable/read-only paths, forbidden actions, acceptance evidence, required skill paths, dependencies, and output format. Assign non-overlapping write surfaces or isolated worktrees. The integrator retains responsibility for context reconciliation and closeout.

For long tasks, store progress in the project's existing issue, spec, plan, or closeout record. Preserve the objective, decisions with evidence, completed checks, exact current state, blockers, and next action. Do not make `CONTEXT.md` a running log. On resume, reconcile the saved state with Git status, current files, and fresh test/runtime evidence before acting.

## Memory and freshness

Persistent memory may store durable project decisions, discoveries, fixes, and conventions when the user has an authorized memory system. Scope it to the verified project. Never store credentials, unnecessary personal data, or unreviewed production output. Record enough provenance to find the source artifact.

Memory is not the source of truth for code, configuration, permissions, production state, or current task status. Verify it against the repository or authoritative system. If a note is marked stale, conflicts with evidence, or belongs to an ambiguous project, do not silently rely on it. Resolve or surface the discrepancy. Memory writes are useful only when something durable and non-obvious was learned.

## Improve the harness from evidence

Repeated agent failure is a signal to inspect the working environment, not an instruction to keep prompting harder. When a material task fails or needs repeated human correction:

1. Capture the exact failed behavior and task context without secrets.
2. Classify the cause as missing/stale context, unclear requirement, capability gap, missing test/feedback, integration defect, or model/reasoning error. A capability gap can be a missing tool, an unsafe permission boundary, an absent test harness, or unavailable observability.
3. Change the smallest authoritative layer: project map, instruction, skill, test, lint/structural check, tool boundary, or task handoff.
4. Add a regression or contract check when the failure can be stated mechanically.
5. Re-run the representative workflow and verify the changed path. Record unresolved causes as owned, bounded debt or a blocker.

Do not promote a one-off prompt correction into global policy without a reproducible, broadly applicable reason. Do not add stricter prose when an executable check can protect the invariant more reliably.

## Review checklist

- [ ] The agent can find the authoritative files and current task state without loading unrelated material.
- [ ] Each instruction is in the right layer and is not duplicated elsewhere.
- [ ] Skills are selected by task, risk, project scope, and verified path.
- [ ] Delegates receive the needed context and capabilities explicitly.
- [ ] Volatile context has a source and freshness check; unknowns are not written as facts.
- [ ] Memory is project-scoped, privacy-safe, and verified before use.
- [ ] Repeated failures are translated into tested environment improvements when practical.

## Sources and limits

This guide combines interoperable file-based instructions with on-demand skill loading. The [Agent Skills specification](https://agentskills.io/home) describes discovery, activation, and execution as progressive disclosure. The [Gentle-AI skill registry documentation](https://github.com/Gentleman-Programming/gentle-ai/blob/main/docs/skill-registry.md) provides a project-local exact-path index and delegation flow; this standard borrows that routing pattern without adopting ODD, its installer, or its tool-specific registries. Its [skill style guide](https://github.com/Gentleman-Programming/gentle-ai/blob/main/docs/skill-style-guide.md) is useful for keeping skills actionable and references local.

OpenAI's [harness engineering account](https://openai.com/index/harness-engineering/) describes repository knowledge as a system of record, a navigable map instead of a giant instruction manual, and turning missing agent capabilities into legible, enforceable feedback. The [MSR 2026 context-file study](https://doi.org/10.1145/3793302.3793350) found substantial variation and no established content structure in its preliminary study of 466 open-source projects. Therefore this template is a local convention, not a universal `CONTEXT.md` standard. Treat vendor and community guidance as inputs to test against project outcomes, not proof that a particular layout improves every agent.
