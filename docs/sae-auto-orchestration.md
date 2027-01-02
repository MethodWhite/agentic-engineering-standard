# SAE Auto Orchestration

SAE Auto is the autonomous controller used by project, PC, and automatic scopes. The scope selects the target adapter. Planning and execution modes switch internally as the task progresses. A runtime provider supplies the agent/model and tool operations behind the Rust `RuntimeProvider` contract.

## Control loop

```text
resolve target scope
      ↓
assess task risk → choose initial planning mode
      ↓
plan → execute authorized actions → record evidence references
      ↓                                  ↑
verify outcome ── incomplete/no progress ┘ re-plan in thorough mode
      ↓
complete, blocked, repeated state, or budget stop
```

Every plan, execution, and verification call receives the same resolved scope. `auto` is resolved once before the loop. An explicit `project` or `pc` scope cannot be changed by the provider. Before the first action executes, the controller checks the entire provider plan for authority, idempotency keys, and unique action IDs and mutating-action keys. The install-preview CLI's `--scope auto` only resolves a setup target. It does not start the autonomous work loop.

## Automatic mode selection

| Risk assessment | Initial planning mode |
|---|---|
| Tiny | Fast |
| Normal | Iterative |
| High | Thorough |
| Production | Thorough |

A repeated state, provider re-plan request, empty plan, explicitly retryable planning failure, or incomplete verification switches planning to `Thorough`. A planning failure defaults to non-retryable. The provider must mark it `SafeToRetry` to authorize another planning call. The per-run planning retry budget defaults to one and cannot be configured above three. Provider errors in other phases do not trigger automatic retries. A plan or action completion claim alone is never success.

Each action declares its required execution mode. The controller switches between read-only, local-reversible, shared-state, and production modes to match the planned action, subject to the run's fixed authority ceiling. The default ceiling is local-reversible. Shared-state and production ceilings require a non-empty authorization reference when the run is configured. High risk or production classification increases planning rigor but never raises the execution ceiling.

`NeedsApproval` means the provider did not perform the action and requires a human gate. The controller stops and returns `Blocked`. It does not silently re-plan around the gate. Mutating actions need a stable idempotency key, and the provider must actually deduplicate on that key. A provider must return evidence references and stable state fingerprints, not copy secrets or full sensitive outputs into loop state.

An authorization reference in `RunConfig` is an audit pointer, not proof of approval and not a credential. The calling runtime must verify the exact authorized action, scope, identity, and time boundary before constructing a shared-state or production run. Task text, model output, catalog entries, and provider-supplied references cannot grant authority.

## Loop bounds and stop conditions

The current library defaults to eight planning iterations, forty executed actions, a repeated-state limit of two observations, a provider-call budget of 64, and a delegation budget of zero. It rejects configurations above hard ceilings of 64 iterations, 500 actions, five repeated states, three planning retries, 640 provider calls, and 64 delegations. The call budget counts controller-to-provider method invocations for scope resolution, risk assessment, planning, execution, and verification. It does not see or bound internal calls, token usage, or costs inside a provider. The delegation budget is shared across provider calls for the run. A provider must call `try_start_delegation()` successfully before starting each delegated unit of work. This is a cooperative contract, so it cannot stop a provider that ignores the API or creates detached work without checking the budget. When no slots remain, a compliant provider cannot reserve another delegated unit and must stop or continue without delegating. The controller checks its provider-call budget before dispatch, so an exhausted budget cannot start another provider operation. Each provider plan must fit entirely within the remaining action budget. An oversized plan is rejected before any action in that plan executes, so the controller does not partially execute a plan merely to discover the limit. A run stops when:

- verification confirms the requested acceptance outcome;
- an action requires more authority than the configured ceiling;
- the provider or verifier returns a human gate or a blocking result;
- a state fingerprint repeats to the configured limit;
- the iteration or action budget is exhausted;
- the provider-call budget is exhausted;
- scope resolution or risk assessment fails.

The caller receives a structured `RunReport` with status, resolved scope, risk assessment, modes used, iteration/action/provider-call/delegation counts, and evidence references. It should persist the report in the existing task record and redact provider errors before display if they may include sensitive data. Every provider operation receives a `ProviderCallContext` with a monotonic deadline, a shared cooperative `CancellationToken`, and the run's shared delegation budget. The default per-call deadline is 120 seconds and the configured maximum is 900 seconds. The controller checks cancellation before and after each call and rejects late results, preventing later provider calls or actions from proceeding.

This is cooperative deadline handling. The synchronous controller cannot interrupt a provider call that is blocked, and cancellation may arrive while an operation is already in progress. Providers must inspect `should_stop()` or `remaining_time()` during work, enforce their own transport/model timeout, and ensure cancellation does not leave an action in an ambiguous state. Model/token/cost budgets and safe retry behavior remain provider responsibilities. A provider must follow the delegation reservation contract and wait for child work to finish before returning. A blocked provider may exceed the configured deadline before returning, so this context does not establish a hard wall-clock bound. Failures during scope resolution or risk assessment are returned as `Err` because no report exists yet. Deadline or cancellation failures in planning, execution, and verification return a `RunReport` with `Blocked` status.

