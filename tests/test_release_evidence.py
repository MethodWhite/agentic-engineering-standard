import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
CHECKER = ROOT / "scripts" / "check_release_evidence.py"


def valid_manifest():
    return {
        "schema_version": 1,
        "risk": "production",
        "project": "example",
        "source": {"revision": "abc123", "worktree_clean": True},
        "services": ["web"],
        "artifacts": [
            {"service": "web", "reference": "registry/web:abc123", "digest": "sha256:artifact", "source_revision": "abc123"}
        ],
        "runtime": [
            {"service": "web", "instance": "host/container-1", "artifact_digest": "sha256:artifact", "source_revision": "abc123", "health": "healthy"}
        ],
        "validation": {"regression": "pass", "smoke": "pass", "evidence": ["pytest -q: 20 passed", "HTTP /readyz: 200"]},
        "backup": {"reference": "snapshot-1", "integrity": "verified", "restore_drill": "not_required", "restore_rationale": "No data/schema change."},
        "rollback": {"artifact_digest": "sha256:previous", "verified": True, "command_reference": "runbook.md#rollback"},
        "alerting": {
            "in_scope": True,
            "failure_path": "pass",
            "recovery_path": "pass",
            "duplicate_suppression": "pass",
            "evidence": ["fake-mailbox test and one scheduled post-deploy check"],
        },
    }


class ReleaseEvidenceTests(unittest.TestCase):
    def run_checker(self, manifest):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "release.json"
            path.write_text(json.dumps(manifest), encoding="utf-8")
            return subprocess.run(
                [sys.executable, str(CHECKER), str(path)],
                capture_output=True,
                text=True,
                check=False,
            )

    def test_valid_production_evidence_passes(self):
        result = self.run_checker(valid_manifest())
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("release evidence: PASS", result.stdout)

    def test_runtime_artifact_must_match_built_artifact(self):
        manifest = valid_manifest()
        manifest["runtime"][0]["artifact_digest"] = "sha256:stale"
        result = self.run_checker(manifest)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("does not match", result.stderr)

    def test_every_declared_service_must_have_runtime_evidence(self):
        manifest = valid_manifest()
        manifest["services"].append("mail")
        result = self.run_checker(manifest)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("missing runtime evidence", result.stderr)

    def test_production_needs_a_verified_backup_and_rollback(self):
        manifest = valid_manifest()
        manifest["backup"]["integrity"] = "unknown"
        result = self.run_checker(manifest)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("backup integrity", result.stderr)

    def test_in_scope_alerting_requires_failure_recovery_and_dedup_checks(self):
        manifest = valid_manifest()
        manifest["alerting"]["recovery_path"] = "not_run"
        result = self.run_checker(manifest)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("recovery_path", result.stderr)

    def test_dirty_production_source_requires_a_diff_hash(self):
        manifest = valid_manifest()
        manifest["source"]["worktree_clean"] = False
        result = self.run_checker(manifest)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("source.diff_sha256", result.stderr)

    def test_unfilled_template_cannot_pass(self):
        result = subprocess.run(
            [sys.executable, str(CHECKER), str(ROOT / "templates" / "release-evidence.json")],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("placeholder must be replaced", result.stderr)

    def test_malformed_nested_shape_is_rejected_without_traceback(self):
        manifest = valid_manifest()
        manifest["source"] = ["not", "an", "object"]
        result = self.run_checker(manifest)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("source must be an object", result.stderr)
        self.assertNotIn("Traceback", result.stderr)


if __name__ == "__main__":
    unittest.main()
