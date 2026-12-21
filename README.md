# Agentic Engineering Standard

A portable, low-friction engineering workflow for human + AI-agent software work. This repository is the public, tool-neutral source of truth for the MethodWhite project workflow.

## Non-negotiables

- SDD (specification-driven development) for non-trivial changes; right-size artifacts rather than create ceremony.
- RCTF (Role, Context, Task, Format) for agent task briefs and delegation.
- TDD where behavior can be tested: red → green → refactor. BDD/ATDD examples define user-visible acceptance where useful.
- DDD when domain complexity justifies explicit domain language, boundaries, and invariants; it is not a mandatory folder structure.
- Security and privacy are lifecycle gates, not a final scan. Include negative/authorization tests and risk-based AppSec review.
- Agentic engineering: bounded tasks, least privilege, traceable evidence, independent review when risk warrants it, human approval for irreversible/high-impact operations.
- Portable, neutral Git branches: `feature/<slug>`, `fix/<slug>`, `secure/<slug>`, `docs/<slug>`, `chore/<slug>`, `release/<version>`. Never prefix with tool/agent names (`codex/`, `opencode/`, etc.).
- ODD is explicitly excluded. GitNexus is explicitly excluded.

## Workflow

See [the standard workflow](docs/workflow.md), [method landscape](docs/method-landscape.md), [security gates](docs/security.md), [MCP lifecycle and operations](docs/mcp-governance.md), [branch policy](docs/git-branches.md), [agent/MCP and skill policy](docs/agents-and-tools.md), [cross-agent adapters](docs/adapters.md), [anti-patterns](docs/not-our-workflow.md), and the [skill catalog](docs/skills-catalog.md) and [readiness check](skills/registry.json). Security explicitly distinguishes coding-agent supply chain (skills/MCP) from agentic products and references current OWASP Agentic 2026, CSA MAESTRO, MITRE ATLAS, NIST/CAISI, MCP security guidance and allied-agency guidance.

This is a living standard, not an assertion that every named framework is universally required. Projects adopt only the smallest method/tool set that provides evidence for their risks and requirements.

## Status

Initial researched draft, 2026-12-21. It needs project-by-project rollout; publishing this repository does not modify any other project automatically.
