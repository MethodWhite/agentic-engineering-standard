# Agent-facing entry point

This repository is the tool-neutral engineering standard. At the start of every task/chat, load this repository’s `README.md`, `docs/workflow.md`, `docs/not-our-workflow.md`, and `docs/security.md` before acting. For non-trivial work, also load the relevant method, branch, agent/MCP, adapter, and RCTF template docs. Do this autonomously; do not wait for the owner to remind you. If these files cannot be read, do not make code/config/production changes; explain the missing policy context. Do not claim compliance unless the files were actually loaded. Use `templates/RCTF-task.md` for substantial task briefs/delegation. Use `docs/method-landscape.md` to choose a proportionate method; do not impose every method/framework.

Mandatory owner constraints: ODD excluded; GitNexus excluded; never put agent/tool names in branch prefixes; never store production credentials here. Security review is a lifecycle gate. Preserve project and client boundaries. Report only checks actually run.

The same core applies across agents. Use a thin native adapter (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, OpenCode instructions/config, etc.) only to point at these rules and describe tool-specific mechanics. Do not fork policy text into inconsistent copies.
