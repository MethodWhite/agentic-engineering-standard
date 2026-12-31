# SAE Bootstrap

SAE Bootstrap is the Rust entrypoint for adopting the Agentic Engineering Standard. It is designed around three installation scopes and a reviewed, opt-in capability catalog. A profile describes a need. It does not grant access or install an integration by itself.

## Quick path

Build from this repository with the pinned Rust toolchain and preview a project plan:

```sh
cargo run --manifest-path sae/Cargo.toml -- plan --scope auto --root .
```

Select capabilities explicitly:

```sh
cargo run --manifest-path sae/Cargo.toml -- plan --scope project --root . --profile rust --profile mcp
```

Apply the current scaffold only after reviewing the preview:

```sh
cargo run --manifest-path sae/Cargo.toml -- plan --scope project --root . --profile rust --apply
```

The command is read-only unless `--apply` is supplied. The current binary uses only the Rust standard library. It does not download or execute code.

## Installation scopes

| Scope | Intended location | Current behavior |
|---|---|---|
| `project` | One repository or project folder | Writes `.sae/project.toml` and creates a thin root `AGENTS.md` only when no such file already exists. |
| `pc` | A user's machine profile directory | Writes `.sae/pc.toml` under the selected root. It does not edit vendor-global agent files. |
| `auto` | Chosen project or PC root | Detects a small set of project markers at the root and one directory below, without following child symlinks. A detected project or Git checkout selects `project`. Otherwise it selects `pc`. It previews the decision and does not write until `--apply`. |

Use an explicit `--root` for PC setup. This release does not infer which home directory or Windows profile should be modified.

## Current profiles

| Profile | Typical use | Current detection |
|---|---|---|
| `rust` | Rust language work | `Cargo.toml` |
| `python` | Python language work | `pyproject.toml`, `requirements.txt`, or `Pipfile` |
| `node` | Node.js project work | `package.json` |
| `react` | React user-interface work | Selected by the user |
| `containers` | Container development and operations | Compose files or `Containerfile` |
| `mail-dms` | Docker Mailserver research and deployment work | `mailserver.env` or `docker-mailserver/` |
| `mcp` | MCP lifecycle and server work | `mcp.json` or `.mcp.json` |
| `security` | Security review and hardening | Selected by the user |
| `multi-agent` | Multi-agent architecture and delegation | Selected by the user |
| `docs` | Standards, onboarding and technical documentation | Selected by the user |

Detection is a suggestion for planning, not proof that a project uses a framework or service. Review the plan before applying. The existing [`skills/registry.json`](../skills/registry.json) remains the source of reviewed Skill references and task profiles. A later catalog release must link profiles to exact reviewed skill records and report runtime availability before offering install actions.

## Architecture and boundaries

SAE has a portable policy core plus adapters for project folders, PCs, and individual agent runtimes. These layers must stay separate:

- **Policy core** owns task planning, risk gates, least privilege, verification, debt closeout, and tool-neutral completion evidence.
- **Capability catalog** describes language and framework Skills, MCP servers, deployment recipes, memory backends, planning systems, and agent runtimes. Each entry needs provenance, revision, license, permissions, data flow, owner, validation state, and removal path.
- **Project adapter** contributes architecture, project commands, boundaries, source-of-truth links, and selected capabilities without replacing the common policy.
- **PC adapter** configures supported agent runtimes with thin pointers. It previews diffs, backs up changed files, preserves user-owned content, and checks what the runtime actually loaded.
- **Runtime connector** translates the standard to a specific agent or tool API. A connector cannot broaden permissions, weaken owner policy, or claim a capability loaded from file presence alone.

Memory, planning, orchestration, and execution are provider interfaces. Engram and Synapsis are possible adapters, with their own independent lifecycle and validation. Neither is required for SAE. Synapsis is an evolving option, not the source of truth for project code, permissions, production state, or the current task. A project can use another provider or no persistent memory.

A profile selection never authorizes shell access, external APIs, production credentials, deployments, mail, DNS, or destructive operations. MCPs, Skills, services such as Docker Mailserver, and runtime permissions require their own source review, least-privilege configuration, explicit consent at the applicable boundary, tests, and rollback/removal plan. “Optimal” means evidenced against the project's constraints, not globally preselected by popularity.

## Automation roadmap

This is an incremental foundation. The current release only previews scope and writes a small project or PC selection manifest. It is **not yet** a complete cross-agent installer.

1. **Catalog contract** — machine-readable capability entries, exact references and review state; tests reject unpinned or incomplete entries.
2. **Project setup** — discover stack signals, ask or accept explicit profile choices, merge a thin adapter without replacing existing instructions, validate the active project's setup.
3. **PC setup** — inspect supported runtimes, show per-file diffs and backups, apply selected adapters, and verify effective loaded-instruction reports where available.
4. **Skills and MCPs** — recommend task-relevant reviewed candidates, preview exact artifacts, install only explicitly selected items, record provenance and hashes, validate load and permissions, and provide removal/rollback.
5. **Planning, memory, and agent providers** — define portable interfaces and separate adapters for local and remote providers. Keep provider failures visible and preserve task state in the project's canonical tracker.
6. **Cross-platform release** — validate Linux, macOS, and Windows paths, permissions, safe updates, idempotency, recovery, and realistic projects before declaring broad support.

Each stage needs a representative fixture and a passing validation gate before it is considered supported. Do not describe unimplemented roadmap stages as available features.

## Safety checklist

- [ ] Preview shows the chosen scope, detected signals, selected profiles, target paths, and files to change.
- [ ] No change occurs without an explicit apply action.
- [ ] Existing user instructions and runtime configurations are preserved or the operation stops with a conflict.
- [ ] No credential is read, copied, emitted, or stored by setup.
- [ ] No Skill, MCP, service, network endpoint, or external installer is activated implicitly.
- [ ] Installed capability sources, versions, permissions, owners, validation, and uninstall path are recorded.
- [ ] The target runtime and project are exercised after setup. File presence alone is not completion evidence.
