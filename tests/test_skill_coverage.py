import contextlib
import importlib.util
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "check-skill-coverage.py"
SPEC = importlib.util.spec_from_file_location("check_skill_coverage", SCRIPT)
MODULE = importlib.util.module_from_spec(SPEC)
assert SPEC and SPEC.loader
SPEC.loader.exec_module(MODULE)


class SkillCoverageTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(dir=SCRIPT.parents[1], prefix=".skill-check-")
        self.root = Path(self.tmp.name)
        self.skills = self.root / "skills"
        self.skills.mkdir()
        self.catalog = self.root / "registry.json"
        self.catalog.write_text(json.dumps({
            "profiles": {"sample": ["alpha", "beta"]},
            "skills": {
                "alpha": {"source": "https://example.test/alpha"},
                "beta": {"source": "https://example.test/beta"},
            },
        }), encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def test_skill_detects_frontmatter_name_not_only_directory(self):
        folder = self.skills / "arbitrary-folder"
        folder.mkdir()
        (folder / "SKILL.md").write_text("---\nname: alpha\ndescription: x\n---\n", encoding="utf-8")
        self.assertIn("alpha", MODULE.skill_names(self.skills))

    def test_profile_succeeds_when_all_required_skills_exist(self):
        for name in ("alpha", "beta"):
            folder = self.skills / name
            folder.mkdir()
            (folder / "SKILL.md").write_text(f"---\nname: {name}\n---\n", encoding="utf-8")
        output = io.StringIO()
        with patch("sys.argv", [str(SCRIPT), "--profile", "sample", "--catalog", str(self.catalog), "--root", str(self.skills)]), contextlib.redirect_stdout(output):
            self.assertEqual(MODULE.main(), 0)
        self.assertIn("missing=0", output.getvalue())

    def test_profile_reports_missing_skill_and_exact_source(self):
        output = io.StringIO()
        with patch("sys.argv", [str(SCRIPT), "--profile", "sample", "--catalog", str(self.catalog), "--root", str(self.skills)]), contextlib.redirect_stdout(output):
            self.assertEqual(MODULE.main(), 2)
        self.assertIn("alpha: https://example.test/alpha", output.getvalue())
        self.assertIn("beta: https://example.test/beta", output.getvalue())


if __name__ == "__main__":
    unittest.main()
