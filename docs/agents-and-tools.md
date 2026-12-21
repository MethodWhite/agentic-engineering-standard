# Agent and tool governance

## Delegation

Delegate only when parallel work has independent, bounded outputs. Every agent receives an RCTF brief, allowed paths/resources, forbidden actions, evidence required and integration owner. Avoid duplicate agents and broad overlapping edits. The orchestrator reconciles results and owns final verification.

## Permission tiers

1. Read-only: inspect code/config/status; no external side effects.
2. Local reversible: edit within approved project, run local tests, install isolated dev dependencies when allowed.
3. Shared-state: push/PR, CI configuration, external APIs, staging; explicit scope and secret hygiene.
4. Production/destructive: deploy, data migration, DNS/mail/identity, deletion, irreversible action; exact authorization, backup/restore evidence, health gates and rollback required.

Do not infer permission from tool availability. Pause only at material ambiguity or a safety gate, not for routine reversible work already authorized.

## Skills and MCPs

- Skills are instructions; MCPs are connected capabilities. Evaluate separately.
- Select by task and threat model, not by popularity or “install everything.” Verify publisher/repository, maintenance, version/digest, license, permissions, data flow, telemetry, auth model, vulnerabilities and rollback.
- Prefer read-only and scoped tools. Never expose production secrets to a general-purpose MCP; do not use global account/API keys when a zone/project-limited token suffices.
- Keep portable policy in plain Markdown and project-specific adapters thin so Codex, OpenCode, Claude, Gemini and other agents can consume the same standard without vendor-prefixed branch names.
- ODD is excluded. GitNexus is excluded. Any integration that reintroduces either is not part of this standard unless the owner explicitly revises the rule.
