# Deployment filesystem layout and cleanup

Use this as a target for new deployments and a review model for existing hosts. It is not a mandate to relocate a healthy service in one risky pass.

## Path classes

| Class | Preferred location | Keep here |
|---|---|---|
| Application source / immutable release | `/opt/<service>/` or `/srv/<service>/` | code, versioned deployment definitions, non-secret release metadata |
| Secrets and host configuration | `/etc/<service>/` | root-owned credentials, environment files, host-only config |
| Persistent application data | `/var/lib/<service>/` or named volumes | databases, mailboxes, uploads, durable queues |
| Backups | `/var/backups/<service>/` or a separately managed backup target | encrypted snapshots and retention metadata, not live state |
| Runtime-only artifacts | `/run/<service>/` | sockets, pid/lock files; recreated by systemd at boot |
| Logs | journald by default; `/var/log/<service>/` only when required | service logs with explicit retention |

Keep one canonical active Compose definition per service/environment and make systemd use that exact path. Keep old definitions only if labelled with owner, purpose, last validation, and rollback status; otherwise quarantine them until references have been proven absent.

## Safe organization procedure

1. Capture `find` inventory with type, path, owner, mode, size, timestamps, symlink target, and SHA-256 for candidate files. Record `podman ps -a`, mounts, and systemd unit contents separately.
2. Search `systemctl cat`, unit drop-ins, timers, cron, Compose, scripts, environment references, mount sources, symlinks, and service documentation. Do not infer “unused” from a filename or age.
3. Classify each item as active config, source, durable state, secret, backup, generated artifact, or unknown. Confirm backups and rollback before moving state or secrets.
4. Prefer an additive candidate path and update one consumer at a time. Validate Compose/systemd syntax, permissions, and health before switching. Keep the prior definition and image until the rollback window closes.
5. For cleanup, name exact paths (never wildcard/prune), prove no active references, retain a recoverable copy when in doubt, and verify the before/after hashes of all durable state.
6. Report canonical paths, duplicates retained or removed, exact references checked, post-change health, rollback steps, and remaining ambiguity.

## OH! Connect live-host case note

The current web unit's working directory is `/opt/ohconnect/deploy` and it references `compose.web.production.yaml` there. Do not confuse it with the similarly named root-level legacy Compose files. Production source is `/opt/ohconnect`; mail config/secrets are under `/etc/ohconnect`; the mail-admin socket is runtime state under `/run`; mailbox data and the shared backup repository must never be moved as source cleanup. The active Store/Connect containers and volumes remain separate.
