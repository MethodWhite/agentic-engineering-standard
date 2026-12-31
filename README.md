# Agentic Engineering Standard

A portable, low-friction workflow for human + AI-agent software work. This repository is the public, tool-neutral source of truth for MethodWhite's engineering workflow.

## Start here

Every agent must load the global rules at the start of each task, choose the smallest applicable skill profile, and verify that it actually loaded the required instructions. For substantial work, use an RCTF brief: **Role, Context, Task, Format**. See the [full workflow](docs/workflow.md), [cross-agent bootstrap rules](docs/adapters.md), [context engineering guide](docs/context-engineering.md), and the [Rust SAE Bootstrap](docs/sae-bootstrap.md).

## Non-negotiables

- **Specify non-trivial changes** with SDD: intent, acceptance evidence, boundaries, risks and rollback—proportionate to the task.
- **Test behavior where feasible** with TDD (red → green → refactor); use BDD/ATDD examples for user-visible and cross-role behavior.
- **Apply security and privacy throughout**, including negative authorization tests and risk-based review—not only at the end.
- **Bound agent authority**: least privilege, explicit scope, traceable evidence and human gates for high-impact or irreversible actions.
- **Use neutral Git branches** such as `feature/<slug>`, `fix/<slug>`, `secure/<slug>`, `docs/<slug>`, `chore/<slug>` and `release/<version>`. Never prefix branches with a tool or agent name (`codex/`, `opencode/`, etc.).
- **Organize deployment files deliberately**: use the `deployment-operations` profile for live server path/layout/cleanup work; inventory service references and keep source, secrets, durable state, backups, and runtime artifacts separate.
- **Prove the deployed artifact is the one you tested**: for production, record source identity, artifact digest, observed runtime digest/health, backup, rollback, and alert-path evidence in `templates/release-evidence.json`; validate its structure with `python3 scripts/check_release_evidence.py <file>`.
- **Exclude ODD** (Organic-Driven Development) by owner preference because it has harmed rather than improved this workflow, and **exclude GitNexus**.
- **Close with zero hidden, ownerless, or unbounded technical debt**, rather than promising that debt can never arise. Use proportionate tracking and time-bounded risk acceptance for exceptions.
- **Do not declare an iteration complete without validation** of the changed path: load, exercise, observe and verify it; report exact evidence and gaps.

## Minimum workflow

1. Load the global policy and relevant project instructions; preserve project/client boundaries.
2. Classify risk and define acceptance criteria; create a proportionate plan/RCTF for non-trivial work.
3. Select the methods and reviewed skills/tools that actually fit; avoid installing everything.
4. Implement in a neutral branch with tests and least privilege; delegate only bounded independent work.
5. Verify the real changed workflow, review security/failure paths, and retain rollback evidence where relevant.
6. Report commands, results, limitations and localized **Key Learnings / Aprendizajes clave** when durable lessons exist.

A passing CI run, skill coverage check, installed MCP, or agent assertion alone is not proof that the end-to-end workflow works.

## Method selection

SDD and evidence-based verification are the backbone for non-trivial agent work. TDD is the implementation loop where behavior can be tested. RCTF structures substantial task briefs. Other methods are complementary and chosen by need—not a mandatory stack or universal taxonomy. The catalog covers ADD, EDD, PDD, CDD, SkDD, HDD, MDD, GDD, VDD, BgDD, DDD, ATDD and BDD. Their working definitions and cautions (including overloaded acronyms) live in the [method landscape](docs/method-landscape.md); spell out ambiguous terms on first use in each project.

Examples: DDD when domain language/invariants are complex; ADD when quality attributes drive architecture; BDD/ATDD for stakeholder workflows; hypothesis/evidence-driven approaches where uncertainty or measurable claims matter. Do not count aliases as separate methods or require every `*-driven` practice on every task.

## Security, skills and MCPs

Security applies to both the AI-assisted engineering environment (agents, skills, MCPs, instructions, permissions and CI) and any shipped agentic product; do not conflate them. Review skills and MCP servers as separate supply-chain/capability risks. MCP use requires a task need, least privilege, source/config review, runtime validation, negative tests, monitoring and rollback. See [security gates](docs/security.md), [MCP lifecycle governance](docs/mcp-governance.md), [agent/skill governance](docs/agents-and-tools.md), and the [task-aware skill registry](skills/registry.json).

## Reference map

- [Standard workflow and completion gates](docs/workflow.md)
- [Technical debt and iteration-close policy](docs/debt-management.md)
- [Accepted technical debt record template](templates/technical-debt.md)
- [Development-method landscape](docs/method-landscape.md)
- [Security and failure-review gates](docs/security.md)
- [MCP lifecycle and operational record](docs/mcp-governance.md) · [record template](templates/mcp-server-record.md)
- [Agent, skill and tool governance](docs/agents-and-tools.md) · [skill catalog](docs/skills-catalog.md)
- [Context routing and freshness](docs/context-engineering.md) · [optional project context map](templates/CONTEXT.md)
- [Reusable agent profile template](templates/agent-profile.md)
- [Cross-agent adapters and task-start bootstrap](docs/adapters.md)
- [SAE Bootstrap CLI and adoption roadmap](docs/sae-bootstrap.md) · [phased SAE delivery plan](docs/sae-roadmap.md) · [autonomous orchestration loop](docs/sae-auto-orchestration.md) · [Rust crate](sae/README.md) · [capability catalog](sae/catalog.tsv)
- [Branch policy](docs/git-branches.md) · [excluded practices](docs/not-our-workflow.md)
- [RCTF task template](templates/RCTF-task.md) · [skill readiness registry](skills/registry.json)
- [Production release evidence template](templates/release-evidence.json) · [release evidence validator](scripts/check_release_evidence.py)
- [Blameless incident review template](templates/incident-review.md)
- [Research sources](SOURCES.md)

This is a living workflow standard, not a claim of certification or universal adoption. Projects adopt it proportionately. Publishing the standard does not automatically install tools or modify other projects; each runtime and project must load and validate its adapter.
