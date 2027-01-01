# SAE Bootstrap

SAE Bootstrap is the Rust entrypoint for adopting the Agentic Engineering Standard. It is designed around three installation scopes and a provenance- and review-state-bearing, opt-in capability catalog. A profile describes a need. It does not grant access or install an integration by itself.

## Quick path

Browse capability candidates from the embedded catalog:

```sh
cargo run --manifest-path sae/Cargo.toml -- list
```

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

The command is read-only unless `--apply` is supplied. The scaffold filesystem path uses capability-relative I/O through `cap-std` and `cap-fs-ext`. The bootstrap does not access the network or install or execute selected capabilities.

The preview names the exact SAE-owned target paths for the resolved scope and reports each as `would create`, `already matches, no change`, a conflict, or an inspection failure. It also reports whether the current snapshot is applicable as a whole, so a conflict on one target does not imply that another target will still be created. This is a read-only snapshot. Apply rechecks all targets because the filesystem can change after preview. Conflicting or symlinked targets are refused, and paths affected by a file-write failure are preserved for inspection instead of automatically deleted. Previewing does not create the `.sae` directory or any target file.

The selected root is opened as a directory capability while building the plan and reused during apply. The `.sae` directory is opened without following symlinks. Reads and exclusive file creation are relative to the opened directory handles, and SAE checks that the selected root and `.sae` entry still refer to those handles before reporting success. A path replacement detected during apply fails closed. If an apply fails after writing begins, SAE preserves affected paths for inspection rather than deleting by pathname, since a concurrent replacement could otherwise cause cleanup to remove a user's file. The error lists affected paths. Review them before retrying.

