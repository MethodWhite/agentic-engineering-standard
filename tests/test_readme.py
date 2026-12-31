import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
README = (ROOT / "README.md").read_text()


class ReadmeTests(unittest.TestCase):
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
            "docs/not-our-workflow.md",
            "skills/registry.json",
            "templates/release-evidence.json",
            "scripts/check_release_evidence.py",
            "templates/incident-review.md",
        ):
            with self.subTest(path=path):
                self.assertIn(f"({path})", README)
                self.assertTrue((ROOT / path).is_file())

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
