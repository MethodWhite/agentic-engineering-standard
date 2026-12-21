# Git branch and change policy

## Canonical branch names

- `feature/<short-kebab-case>` — new capability
- `fix/<short-kebab-case>` — defect correction
- `secure/<short-kebab-case>` — security hardening/fix
- `docs/<short-kebab-case>` — documentation-only
- `chore/<short-kebab-case>` — maintenance/tooling
- `release/<semver>` — release preparation if the project uses release branches

Never encode the coding agent, editor, or vendor in a branch name (`codex/feature`, `opencode/secure`, `claude/bugfix` are prohibited). This is a cross-tool portability rule.

Use the existing default branch and repository policy; do not invent a new branching strategy if the project already has a compatible one. Keep branches short-lived and changes reviewable. Worktrees are an isolation mechanism, not a naming prefix.

## Commits and pull requests

Use conventional commit style where the repository does. Each commit should represent one coherent unit. PR description links spec/issue, scope/non-goals, verification, security notes, migrations/deploy/rollback and residual risks. No commit should include secrets, local environments, generated build outputs unless tracked by policy, or unrelated user changes.

## Protection

CI is required before merge. Protect main/release branches and require human review for high-risk/security/production changes. Secrets are configured in the hosting provider's secret store with least privilege, not copied into a public standards repo.
