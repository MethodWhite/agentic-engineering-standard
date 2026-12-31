import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
README = (ROOT / "README.md").read_text()


class ReadmeTests(unittest.TestCase):
    def test_context_system_separates_policy_orientation_procedures_agents_memory_and_task_state(self):
        guide_path = ROOT / "docs/context-engineering.md"
        template_path = ROOT / "templates/CONTEXT.md"
        self.assertTrue(guide_path.is_file())
        self.assertTrue(template_path.is_file())
        guide = guide_path.read_text(encoding="utf-8").lower()
        template = template_path.read_text(encoding="utf-8").lower()
        for term in ("progressive disclosure", "skill index", "exact skill paths", "memory is not the source of truth", "capability gap", "stale context"):
            with self.subTest(term=term):
                self.assertIn(term, guide)
        for heading in ("purpose and boundaries", "system map", "source of truth", "invariants", "where to look", "freshness and unknowns"):
            with self.subTest(heading=heading):
                self.assertIn(heading, template)
        profile = (ROOT / "templates/agent-profile.md").read_text(encoding="utf-8").lower()
        for field in ("activation", "allowed paths", "forbidden actions", "required skills", "tools and permissions", "output contract", "escalation"):
            with self.subTest(profile_field=field):
                self.assertIn(field, profile)

    def test_cross_agent_adapter_catalog_covers_deepseek_and_workspace_only_hermes(self):
        adapters = (ROOT / "docs/adapters.md").read_text(encoding="utf-8")
        self.assertIn("~/.dsh/AGENTS.md", adapters)
        self.assertIn("~/.agents/AGENTS.md", adapters)
        self.assertIn("dsh-agent-instructions", adapters)
        self.assertIn("--workspace-target", adapters)
        self.assertIn("Do not assume this import path is global", adapters)
        self.assertIn("docs/debt-management.md", adapters)
        self.assertIn("docs/context-engineering.md", adapters)
        self.assertIn("cannot close with hidden, ownerless, or unbounded material debt", adapters)
        self.assertIn("one accountable integrator", adapters)

    def test_readme_separates_required_workflow_from_optional_methods(self):
        required = README.split("## Non-negotiables", 1)[1].split("## ", 1)[0]
        self.assertNotIn("Complementary methods selected by need:", required)
        self.assertIn("## Minimum workflow", README)
        self.assertIn("## Method selection", README)
        for acronym in ("ADD", "EDD", "PDD", "CDD", "SkDD", "HDD", "MDD", "GDD", "VDD", "BgDD", "DDD", "ATDD", "BDD"):
            with self.subTest(acronym=acronym):
                self.assertIn(acronym, README.split("## Method selection", 1)[1])

    def test_readme_has_a_clear_entry_path_to_authoritative_docs(self):
        for path in (
            "docs/workflow.md",
            "docs/method-landscape.md",
            "docs/security.md",
            "docs/mcp-governance.md",
            "docs/agents-and-tools.md",
            "docs/adapters.md",
            "docs/context-engineering.md",
            "docs/not-our-workflow.md",
            "skills/registry.json",
            "templates/release-evidence.json",
            "scripts/check_release_evidence.py",
            "templates/incident-review.md",
            "templates/technical-debt.md",
            "templates/CONTEXT.md",
            "templates/agent-profile.md",
        ):
            with self.subTest(path=path):
                self.assertIn(f"({path})", README)
                self.assertTrue((ROOT / path).is_file())

    def test_sae_auto_orchestration_switches_modes_and_has_bounded_stops(self):
        guide = ROOT / "docs/sae-auto-orchestration.md"
        module = ROOT / "sae/src/orchestrator.rs"
        self.assertTrue(guide.is_file())
        self.assertTrue(module.is_file())
        text = guide.read_text(encoding="utf-8").lower()
        for term in (
            "autonomous controller",
            "same resolved scope",
            "thorough",
            "authority ceiling",
            "repeated-state limit",
            "idempotency key",
            "model/token/cost budget",
            "not yet bind this controller to an llm",
        ):
            with self.subTest(term=term):
                self.assertIn(term, text)
        self.assertIn("docs/sae-auto-orchestration.md", README)

    def test_sae_bootstrap_is_rust_scoped_and_provider_neutral(self):
        guide_path = ROOT / "docs/sae-bootstrap.md"
        crate_path = ROOT / "sae/Cargo.toml"
        self.assertTrue(guide_path.is_file())
        self.assertTrue(crate_path.is_file())
        guide = guide_path.read_text(encoding="utf-8").lower()
        for term in (
            "rust entrypoint",
            "project",
            "pc",
            "auto",
            "preview",
            "does not grant access",
            "engram and synapsis are possible adapters",
            "not yet",
            "docker mailserver",
            "go, java, kotlin, scala",
            "memory-none",
            "mcp-server-entry-template",
        ):
            with self.subTest(term=term):
                self.assertIn(term, guide)
        self.assertIn("docs/sae-bootstrap.md", README)
        catalog = ROOT / "sae/catalog.tsv"
        self.assertTrue(catalog.is_file())
        self.assertIn("no universally approved server recommendation", guide)
        self.assertIn("catalog.tsv", guide)
        workflow = (ROOT / ".circleci/config.yml").read_text(encoding="utf-8")
        for command in ("cargo test --locked", "cargo fmt", "cargo clippy --locked"):
            with self.subTest(command=command):
                self.assertIn(command, workflow)

    def test_owner_exclusions_and_neutral_branch_rule_remain_visible(self):
        self.assertIn("ODD", README)
        self.assertIn("Organic-Driven Development", README)
        self.assertIn("GitNexus", README)
        self.assertIn("feature/<slug>", README)
        self.assertIn("never prefix", README.lower())

    def test_production_release_gate_requires_runtime_identity_and_portable_check(self):
        workflow = (ROOT / "docs/workflow.md").read_text(encoding="utf-8")
        adapters = (ROOT / "docs/adapters.md").read_text(encoding="utf-8")
        entrypoint = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
        self.assertIn("Production artifact and runtime parity", workflow)
        self.assertIn("naturally scheduled check", workflow)
        self.assertIn("python3 scripts/check_release_evidence.py", adapters)
        self.assertIn("running instance identity", entrypoint)


