# MCP server record — <name>

- Owner / review date / status: <owner> / <date> / proposed | approved | active | suspended | retired
- RCTF use case and task need: <why this server is needed>
- Client/runtime and version: <name/version>
- Source, immutable ref/digest, license, provenance: <links and evidence>
- Transport / endpoint: <stdio | Streamable HTTP | other; local path or host>
- Tools/resources/prompts and capability classes: <list; read/write/destructive/network/credential>
- Identity, scopes, consent and approval gates: <least-privilege details>
- Data exposed, secrets handling, logs/telemetry: <classification and controls>
- Filesystem/process/network/resource boundaries: <limits>
- Threats and mitigations: <injection, confused deputy, SSRF, auth, tenant isolation, etc.>
- Validation fixture/environment: <disposable local | authorized staging>
- Positive and negative tests, exact commands/results: <evidence>
- Runtime discovery/load and observed monitoring window: <evidence>
- Update/re-review trigger and interval: <policy>
- Kill switch, rollback/removal and incident owner: <steps>
- Residual risks / not-validated items: <explicit gaps>
