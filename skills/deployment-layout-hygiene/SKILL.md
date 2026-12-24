---
name: deployment-layout-hygiene
description: "Trigger: server file organization, deployment cleanup, filesystem layout, stale Compose files. Inventory and normalize deployment paths without breaking live references or deleting state."
license: CC-BY-4.0
metadata:
  author: "MethodWhite"
  version: "1.0"
---

## Activation Contract

Load this skill before changing deployment directories, Compose/systemd locations, release artifacts, temporary build contexts, or server-side file ownership/permissions.

## Hard Rules

- Treat live services, data, secrets, backups, and rollback artifacts as distinct classes. Never mix secrets or persistent state into source/build directories.
- Inventory absolute paths, owners/modes, hashes, sizes, symlinks, mounts, and every service/script reference before moving or removing anything.
- Do not delete, prune, or rename a path while references or rollback needs are uncertain. Prefer quarantine or an additive migration; preserve a rollback copy.
- Never print/copy secret values. Keep secret permissions least-privilege and validate them without displaying contents.
- Do not reorganize a live host solely for aesthetic uniformity. Preserve working paths and converge incrementally.

## Decision Gates

| State | Action |
|---|---|
| Active path or reference found | Keep path; change references atomically and verify service health first. |
| Unreferenced generated artifact with verified replacement | Record digest, clean only that exact artifact, then re-check health and rollback availability. |
| Persistent, secret, or unclear file | Stop cleanup; preserve it and document owner, purpose, and dependency. |

## Execution Steps

1. Load the deployment-operations profile and define scope, evidence, blast radius, and rollback.
2. Map repo/source, deploy config, runtime (`/run`), persistent state (`/var/lib`), secrets (`/etc`), backups, and logs; use the local layout reference.
3. Search systemd, Compose, timers, cron, scripts, mounts, and symlinks for each candidate path. Capture before-state inventory and hashes.
4. Make the smallest reversible change; validate file syntax, ownership/modes, resolved references, service/container health, and user-facing probes.
5. Remove a temporary artifact only after proving no live reference and keeping an image/config rollback path. Record exact removed paths and post-state.

## Output Contract

Return the before/after inventory, canonical active paths, references checked, exact changes/cleanup, ownership and secret-safety checks, health evidence, rollback command/path, and unresolved files. State clearly when a cleanup was not safe.

## References

- `references/layout-policy.md`