if __name__ == "__main__":
    unittest.main()

class DebtAndDelegationPolicyTests(unittest.TestCase):
    def test_standard_requires_no_unowned_or_hidden_debt_at_iteration_close(self):
        workflow = (ROOT / "docs/workflow.md").read_text(encoding="utf-8")
        debt = (ROOT / "docs/debt-management.md").read_text(encoding="utf-8")
        self.assertIn("No iteration closes with hidden or ownerless debt", workflow)
        self.assertIn("review date", debt)
        self.assertIn("P0", debt)
        self.assertIn("P1", debt)
        self.assertIn("risk acceptance", debt)
        self.assertIn("technical debt can recur", debt.lower())
        self.assertIn("no process can promise", debt.lower())
        self.assertIn("p0/p1 findings", debt.lower())

    def test_multi_agent_work_has_single_integration_owner_and_verified_handoffs(self):
        agents = (ROOT / "docs/agents-and-tools.md").read_text(encoding="utf-8")
        workflow = (ROOT / "docs/workflow.md").read_text(encoding="utf-8")
        self.assertIn("one accountable integrator", agents)
        self.assertIn("handoff evidence", agents)
        self.assertIn("verify delegated claims independently", workflow)
        self.assertIn("choose parallelism by expected value", agents.lower())

    def test_tiny_work_does_not_require_agents_or_debt_artifacts(self):
        not_our_workflow = (ROOT / "docs/not-our-workflow.md").read_text(encoding="utf-8")
        policy = not_our_workflow.lower()
        self.assertIn("tiny tasks do not require agents", policy)
        self.assertIn("or a new debt record", policy)

    def test_debt_policy_is_linked_from_the_entrypoint(self):
        self.assertIn("docs/debt-management.md", README)
        self.assertTrue((ROOT / "docs/debt-management.md").is_file())

    def test_accepted_debt_has_a_copyable_record_template(self):
        template = ROOT / "templates/technical-debt.md"
        self.assertTrue(template.is_file())
        text = template.read_text(encoding="utf-8").lower()
        for field in ("owner", "evidence", "mitigation", "closure criteria", "review date", "expiry", "risk acceptance"):
            with self.subTest(field=field):
                self.assertIn(field, text)
        self.assertIn("canonical tracker", text)

