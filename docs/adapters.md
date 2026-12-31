# Cross-agent adapters

Keep one canonical policy and thin vendor adapters. Confirm each product's current instruction-file precedence and supported skill/MCP interfaces before rollout; a filename is not universally loaded by every agent.

| Agent/runtime | Typical project instruction surface | Adapter approach |
|---|---|---|
| Codex and many agent tools | `AGENTS.md` | Use repository `AGENTS.md`; Codex can also load user-level instructions. |
| Claude Code | `CLAUDE.md` (also supports shared `AGENTS.md` in current docs/config) | Keep a short `CLAUDE.md` pointer to canonical policy and only Claude-specific commands/permissions. |
| Gemini CLI | `GEMINI.md` context files | Add a short pointer/import to canonical docs plus Gemini-specific tool rules. |
| OpenCode | `AGENTS.md`, `opencode.json`/`opencode.jsonc`, skills/plugins depending on version | Keep repo instructions portable; configure providers/tools separately and validate loaded context. |
| GitHub Copilot | `.github/copilot-instructions.md` and supported scoped instruction files | Pointer and narrowly scoped IDE instructions only. |

For agents without shared-file support, generate/sync a thin adapter from this source and test that it is actually loaded. Avoid automatic installers that overwrite user-edited config; preview, back up, scope, and verify. Do not duplicate large policy blocks.

## Global versus project scope

- Global policy defines common workflow, safety and branch rules.
- Project files add stack, commands, architecture, domain and explicit exceptions; they may strengthen but must not silently weaken global security/owner constraints.
- Tool configs define runtime integration and permissions, not the canonical process.

References: Codex AGENTS guide https://developers.openai.com/codex/guides/agents-md ; Claude Code memory/instructions https://code.claude.com/docs/en/memory ; Gemini CLI configuration https://github.com/google-gemini/gemini-cli/blob/main/docs/reference/configuration.md ; OpenCode rules https://opencode.ai/docs/rules/ ; GitHub Copilot custom instructions https://docs.github.com/en/copilot/customizing-copilot/adding-repository-custom-instructions-for-github-copilot.


## Mandatory task-start bootstrap

A pointer alone is insufficient: each agent must load the policy content itself. On every new task/chat, the agent should read `README.md`, `docs/workflow.md`, `docs/not-our-workflow.md`, and `docs/security.md` from the configured canonical checkout (or fetch/read the public repository if not locally available) before taking action. Then load relevant detail docs and construct RCTF for substantial work. The agent must not ask the owner to repeat this requirement. If policy cannot be loaded, it must not make code/config/production changes and must state the blocker. It must distinguish “policy loaded” from “policy complied with.”

Global adapter changes take effect only in sessions that load/reload them; start a fresh session after installing/updating an adapter and verify which instruction files the agent loaded.

For production work, every adapter should direct the agent to the same tool-neutral release gate: create/fill `templates/release-evidence.json`, run `python3 scripts/check_release_evidence.py <file>`, and independently inspect runtime evidence. The checker uses only the Python standard library so Codex, OpenCode, Claude Code, CI, or a human operator can run it; vendor adapters must not replace the canonical gate with a weaker success claim. If a runtime cannot run Python, validate the same manifest fields manually and record why the checker was unavailable.

## User-facing closeout and learnings

Agents should answer in the user's language and, when a task yields durable learning, end with a numbered learnings section (`Key Learnings` in English, `Aprendizajes clave` in Spanish, or a natural equivalent). Keep it short and evidence-based; omit it when there is genuinely nothing durable to capture. If passive memory capture is available, invoke it separately and report failures honestly—the visible section and persistent memory are distinct outputs.
