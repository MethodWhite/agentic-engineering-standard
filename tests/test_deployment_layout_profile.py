import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


class DeploymentLayoutProfileTests(unittest.TestCase):
    def test_profile_registers_layout_skill_and_operational_gates(self):
        registry = json.loads((ROOT / "skills/registry.json").read_text(encoding="utf-8"))
        required = registry["profiles"]["deployment-operations"]
        self.assertIn("deployment-layout-hygiene", required)
        self.assertIn("systematic-debugging", required)
        self.assertIn("verification-before-completion", required)
        self.assertIn("secrets-scan", required)

    def test_skill_requires_live_reference_inventory_and_safe_cleanup(self):
        skill = (ROOT / "skills/deployment-layout-hygiene/SKILL.md").read_text(encoding="utf-8")
        for phrase in (
            "inventory",
            "systemd",
            "rollback",
            "secrets",
            "Do not delete",
        ):
            self.assertIn(phrase.lower(), skill.lower())


if __name__ == "__main__":
    unittest.main()