class CircleCIWorkflowTests(unittest.TestCase):
    def test_circleci_runs_the_standard_checks_without_deploy_authority(self):
        config_path = ROOT / ".circleci/config.yml"
        self.assertTrue(config_path.is_file())
        config = config_path.read_text(encoding="utf-8")
        required = (
            "version: 2.1",
            "cimg/rust@sha256:3289fa7c7faafb9f8b809ce3d777c069cf53298e4ef944437b63955b70d724ef",
            "cimg/python@sha256:eb5b322958c399edc0ebf0dac163c34c63655bd8e11d3fcef8ab802f931686e8",
            "cargo fmt --manifest-path sae/Cargo.toml -- --check",
            "cargo test --locked --manifest-path sae/Cargo.toml",
            "cargo clippy --locked --manifest-path sae/Cargo.toml -- -D warnings",
            "python3 -B -m unittest discover -s tests -v",
            "python3 -m json.tool skills/registry.json",
        )
        for fragment in required:
            with self.subTest(fragment=fragment):
                self.assertIn(fragment, config)
        self.assertNotIn("deploy:", config.lower())
        self.assertNotIn("context:", config.lower())
        workflow_dir = ROOT / ".github/workflows"
        self.assertFalse(
            workflow_dir.exists() and any(workflow_dir.glob("*.yml"))
        )
        self.assertFalse(
            workflow_dir.exists() and any(workflow_dir.glob("*.yaml"))
        )

    def test_sae_roadmap_has_phase_gates_for_runtime_providers_and_release(self):
        roadmap = ROOT / "docs/sae-roadmap.md"
        self.assertTrue(roadmap.is_file())
        text = roadmap.read_text(encoding="utf-8").lower()
        for phrase in (
            "circleci",
            "provider protocol",
            "safe fixture",
            "human approval",
            "codex loads repo",
            "release evidence identifies source",
            "acceptance gate",
        ):
            with self.subTest(phrase=phrase):
                self.assertIn(phrase, text)

class GuidedForgejoAlternativeTests(unittest.TestCase):
    def test_forgejo_is_a_reviewed_choice_not_an_automatic_install(self):
        rows = [
            line.split("\t")
            for line in (ROOT / "sae/catalog.tsv").read_text(encoding="utf-8").splitlines()
            if line and not line.startswith("id\t")
        ]
        matches = [row for row in rows if row[0] == "forgejo"]
        self.assertEqual(len(matches), 1)
        row = matches[0]
        self.assertEqual(row[1:3], ["source-hosting", "service-reference"])
        self.assertEqual(row[4], "v18.0")
        self.assertEqual(row[5], "GPL-3.0-or-later")
        self.assertEqual(row[6], "candidate-review")
        guide = (ROOT / "docs/sae-roadmap.md").read_text(encoding="utf-8").lower()
        self.assertIn("forgejo is a self-hosted git-forge option", guide)
        self.assertIn("must stay opt-in", guide)
        self.assertIn("circleci remains a separate ci choice", guide)

    def test_guided_integrations_are_provider_neutral_and_keep_credentials_out_of_repo(self):
        guide = (ROOT / "docs/sae-roadmap.md").read_text(encoding="utf-8").lower()
        for phrase in (
            "provider-neutral integration layer",
            "github, gitlab, forgejo, and bitbucket",
            "circleci",
            "credential store",
            "no token in repository files, prompts, or logs",
            "git hosting and continuous integration are separate choices",
        ):
            with self.subTest(phrase=phrase):
                self.assertIn(phrase, guide)

    def test_sae_generates_only_the_workflow_for_the_selected_ci_provider(self):
        guide = (ROOT / "docs/sae-roadmap.md").read_text(encoding="utf-8").lower()
        for phrase in (
            "ci provider is selected per project",
            "generate only the workflow for the selected provider",
            "circleci is selected for the standard repository only",
            "do not create github actions here",
        ):
            with self.subTest(phrase=phrase):
                self.assertIn(phrase, guide)
