# Agent and tool governance

## Delegation

Choose parallelism by expected value. Independent workstreams, distinct expertise, or a useful adversarial review can justify it. Do not delegate trivial work, add agents to meet a quota, or create more coordination cost than expected benefit.

Delegate only when parallel work has independent, bounded outputs. Every agent receives an RCTF brief, allowed paths/resources, forbidden actions, acceptance evidence, output format, and one accountable integrator. Partition files or worktrees and agree before crossing boundaries. Avoid duplicate agents and broad overlapping edits.

Every handoff includes changed paths or read-only scope, commands and results, handoff evidence, limitations, and unresolved findings. The **one accountable integrator** reconciles handoffs, records accepted debt in the canonical tracker, and **independently verifies delegated claims** before final reporting. Agent assertions, summaries, and green subtask tests do not transfer final accountability. Production, external shared-state, secrets, and destructive actions retain their explicit authorization gates.

See [technical debt management](debt-management.md) for iteration-close and deferred-work criteria.

## Permission tiers

1. Read-only: inspect code/config/status; no external side effects.
2. Local reversible: edit within approved project, run local tests, install isolated dev dependencies when allowed.
3. Shared-state: push/PR, CI configuration, external APIs, staging; explicit scope and secret hygiene.
4. Production/destructive: deploy, data migration, DNS/mail/identity, deletion, irreversible action; exact authorization, backup/restore evidence, health gates and rollback required.

Do not infer permission from tool availability. Pause only at material ambiguity or a safety gate, not for routine reversible work already authorized.

## Skills and MCPs

- Skills are instructions; MCPs are connected capabilities. Evaluate separately.
- MCP servers follow the full lifecycle in [MCP governance](mcp-governance.md); the `mcp` skill profile is review/build guidance, not an allowlist or permission grant. Record each enabled server with the [MCP server record](../templates/mcp-server-record.md).
- Select by task and threat model, not by popularity or “install everything.” Verify publisher/repository, maintenance, version/digest, license, permissions, data flow, telemetry, auth model, vulnerabilities and rollback.
- Prefer read-only and scoped tools. Never expose production secrets to a general-purpose MCP; do not use global account/API keys when a zone/project-limited token suffices.
- Keep portable policy in plain Markdown and project-specific adapters thin so Codex, OpenCode, Claude, Gemini and other agents can consume the same standard without vendor-prefixed branch names.
- ODD is excluded. GitNexus is excluded. Any integration that reintroduces either is not part of this standard unless the owner explicitly revises the rule.

## Skill portfolio review (selection, not blanket install)

The Agent Skills format (agentskills.io) provides portability; it does not certify safety. Use a small reviewed portfolio selected by capability:

- **Vendor/agent official catalogs**: Anthropic `anthropics/skills` and OpenAI `openai/skills` for their supported agent/product tasks; treat these as source-owned references, not universal security validation.
- **Security-focused**: evaluate Red Hat Product Security `prodsec-skills` and Semgrep `skills` for relevant secure coding; Semgrep labels its skill collection beta/generated from rules, so pair it with actual analyzers and tests.
- **Agent-specific security**: use OWASP `secure-agent-playbook` and OWASP Agentic Skills Top 10 (AST10) as reference/checklist; assess their project maturity and pin revisions.
- **Workflow and engineering quality**: Superpowers for TDD/debug/review practices; Gentleman-Skills for selected curated/community workflows; Vercel's `agent-skills` for applicable frontend practices. Do not assume every skill in a collection is relevant or independently reviewed.

A candidate is admitted only after: source/provenance/license check; maintenance/release check; content and script inspection; referenced URL/dependency review; capability/permission mapping; behavior test in a disposable project; cross-platform adapter check; owner and version pin. Reject if it requests secrets, unrestricted shell/network, hidden side effects, mutable remote instructions without pinning, or conflicts with owner policy. Re-review updates and remove skills that are stale or unused.

Do not treat installs/download counts, stars or an author's reputation as evidence of secure behavior. Public registries are a supply-chain channel; use them as discovery only, then verify from the canonical source.

## Automatic skill readiness and acquisition

Before non-trivial work, select the smallest applicable profile from `skills/registry.json` and run `python3 scripts/check-skill-coverage.py --profile <profile>`. Profiles distinguish normal software change, security review, agentic product, multi-agent system, MCP work, and React frontend work. Do not install skills irrelevant to the current task.

Owner standing authorization: when a required, relevant skill is missing, autonomously obtain the exact upstream skill from the registry, review provenance/license/content/scripts/references first, install only that skill and required supporting references into a shared compatible skill root, record source commit and SHA-256, then verify that the current agent can load it. Never pipe remote content to a shell. If a source/license is unclear, a skill requires unsafe permissions, or a platform needs credential/admin authorization, do not silently bypass it; use safe available guidance and report the precise blocker. If the skill is available, load its `SKILL.md` before acting; presence alone is not use.

The coverage script is a local readiness check, not a security scanner and not proof that a client loaded a skill. Confirm the active agent's effective skill list/context when practical. Then exercise the relevant skill/workflow on a safe representative fixture and verify the resulting evidence; merely installing or reading a skill is not an end-to-end test. For instruction-only skills, execute the prescribed procedure against the fixture (do not run bundled code blindly). If a real workflow or monitoring path cannot be exercised safely, label it **not validated** and keep the iteration open. Update the registry only after a source review; pin revisions and re-review changed content. See [the curated skill registry](skills/registry.json) for exact canonical paths and selection notes.

No task/iteration may be reported as complete from file presence, skill-coverage output, CI configuration, or an agent's assertion alone. Independently verify the changed path from activation/load through expected outcome, including material failure paths and monitoring/alert behavior when those are in scope. Capture commands, results, observation window, and limitations in the report. Keep the depth proportional: validate the changed workflow, not unrelated systems.

## Context and skill routing

Use [context engineering](context-engineering.md) to keep project orientation, task state, procedures, agent authority, and persistent memory in distinct layers. `AGENTS.md` is the actionable entrypoint. Add `CONTEXT.md` only when an evidence-backed project map reduces repeated navigation; do not require it for every repository.

For skill selection, route by task, risk, and touched paths. Resolve the skill to its exact canonical `SKILL.md` path and pass that path to isolated delegates. The delegate must load the full selected skill and needed references before work. Do not route every skill to every agent and do not substitute a compact paraphrase when the authoritative skill file is accessible.

An agent profile describes a recurring role, scope, allowed tools, prohibited actions, required skills, and output contract. It is optional and does not grant authorization. A skill describes a conditional procedure and may be used by different profiles. Keep native per-agent settings as thin adapters to the shared policy. Avoid creating role files for one-off tasks.