The two direct filesystem dependencies are pinned to `4.0.3` in `sae/Cargo.toml`. Their crates.io archive SHA-256 values are recorded in `sae/Cargo.lock`, and both packages identify upstream commit [`b7acf8e`](https://github.com/bytecodealliance/cap-std/tree/b7acf8e8807fe3fab991884d2208b7e03d35a409). Both are licensed `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`.

| Crate | Purpose in SAE | Archive SHA-256 |
|---|---|---|
| `cap-std 4.0.3` | Open and use directory-relative filesystem capabilities | `c1ec78e242cfa2cfe276807ac2ecc00315a6c97786977414bcd1c3963b6c91b8` |
| `cap-fs-ext 4.0.3` | Open the `.sae` directory without following a symlink | `56ff379b70af8e08307a8f65e7040c7301cb4a572538ade16b4984f0da77847f` |

Applying the same project or PC plan again is a no-op when the existing SAE-owned files exactly match the generated content. If a previous attempt stopped after creating only part of the scaffold, retry can create the still-missing file when existing content matches. Any changed, partial, non-regular, or symlinked target is treated as a conflict and is preserved for manual inspection. This bootstrap does not reconcile or replace user-edited files.

## Installation scopes

| Scope | Intended location | Current behavior |
|---|---|---|
| `project` | One repository or project folder | Writes `.sae/project.toml` and creates a thin root `AGENTS.md` only when no such file already exists. |
| `pc` | A user's machine profile directory | Writes `.sae/pc.toml` under the selected root. It does not edit vendor-global agent files. |
| `auto` | Chosen project or PC root | Detects a small set of regular project markers at the root and one directory below without following symlinks. A detected project or non-symlink Git metadata entry selects `project`. Otherwise it selects `pc`. It previews the decision and does not write until `--apply`. |

Use an explicit `--root` for PC setup. This release does not infer which home directory or Windows profile should be modified.

## Current profiles

Common language profiles include Rust, Python, Node.js, Go, Java, Kotlin, Scala, .NET, PHP, Ruby, Swift, Dart, C/C++, and Elixir. SQL, React, and individual framework profiles are explicitly selected. Language markers are detected at the project root or one directory below. Framework profiles remain user-selected because filenames alone are weak evidence of framework use.

Other catalog areas include containers, Docker Mailserver guidance, MCP lifecycle review, security, multi-agent work, documentation, optional Skill references, runtime adapter references, and planning and memory provider interfaces. Catalog IDs such as `skill-mcp-server-review`, `memory-none`, `engram`, and `synapsis` are selectable records too. Selection records an interest in the manifest. It does not install or activate the capability.

Detection is a suggestion for planning, not proof that a project uses a framework or service. Review the plan before applying. The machine-readable [`sae/catalog.tsv`](../sae/catalog.tsv) catalog includes project profiles, Skill references, framework candidates, runtime adapter references, memory and planning providers, and an MCP review-template entry. `list` displays each entry's category, type, status, permissions, license, revision, source and description. The catalog is data for informed selection, not an allowlist or automatic installer. Skill references with `candidate-review` or `reference-only` status require review before use. The standard's [`skills/registry.json`](../skills/registry.json) remains the canonical task-profile and pinned Skill reference catalog. Future install actions must resolve selected entries to exact reviewed artifacts, report active-runtime availability, and test load and removal before claiming support.

The `mcp-server-entry-template` entry is intentionally not an approved MCP server. This initial catalog contains no universally approved server recommendation. A server must be evaluated for the target project, client, permissions, identity and data flow under [MCP governance](mcp-governance.md). The `mail-dms` profile is planning guidance. It does not install or configure a mail service.

## Architecture and boundaries

SAE has a portable policy core plus adapters for project folders, PCs, and individual agent runtimes. These layers must stay separate:

- **Policy core** owns task planning, risk gates, least privilege, verification, debt closeout, and tool-neutral completion evidence. The Rust [auto-orchestration controller](sae-auto-orchestration.md) performs bounded planning/execution loops behind a runtime-provider interface.
- **Capability catalog** describes language and framework Skills, MCP servers, deployment recipes, memory backends, planning systems, and agent runtimes. Each entry needs provenance, revision, license, permissions, data flow, owner, validation state, and removal path.
- **Project adapter** contributes architecture, project commands, boundaries, source-of-truth links, and selected capabilities without replacing the common policy.
- **PC adapter** configures supported agent runtimes with thin pointers. It previews diffs, backs up changed files, preserves user-owned content, and checks what the runtime actually loaded.
- **Runtime connector** translates the standard to a specific agent or tool API. A connector cannot broaden permissions, weaken owner policy, or claim a capability loaded from file presence alone.

Memory, planning, orchestration, and execution are provider interfaces. Engram and Synapsis are possible adapters, with their own independent lifecycle and validation. Neither is required for SAE. Synapsis is an evolving option, not the source of truth for project code, permissions, production state, or the current task. A project can use another provider or no persistent memory.

A profile selection never authorizes shell access, external APIs, production credentials, deployments, mail, DNS, or destructive operations. MCPs, Skills, services such as Docker Mailserver, and runtime permissions require their own source review, least-privilege configuration, explicit consent at the applicable boundary, tests, and rollback/removal plan. “Optimal” means evidenced against the project's constraints, not globally preselected by popularity.

## Automation roadmap

This is an incremental foundation. The current CLI previews scope and writes a small project or PC selection manifest. The Rust library contains the autonomous loop contract, while runtime providers are not yet connected. SAE is **not yet** a complete cross-agent installer or validated autonomous runtime.

See the [phased delivery roadmap](sae-roadmap.md) for ownership, dependencies, acceptance gates, and current activation blockers.

1. **Catalog expansion and validation** — the starter catalog schema and records exist. Expand by capability area, require precise sources and review state, and add tests for stale or incomplete records.
2. **Project setup** — discover more stack signals, ask or accept explicit profile choices, merge a thin adapter without replacing existing instructions, validate the active project's setup.
3. **PC setup** — inspect supported runtimes, show per-file diffs and backups, apply selected adapters, and verify effective loaded-instruction reports where available.
4. **Skills and MCPs** — recommend task-relevant reviewed candidates, preview exact artifacts, install only explicitly selected items, record provenance and hashes, validate load and permissions, and provide removal/rollback.
5. **Planning, memory, and agent providers** — the Rust `RuntimeProvider` contract and bounded `run_auto` controller exist. Connect reviewed runtime, planning, and memory providers, then exercise real tool use while preserving task state in the project's canonical tracker.
6. **Cross-platform release** — validate Linux, macOS, and Windows paths, permissions, safe updates, idempotency, recovery, and realistic projects before declaring broad support.

Each stage needs a representative fixture and a passing validation gate before it is considered supported. Do not describe unimplemented roadmap stages as available features.

## Safety checklist

- [ ] Preview shows the chosen scope, detected signals, selected profiles, target paths, and files to change.
- [ ] No change occurs without an explicit apply action.
- [ ] Existing user instructions and runtime configurations are preserved or the operation stops with a conflict.
- [ ] Repeating an identical scaffold is a no-op, and a partial retry never overwrites changed content.
- [ ] No credential is read, copied, emitted, or stored by setup.
- [ ] No Skill, MCP, service, network endpoint, or external installer is activated implicitly.
- [ ] Installed capability sources, versions, permissions, owners, validation, and uninstall path are recorded.
- [ ] The target runtime and project are exercised after setup. File presence alone is not completion evidence.
