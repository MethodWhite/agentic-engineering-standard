# Development-method landscape (not an exhaustive inventory)

The `*-driven development` family is not one standardized taxonomy. Names overlap, and some describe requirements, some test strategy, some domain/architecture modeling, and some AI workflow tooling. Apply methods as complementary lenses, not competing mandatory ceremonies.

| Method | Primary question / artifact | Use in this standard |
|---|---|---|
| SDD — Specification-Driven Development | What is required; change spec and acceptance scenarios | Default for non-trivial agent work; source of change intent |
| TDD — Test-Driven Development | What failing test demonstrates the behavior; tests | Default implementation loop where feasible |
| BDD — Behavior-Driven Development | What behavior matters to stakeholders; examples/scenarios | Use for user-visible/business rules, not every unit |
| ATDD — Acceptance Test-Driven Development | What acceptance test proves done; executable acceptance | Use for cross-role workflows and externally observable contracts |
| DDD — Domain-Driven Design | What is the domain language and boundary; model/invariants | Use when domain complexity and collaboration justify it |
| RDD — Requirements-Driven Development | How does delivery trace to requirements | Use traceability in high-risk/regulatory/complex work; acronym is overloaded |
| MDD — Model-Driven Development | Which models generate/constrain implementation | Use only when models are authoritative and toolchain maintained |
| ArDD — Artifact-Driven Development | How living project artifacts capture intent, consistency, plans and execution | Candidate option; source observed is a community workflow for Claude Code, not a universal standard |
| Architecture-driven approaches | How does architecture constrain change | Add architecture context when it affects correctness; avoid claiming one canonical ArDD definition |
| Agentic SDD frameworks | How should an AI agent run the lifecycle | Evaluate Spec Kit, OpenSpec, BMAD and Superpowers as alternatives/inputs; do not install all at once |

## Framework snapshots

- **GitHub Spec Kit**: extensible agentic harness with a core SDD flow and additional opt-in processes; relatively structured artifacts and phases.
- **OpenSpec**: change-scoped specs/proposals, designed to be lighter and iterative in brownfield projects; cross-repo Stores are documented as beta.
- **BMAD Method**: role/agent-oriented modular method for product discovery and delivery; greater breadth can mean more setup/context overhead.
- **Superpowers**: skills-based engineering workflow emphasizing brainstorming, plans, TDD, systematic debugging, review and verification.
- **ArDD/artifact-driven-dev**: third-party Claude Code skills workflow centered on living artifacts and consistency; use only if its artifact burden fits and verify portability before adopting.

These are distinct projects and can change. Re-check primary docs, releases, supported agent integrations, telemetry, permissions, licenses and migration paths before adoption. We standardize outcomes and portable artifacts, not a vendor CLI.

## Terminology caution

“RDD” and “ArDD” are overloaded. Here, RDD means requirements-driven development (traceability); ArDD means the observed artifact-driven workflow only when explicitly named. Do not silently equate ArDD with architecture-driven development. If the owner intended another expansion, update this glossary after confirmation.
