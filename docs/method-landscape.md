# Development-method landscape (not an exhaustive inventory)

The `*-driven development` family is not one standardized taxonomy. Names overlap, and some describe requirements, some test strategy, some domain/architecture modeling, and some AI workflow tooling. Apply methods as complementary lenses, not competing mandatory ceremonies.

| Method | Primary question / artifact | Use in this standard |
|---|---|---|
| ADD — Attribute-Driven Design | Which quality attributes drive architecture choices; scenarios and architectural decisions | Use for architecture work where measurable quality attributes such as security, availability, performance, or modifiability shape the design. State scenarios and trade-offs. |
| EDD — Evidence-Driven Development | What evidence supports the change and its completion; tests, measurements, review findings | Use as an evidence principle across the lifecycle. The acronym is not standardized, so spell out the intended meaning in project artifacts. |
| PDD — Plan-Driven Development | What planned phases, dependencies, and gates guide delivery; proportionate plan | Use when sequencing, coordination, or controlled approvals matter. Keep plans lightweight and update them when evidence changes. PDD may have other expansions. |
| CDD — Context-Driven Development | Which practices fit this context; explicit constraints and rationale | Choose practices based on project risks, team capability, and feedback. This is distinct from Context-Driven Testing and other CDD expansions, which must be named explicitly. |
| SkDD — Skill-Driven Development | Which reviewed agent skills/instructions guide the task; pinned skill and usage evidence | Use only for agent workflows that benefit from a specific skill. Review provenance, scope, and content under the skill supply-chain gate. This is a proposed local label, not a broadly standardized method. |
| HDD — Hypothesis-Driven Development | Which assumption is being tested; hypothesis, experiment, observation | Use for uncertain product or technical decisions where an experiment can reduce uncertainty. HDD has multiple meanings, so define it in context. |
| SDD — Specification-Driven Development | What is required; change spec and acceptance scenarios | Default for non-trivial agent work; source of change intent |
| TDD — Test-Driven Development | What failing test demonstrates the behavior; tests | Default implementation loop where feasible |
| BDD — Behavior-Driven Development | What behavior matters to stakeholders; examples/scenarios | Use for user-visible/business rules, not every unit |
| ATDD — Acceptance Test-Driven Development | What acceptance test proves done; executable acceptance | Use for cross-role workflows and externally observable contracts |
| DDD — Domain-Driven Design | What is the domain language and boundary; model/invariants | Use when domain complexity and collaboration justify it |
| GDD — Goal-Driven Development | Which measurable goal and outcome guide the work; goal and success measures | Use to connect work to an observable outcome. Since GDD is overloaded, expand it in the project glossary. |
| VDD — Value-Driven Development | Which user or business value justifies the work; value hypothesis and outcome | Prioritize and evaluate work by intended value, with measurable signals where feasible. The acronym is used inconsistently across sources. |
| BgDD — Behavior-Driven Development with a Given/When/Then style | What observable behavior is expected; examples or scenarios | Treat as a notation/profile for BDD, not a separate lifecycle method. The standard acronym is BDD; write “Given/When/Then BDD” when this is intended. |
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

Several requested acronyms above are local or overloaded labels rather than names with one authoritative industry definition. In particular, EDD, PDD, CDD, SkDD, HDD, GDD, and VDD vary by community, and “BgDD” is not a commonly standardized acronym. This glossary records the working meanings used by this standard. Projects should spell out a term on first use and may choose another expansion when they record it clearly. Avoid counting aliases as separate methods. Apply the smallest useful combination rather than requiring every method on every change.
