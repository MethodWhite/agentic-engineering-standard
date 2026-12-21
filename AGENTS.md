# Agent-facing entry point

This repository is the tool-neutral engineering standard. Before non-trivial work, read `docs/workflow.md`, `docs/security.md`, and the task brief template in `templates/RCTF-task.md`. Use `docs/method-landscape.md` to choose a proportionate method; do not impose every method/framework.

Mandatory owner constraints: ODD excluded; GitNexus excluded; never put agent/tool names in branch prefixes; never store production credentials here. Security review is a lifecycle gate. Preserve project and client boundaries. Report only checks actually run.

The same core applies across agents. Use a thin native adapter (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, OpenCode instructions/config, etc.) only to point at these rules and describe tool-specific mechanics. Do not fork policy text into inconsistent copies.
