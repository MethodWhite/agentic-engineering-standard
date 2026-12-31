# Research sources

Research snapshot: 2026-12-31. Prefer primary/project documentation; tools and standards evolve, re-check before adoption.

## Methods and agentic frameworks
- GitHub Spec Kit docs: https://github.github.com/spec-kit/ (structured SDD, configurable agentic processes, integrations).
- OpenSpec repo/docs: https://github.com/Fission-AI/OpenSpec and https://openspec.dev/docs (change-scoped SDD; Stores noted beta in current project docs).
- Superpowers: https://github.com/obra/Superpowers (skills workflow, TDD, planning, debugging, review, verification).
- BMAD Method: https://github.com/bmad-code-org/BMAD-METHOD (modular agents/skills and method workflows).
- Gentleman Programming Gentle-AI: https://github.com/Gentleman-Programming/gentle-ai (agent configuration, skills, MCPs, ODD and bounded review; ODD intentionally not adopted here).
- Gentleman-Skills: https://github.com/Gentleman-Programming/Gentleman-Skills (community skill collection).
- Artifact-Driven Development (ArDD): https://github.com/moui72/artifact-driven-dev (community Claude Code workflow; not a universal standard).
- RCTF as Role/Context/Task/Format: https://github.com/jamielaw-bit/claude-setup/blob/main/pm-skills/rctf-prompting/SKILL.md (community skill; acronym not claimed as a formal ISO/IEEE standard).

## Context engineering and agent capability routing (reviewed 2026-12-31)
- Agent Skills open format and progressive-disclosure model: https://agentskills.io/home (metadata for discovery, full skill on activation, supporting files on demand).
- Gentleman Programming Gentle-AI skill registry: https://github.com/Gentleman-Programming/gentle-ai/blob/main/docs/skill-registry.md (project-local exact-path index, refreshed when skill inventory changes, selected paths passed to isolated delegates; community implementation, not a required dependency).
- Gentleman Programming skill style guide: https://github.com/Gentleman-Programming/gentle-ai/blob/main/docs/skill-style-guide.md (actionable triggers, hard rules, decision gates, execution/output contracts, local supporting references).
- Gentleman Programming Engram guidance: https://github.com/Gentleman-Programming/gentle-ai/blob/main/docs/engram.md (optional project-scoped durable memory; validate current project identity and preserve local memory as authoritative).
- OpenAI, Harness engineering: leveraging Codex in an agent-first world: https://openai.com/index/harness-engineering/ (repository knowledge as system of record, navigable maps, enforcing invariants, and using agent failures to identify capability gaps).
- MSR 2026, Context Engineering for AI Agents in Open-Source Software: https://doi.org/10.1145/3793302.3793350 (preliminary study of 466 OSS projects found substantial variation and no established structure; it does not validate one universal context-file template).

## Security and lifecycle
- OWASP Top 10 for Agentic Applications: https://genai.owasp.org/llm-top-10/ (verify current edition/version).
- OWASP Agentic Security Initiative: https://genai.owasp.org/ (agentic threat/defense material).
- OWASP ASVS: https://owasp.org/www-project-application-security-verification-standard/.
- NIST Secure Software Development Framework SP 800-218: https://csrc.nist.gov/pubs/sp/800/218/final.
- NIST SSDF Generative AI Profile SP 800-218A: https://csrc.nist.gov/pubs/sp/800/218/a/final.
- NIST AI Risk Management Framework: https://www.nist.gov/itl/ai-risk-management-framework.

## Interpretation
This survey is a curated, non-exhaustive landscape, not a claim to enumerate every method/framework called “DD.” “ArDD” is overloaded (artifact-driven and architecture-driven usage both exist); ask/record intended meaning rather than silently choosing. Methods are selected based on risk, requirements and fit, not imposed wholesale.

## Agentic-only threat, protocol, and skills security (reviewed 2026-12-21)
- OWASP Top 10 for Agentic Applications 2026: https://genai.owasp.org/top-10-for-agentic-applications-2026/ (agentic-product risk taxonomy ASI01–ASI10; use with threat modeling, not as certification).
- OWASP Agentic Skills Top 10: https://owasp.org/www-project-agentic-skills-top-10/ and https://github.com/OWASP/www-project-agentic-skills-top-10 (emerging skill-supply-chain checklist AST01–AST10; verify maturity/version before using).
- OWASP Secure Agent Playbook: https://github.com/OWASP/secure-agent-playbook (recipes/skills; inspect scope, revision and source before adoption).
- CSA MAESTRO: https://cloudsecurityalliance.org/blog/2025/02/06/agentic-ai-threat-modeling-framework-maestro (agentic threat modeling; use where multi-agent/layered architecture warrants).
- MITRE ATLAS: https://atlas.mitre.org/ (living AI adversary tactics/techniques and case studies).
- Joint CISA/ASD/NSA/CCCS/NCSC guidance, Careful Adoption of Agentic AI Services: https://content.govdelivery.com/accounts/USDHSCISA/bulletins/41544ff and https://www.cyber.gov.au/publication/careful-adoption-of-agentic-ai-services (risk management, least privilege, threat modeling and oversight).
- NIST AI Agent Standards Initiative: https://www.nist.gov/caisi/ai-agent-standards-initiative (active standards/research effort; not a finished control standard).
- MCP current Security Best Practices: https://modelcontextprotocol.org/docs/2026-07-28/tutorials/security/security_best_practices and Authorization Security Considerations: https://modelcontextprotocol.org/specification/2026-07-28/basic/authorization/security-considerations.
- OpenSSF Secure AI/ML-Driven Software Development Guide: https://best.openssf.org/Secure-AI_ML-Driven-Software-Development.
- Agent Skills open specification: https://agentskills.io/.

## Skill catalogs for evaluation, not automatic installation
- Anthropic official skills: https://github.com/anthropics/skills.
- OpenAI Codex skills catalog: https://github.com/openai/skills.
- Vercel official agent skills: https://github.com/vercel-labs/agent-skills.
- Red Hat Product Security skills: https://github.com/RedHatProductSecurity/prodsec-skills.
- Semgrep skills (explicitly beta in its README): https://github.com/semgrep/skills.
- OWASP Secure Agent Playbook above.
- Gentleman Programming curated/community skills: https://github.com/Gentleman-Programming/Gentleman-Skills.
- Superpowers workflow skills: https://github.com/obra/Superpowers.

Catalog quality varies by skill and release; these links are a candidate pool, not an endorsement or install list.
- MCP Specification release 2026-07-28: https://modelcontextprotocol.io/specification/2026-07-28 (protocol baseline; pin the relevant version per implementation).
- MCP Authorization for release 2026-07-28: https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization (remote HTTP auth baseline).
- MCP Specification release 2026-07-28: https://modelcontextprotocol.io/specification/2026-07-28 (protocol baseline; pin the relevant version per implementation).
- MCP Authorization for release 2026-07-28: https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization (remote HTTP auth baseline).
