# Skill catalog and acquisition links

This is the human-readable index. The machine-readable profiles and exact pinned URLs are in [`../skills/registry.json`](../skills/registry.json). Pin reviews to the commit shown there; re-check the upstream repository and license before refresh.

## Baseline engineering

- [TDD — Superpowers](https://github.com/obra/Superpowers/blob/522986dabe61efd8bee711a6ffe30df679cf6195/skills/test-driven-development/SKILL.md) (MIT): use for behavior-changing code; adapt to this standard's proportionate exceptions.
- [Systematic debugging — Superpowers](https://github.com/obra/Superpowers/blob/522986dabe61efd8bee711a6ffe30df679cf6195/skills/systematic-debugging/SKILL.md) (MIT): root-cause-first for failures/bugs.
- [Verification before completion — Superpowers](https://github.com/obra/Superpowers/blob/522986dabe61efd8bee711a6ffe30df679cf6195/skills/verification-before-completion/SKILL.md) (MIT): evidence before status claims.
- Existing local `developed-secure` and `app-secure` skills remain the baseline for secure implementation and AppSec review.

## Deployment and operations

- First-party [`deployment-layout-hygiene`](../skills/deployment-layout-hygiene/SKILL.md) is required for live deployment directory changes, Compose/systemd path cleanup, file ownership changes and removal of generated artifacts. The `deployment-operations` profile pairs it with systematic debugging, verification-before-completion and secret scanning. It requires a live-reference inventory and explicit rollback before cleanup.

## Application and agentic security

- [OWASP code review security](https://github.com/OWASP/secure-agent-playbook/blob/65d4efd2cd0b081d52101e9708792b944e4ddebb/plugins/code-security-skills/skills/code-review-security/SKILL.md) (CC-BY-4.0): use for authorized source review; requires its linked play and finding template.
- [OWASP secrets scan](https://github.com/OWASP/secure-agent-playbook/blob/65d4efd2cd0b081d52101e9708792b944e4ddebb/plugins/code-security-skills/skills/secrets-scan/SKILL.md) (CC-BY-4.0): use for secret exposure checks; never print discovered values.
- [OWASP agentic AI risk assessment](https://github.com/OWASP/secure-agent-playbook/blob/65d4efd2cd0b081d52101e9708792b944e4ddebb/plugins/ai-security-skills/skills/agentic-ai-risk-assess/SKILL.md) (CC-BY-4.0): only for products/workflows that actually use autonomous agents.
- [OWASP MCP server review](https://github.com/OWASP/secure-agent-playbook/blob/65d4efd2cd0b081d52101e9708792b944e4ddebb/plugins/ai-security-skills/skills/mcp-server-review/SKILL.md) (CC-BY-4.0): inspect an MCP implementation/config before adoption; supporting play required.
- [OWASP multi-agent threat model](https://github.com/OWASP/secure-agent-playbook/blob/65d4efd2cd0b081d52101e9708792b944e4ddebb/plugins/ai-security-skills/skills/multi-agentic-threat-model/SKILL.md) (CC-BY-4.0): only when architecture is multi-agent; avoid unnecessary ceremony for a single coding agent.
- [OpenAI security best practices](https://github.com/openai/skills/blob/49f948faa9258a0c61caceaf225e179651397431/skills/.curated/security-best-practices/SKILL.md) and [security threat model](https://github.com/openai/skills/blob/49f948faa9258a0c61caceaf225e179651397431/skills/.curated/security-threat-model/SKILL.md): official Codex catalog; inspect current support files/license before copying.
- [Red Hat secure-by-design](https://github.com/RedHatProductSecurity/prodsec-skills/blob/d7014af4efaeab0710fcb201a2022104717e086b/ge-core/secure-by-design/SKILL.md), [web application security](https://github.com/RedHatProductSecurity/prodsec-skills/blob/d7014af4efaeab0710fcb201a2022104717e086b/ge-core/web-application-security/SKILL.md), and [AI systems security](https://github.com/RedHatProductSecurity/prodsec-skills/blob/d7014af4efaeab0710fcb201a2022104717e086b/ge-core/ai-systems-security/SKILL.md): promising specialist candidates; verify license and current package structure before acquisition.
- [Semgrep code security](https://github.com/semgrep/skills/blob/68177b8830f96cd9d10dacbb14dde2566360503d/skills/code-security/SKILL.md) and [LLM security](https://github.com/semgrep/skills/blob/68177b8830f96cd9d10dacbb14dde2566360503d/skills/llm-security/SKILL.md): collection is marked beta; pair instructions with actual scanner rules/results and tests.

## Build, test and framework-specific

- [Anthropic MCP builder](https://github.com/anthropics/skills/blob/c82f95bc9d46711013adb11f692bcd915f559ce0/skills/mcp-builder/SKILL.md) and [web app testing](https://github.com/anthropics/skills/blob/c82f95bc9d46711013adb11f692bcd915f559ce0/skills/webapp-testing/SKILL.md): official examples; use when building MCPs or testing web UIs, not as security certification.
- [Vercel React best practices](https://github.com/vercel-labs/agent-skills/blob/18e8440f8e9eebe072fe1617bf19af957e942a97/skills/react-best-practices/SKILL.md): only for React work; inspect referenced package files.
- [Gentleman pytest skill](https://github.com/Gentleman-Programming/Gentleman-Skills/blob/c8036a37893679dc5e942484975405d39689c63b/curated/pytest/SKILL.md): community-curated; verify license and scope first.
- [skills.sh](https://skills.sh/) is a discovery/index source, not authority for trust. Resolve any result back to the canonical publisher repository and pinned commit.

## Install rule

The agent chooses a task profile, checks coverage, and obtains only missing task-relevant skills. Inspect exact file + every referenced asset/script, repo and file license, update history, permissions, outbound destinations, and hidden side effects. Install into an agent-compatible shared skill root; add provenance/hash. Do not install entire collections or run remote installers/scripts blindly. Current task-specific human approval is not needed for routine skill acquisition because the owner gave standing authorization; platform/admin credentials and unsafe scope are not covered by that authorization.
