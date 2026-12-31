# SAE Bootstrap CLI

This Rust crate contains the first executable SAE setup path. See [`docs/sae-bootstrap.md`](../docs/sae-bootstrap.md) for scopes, profiles, safety boundaries, and the staged roadmap.

```sh
cargo run --manifest-path sae/Cargo.toml -- list
cargo run --manifest-path sae/Cargo.toml -- plan --scope auto --root .
```

Append `--apply` only after reviewing the plan. This version scaffolds SAE-owned manifests and a new project `AGENTS.md`; it does not install skills, connect MCP servers, or alter global runtime configuration.

The starter catalog is [`catalog.tsv`](catalog.tsv). Its entries are references and selection metadata. Entries marked `reference-only`, `candidate-review`, or `review-before-adoption` are not automatically installable.
