import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

class MCPGovernanceTests(unittest.TestCase):
    def test_completion_gate_has_a_quick_path_and_verifiable_checklist(self):
        text = (ROOT / "docs/mcp-governance.md").read_text().lower()
        self.assertIn("quick path", text)
        self.assertIn("- [ ]", text)
        for term in ("source review", "runtime load", "positive and negative tests", "monitoring", "rollback"):
            with self.subTest(term=term):
                self.assertIn(term, text)

    def test_lifecycle_and_validation_gates_are_documented(self):
        text = (ROOT / "docs/mcp-governance.md").read_text().lower()
        for term in ("select and approve", "review before installation", "least privilege", "test before relying", "operate, monitor and retire", "not validated", "rollback", "positive and negative tests"):
            with self.subTest(term=term):
                self.assertIn(term, text)

    def test_server_record_captures_provenance_security_and_run_evidence(self):
        text = (ROOT / "templates/mcp-server-record.md").read_text().lower()
        for term in ("immutable ref/digest", "license", "transport", "tools/resources", "identity", "tests", "monitoring", "rollback/removal", "residual risks"):
            with self.subTest(term=term):
                self.assertIn(term, text)

if __name__ == "__main__":
    unittest.main()