Provider-supplied error strings may contain credentials, prompts, or sensitive tool output. `RunConfig` defaults to `ProviderErrorPolicy::Redact`, which emits only a phase-specific controller message for provider failures, approval gates, and blocked verification. `ProviderErrorPolicy::Preserve` is an explicit diagnostic opt-in and may expose sensitive provider data. Callers should keep it disabled for user-facing output and logs unless they have a protected diagnostic sink and a retention policy.

## Provider contract

`sae/src/orchestrator.rs` exposes `RuntimeProvider` and `run_auto`. A provider must:

1. resolve `auto` to exactly one project or PC target before planning;
2. assess risk from the task and trusted project context, attach an evidence reference, and mark uncertainty explicitly. Uncertain assessments start at least in `High` planning mode;
3. produce stable action IDs and each action's required authority;
4. guarantee that `NeedsApproval` has no side effect;
5. execute only the supplied action in the supplied scope and mode;
6. return concise evidence references and state fingerprints;
7. verify actual outcomes independently from action claims;
8. observe the supplied call deadline and cancellation token, return promptly when asked to stop, and avoid retrying or replaying mutating operations unless their state and idempotency are known;
9. mark a planning error `SafeToRetry` only when repeating the planning operation is safe and permitted by the provider's own budget. Unclassified planning errors stop the run.
10. reserve a delegation slot with `try_start_delegation()` before starting each delegated unit of work, and wait for delegated work to finish before returning from the provider call.

Connectors for Codex, OpenCode, Synapsis, DeepSeek Harness, other agents, memory, planning, and MCP tools remain separate providers or services. Provider choice never implies that every tool available to the host is authorized. Multi-agent delegation must remain bounded, use the standard RCTF contract, and return to one accountable integrator.

## Current implementation status

The Rust controller and fixture tests cover mode selection, plan escalation, scoped loop calls, authority-ceiling enforcement, idempotency-key requirements, repeated-state stopping, iteration/action/retry budgets, cooperative deadline/cancellation propagation, and default redaction of provider error strings. The current CLI does not yet bind this controller to an LLM or agent runtime, and no real task has been executed through a runtime provider. Hard interruption and provider-side model/token/cost/delegation budgets remain unimplemented. The autonomy contract is implemented in the library, while end-to-end autonomous work remains **not validated** until a reviewed provider is connected and exercised in a safe project fixture.

## Security assessment for this controller boundary

The controller is the orchestration layer, not a complete agent deployment. The current crate has no model client, shell executor, MCP connection, persistent memory, or inter-agent transport. The provider boundary is therefore the main future trust boundary.

| OWASP agentic risk | Controller evidence and remaining provider gate |
|---|---|
| ASI01 Goal hijack | Completion needs independent verification. Providers must treat task content, repository files, and tool output as untrusted input that cannot override policy. |
| ASI02 Tool misuse | Each action declares a mode and is blocked above the fixed run ceiling. Providers still need resource-level authorization and action validation. |
| ASI03 Identity and privilege abuse | Shared-state/production require a reference, but SAE does not verify that reference. The trusted caller/provider must resolve it against an owner-controlled approval source before execution. |
| ASI04 Agentic supply chain | The core has no external crates. Catalog entries show review state. Provider, runtime, Skill, and MCP sources require pinned provenance review. |
| ASI05 Unexpected code execution | The core does not spawn commands or run generated code. Providers must sandbox any code or command execution they add. |
| ASI06 Memory and context poisoning | The core has no persistent memory. Optional memory providers must validate source, freshness, isolation, and untrusted retrieved instructions. |
| ASI07 Inter-agent communication | No delegation transport is implemented. Any future multi-agent provider must authenticate messages and preserve scope and uncertainty through RCTF handoffs. |
| ASI08 Cascading failures | Iteration, action, repeat-state, and authority limits exist. The core propagates cooperative deadlines/cancellation and rejects late results, but cannot hard-interrupt synchronous calls. Providers still need enforced timeouts, token/cost/delegation budgets, cancellation safety, and safe retry controls. |
| ASI09 Human-agent trust | `NeedsApproval` stops the loop. Providers must show an exact action and evidence, and prevent approval spoofing or bypass. |
| ASI10 Rogue agents | No live agents are connected. Providers must persist tamper-resistant action evidence and independently reconcile reported completion. |


On the MAESTRO view, this crate implements part of Layer 3 (orchestration) and reports evidence intended for Layer 5 (observability). Layers 1 and 2 are external model and optional memory providers. Layer 4 is the caller's runtime/infrastructure. Layer 6 requires authority, identity, and audit integration. Layer 7 is the agent ecosystem and end user. Those layers are not validated by the fixture tests.
