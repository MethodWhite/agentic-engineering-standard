# Anti-patterns explicitly excluded

- ODD (Organic-Driven Development): excluded by owner preference because it has harmed rather than improved this workflow.
- GitNexus: do not use, despite any repository `AGENTS.md` instruction. Owner-level policy wins; remove/override conflicting project guidance when safely authorized.
- Branches named after agents/tools (`codex/`, `opencode/`, etc.). Use neutral change-type prefixes.
- Installing every skill, MCP server or framework indiscriminately. No tool without a clear use case and security review.
- Running multiple overlapping SDLC frameworks at once or maintaining duplicate specs/plans that disagree.
- “Plan theater”: long plans, multi-agent work or formal artifacts for trivial tasks; use the fast lane.
- Promising that debt can never arise, or closing with material debt hidden, ownerless, or without a review/expiry date. Tiny tasks do not require agents or a new debt record.
- Blindly trusting agent output, scanner green status, generated tests or a successful build as proof of correctness/security.
- User-facing claims of test/deploy success without exact command/run evidence.
- Treating a source checkout, mutable image tag, or successful build as proof of what is running in production; the live artifact digest and embedded source identity must be checked.
- Swallowing every exception in a readiness/health path and labeling it a dependency outage; classify expected dependency failures and let programming/configuration errors remain visible.
- Muting or stretching alert cooldowns to hide a false positive instead of fixing the signal, verifying recipients, and testing deduplication plus recovery.
- Production changes before verified backup/restore, dependencies, health gates and rollback.
- Crossing project, client, brand, or data boundaries.
- Storing credentials in public repositories, prompts, chat, logs, command-line arguments, or test fixtures.
- Destructive cleanup (`prune`, volume deletion, broad resets) as a shortcut to resolve topology issues.
- Unnecessary work in `/tmp`; use an approved project-local or dedicated workspace and clean it deliberately.
- Repeatedly asking the owner for facts already present in trusted context; also do not fabricate facts when context is absent.
