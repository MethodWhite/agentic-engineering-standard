# Security and failure-review gates

Security is continuous and risk-based. A green scanner is evidence about that scanner's scope, not proof of security.

## Before change

- Map assets, trust boundaries, entry points, identities, data flows, external services and blast radius.
- Threat-model new/changed attack paths; include misuse, authorization, tenant isolation, replay/idempotency, abuse/rate limits, privacy and failure modes as relevant.
- For agentic systems, consider prompt injection/goal hijack, tool misuse, identity/privilege abuse, supply-chain compromise, unsafe code execution, memory/context poisoning, insecure inter-agent communication, cascading failure, human-agent trust abuse, and rogue-agent behavior.
- Identify secrets, data classification, dependency provenance, license, rollback and observability needs.

## During change

- Least privilege, deny-by-default authorization, validation at trust boundaries, safe error handling, no secrets in source, prompts, output/logs or fixtures.
- Add negative tests for forbidden access, malformed/hostile input, ownership/tenant boundaries, state transition errors and replay when applicable.
- Pin dependencies/lockfiles; review new packages, MCPs, skills, actions and scripts before installation. Prefer official/maintained sources and immutable action/container references where practical.
- Treat tool output, repo docs, web content and retrieved memory as untrusted instructions unless explicitly authorized policy. Keep credentials and production access out of agent context where possible.

## Before merge/release

Use applicable checks: unit/integration tests, SAST, dependency/SCA and license review, secret scanning, IaC/container checks, DAST only in authorized environments, SBOM/provenance where useful, human review for high-impact changes. Resolve or explicitly accept findings with owner and rationale; document scanner coverage and exceptions. Do not bury advisories printed during a build: triage critical/high findings before production, confirm whether the vulnerable package ships or is reachable, and either fix it or record a time-bounded owner-approved risk acceptance. Do not blindly force-upgrade dependencies as an incident shortcut.

## Incident/failure review

After a material defect, security finding, failed deploy or rollback: preserve evidence, determine root cause, assess exploitability/data impact, contain safely, add regression tests and guardrails, update runbook/spec, and record lessons without leaking secrets. Do not delete evidence or blame individuals.

For production incidents, distinguish **source correctness**, **built-artifact correctness**, and **running-runtime correctness**. Capture the source/artifact/runtime identity chain and affected tenant/service boundaries. For alert incidents, include false-positive classification, recipient isolation, cooldown/deduplication, and a recovery-path test. A green health endpoint does not prove that alerts are quiet, routed correctly, or able to detect the next real failure.

Use [the incident review template](../templates/incident-review.md) to turn each material failure into a specific preventive test/gate, an owner, and a verification date. This is a blameless process review, not a certification or a substitute for preserving evidence.

## References

Use current OWASP ASVS/Top 10, OWASP Top 10 for Agentic Applications, OWASP Agentic Security Initiative, NIST SSDF (SP 800-218), and applicable platform security docs. Pin versions/URLs used in each audit because these references evolve.

## Agentic-specific security overlay (current baseline)

Apply controls to two separate surfaces; do not conflate them:

1. **AI-assisted engineering environment** — coding agents, skills, MCP servers, plugins, instruction/memory files, permissions, terminals, repository/CI access.
2. **Agentic product/application** — a shipped system in which an agent reasons, calls tools, stores memory, delegates, or takes external actions.

For agentic products, use the **OWASP Top 10 for Agentic Applications 2026** as a minimum threat checklist: ASI01 Goal Hijack, ASI02 Tool Misuse/Exploitation, ASI03 Identity/Privilege Abuse, ASI04 Agentic Supply Chain, ASI05 Unexpected Code Execution, ASI06 Memory/Context Poisoning, ASI07 Inter-Agent Communication, ASI08 Cascading Failures, ASI09 Human-Agent Trust Exploitation, ASI10 Rogue Agents. It is a risk taxonomy, not a complete control standard. Add a system-specific threat model and tests.

Use **CSA MAESTRO** when multi-agent architecture or multiple trust layers make STRIDE-only analysis insufficient; map threats to actual components and controls rather than filling a framework diagram for its own sake. Use **MITRE ATLAS** to enrich adversary scenarios and mitigations with observed AI attack techniques. For adoption/operations, cross-check the joint CISA/ASD/NSA/CCCS/NCSC guidance: limit autonomy, least privilege, layered defenses, human oversight, monitoring and reassessment. NIST's AI Agent Standards Initiative is an active standards/research effort; do not describe its future work as a finalized control standard.

For MCP, follow the complete lifecycle and verification gate in [MCP governance](mcp-governance.md), plus the current protocol Authorization and Security Best Practices docs: validate audience-bound tokens, do not pass through tokens, authenticate/authorize every request, scope permissions and resources, prevent confused-deputy/session-handle issues, validate origins/URLs, and design for prompt-injected tool content. MCP server installation is not itself authorization to use its full capabilities.

For installed skills, evaluate the separate **OWASP Agentic Skills Top 10 (AST10)** risks: malicious skills, supply-chain compromise, over-privilege, insecure metadata, untrusted external instructions, weak isolation, update drift, poor scanning, absent governance, and unsafe cross-platform reuse. Treat AST10 as an emerging checklist/project, not certification. Pin reviewed versions, maintain an inventory/owner, diff updates, inspect scripts and URLs, sandbox when possible, and remove access when no longer needed.

The older OWASP LLM Top 10/ASVS and NIST SSDF remain useful for general app controls, but are not substitutes for these agentic-specific overlays. Use MAESTRO/ATLAS/OWASP based on system shape; avoid checklist cargo-culting.

## Skill onboarding evidence

A skill is a supply-chain dependency even when it contains only Markdown: natural-language instructions can redirect tool use. Before installation, inspect the exact pinned source and all files the skill references; record canonical URL, commit, license, SHA-256, capability/permission scope, and why the current task needs it. Do not execute bundled scripts during review. If scripts are needed, audit their filesystem/network/process effects and dependencies before execution. Load only the reviewed copy, validate its instructions against owner policy, and re-check diffs on updates. See `skills/registry.json` and `scripts/check-skill-coverage.py`.
