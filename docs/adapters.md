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
