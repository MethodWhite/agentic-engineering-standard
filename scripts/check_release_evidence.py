#!/usr/bin/env python3
"""Validate a tool-neutral production release evidence manifest.

This checks completeness and source/artifact/runtime identity. It cannot prove
that evidence is truthful; reviewers must inspect the referenced command output
and query the live runtime independently before approving a release.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any


def _need(value: Any, path: str, errors: list[str]) -> None:
    if value is None or value == "" or value == [] or value == {}:
        errors.append(f"missing required field: {path}")
    elif isinstance(value, str) and value.strip().lower().startswith(("replace-with", "todo", "changeme", "<fill")):
        errors.append(f"placeholder must be replaced: {path}")


def _object(data: dict[str, Any], key: str, errors: list[str]) -> dict[str, Any]:
    value = data.get(key)
    if value is None:
        return {}
    if not isinstance(value, dict):
        errors.append(f"{key} must be an object")
        return {}
    return value


def validate(data: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    if data.get("schema_version") != 1:
        errors.append("schema_version must be 1")
    _need(data.get("project"), "project", errors)
    risk = data.get("risk")
    if risk not in {"tiny", "normal", "high-risk", "production"}:
        errors.append("risk must be tiny, normal, high-risk, or production")

    source = _object(data, "source", errors)
    source_id = source.get("revision") or source.get("tree_sha256")
    if risk == "production":
        _need(source_id, "source.revision or source.tree_sha256", errors)
        if not isinstance(source.get("worktree_clean"), bool):
            errors.append("source.worktree_clean must be true or false")
        if not source.get("revision") and source.get("tree_sha256"):
            _need(source.get("path"), "source.path when using a source tree hash", errors)
        if source.get("worktree_clean") is False:
            _need(source.get("diff_sha256"), "source.diff_sha256 for dirty source", errors)

    services = data.get("services") or []
    if not isinstance(services, list) or not services or not all(isinstance(x, str) and x for x in services):
        errors.append("services must be a non-empty list of service names")
        services = []

    artifacts = data.get("artifacts") or []
    runtime = data.get("runtime") or []
    if not isinstance(artifacts, list):
        errors.append("artifacts must be a list")
        artifacts = []
    if not isinstance(runtime, list):
        errors.append("runtime must be a list")
        runtime = []
    artifact_by_service: dict[str, dict[str, Any]] = {}
    runtime_by_service: dict[str, list[dict[str, Any]]] = {}
    for artifact in artifacts:
        if not isinstance(artifact, dict):
            errors.append("each artifacts entry must be an object")
            continue
        name = artifact.get("service")
        if not name:
            errors.append("artifact is missing service")
            continue
        if name in artifact_by_service:
            errors.append(f"duplicate artifact evidence for service: {name}")
        artifact_by_service[name] = artifact
        for key in ("reference", "digest", "source_revision"):
            _need(artifact.get(key), f"artifacts[{name}].{key}", errors)
        if source_id and artifact.get("source_revision") != source_id:
            errors.append(f"artifact source revision for {name} does not match source")

    for instance in runtime:
        if not isinstance(instance, dict):
            errors.append("each runtime entry must be an object")
            continue
        name = instance.get("service")
        if not name:
            errors.append("runtime evidence is missing service")
            continue
        runtime_by_service.setdefault(name, []).append(instance)

    for name in services:
        artifact = artifact_by_service.get(name)
        instances = runtime_by_service.get(name, [])
        if not artifact:
            errors.append(f"missing artifact evidence for service: {name}")
        if not instances:
            errors.append(f"missing runtime evidence for service: {name}")
        for instance in instances:
            _need(instance.get("instance"), f"runtime[{name}].instance", errors)
            _need(instance.get("artifact_digest"), f"runtime[{name}].artifact_digest", errors)
            _need(instance.get("health"), f"runtime[{name}].health", errors)
            if instance.get("health") != "healthy":
                errors.append(f"runtime service {name} is not healthy")
            if source_id and instance.get("source_revision") != source_id:
                errors.append(f"runtime source revision for {name} does not match source")
            if artifact and instance.get("artifact_digest") != artifact.get("digest"):
                errors.append(f"runtime artifact digest for {name} does not match built artifact")

    if risk in {"high-risk", "production"}:
        validation = _object(data, "validation", errors)
        for key in ("regression", "smoke"):
            if validation.get(key) != "pass":
                errors.append(f"validation.{key} must be pass")
        if not isinstance(validation.get("evidence"), list) or not validation.get("evidence"):
            errors.append("validation.evidence must list exact commands/results")

    if risk == "production":
        backup = _object(data, "backup", errors)
        _need(backup.get("reference"), "backup.reference", errors)
        if backup.get("integrity") != "verified":
            errors.append("backup integrity must be verified")
        if backup.get("restore_drill") not in {"tested", "not_required"}:
            errors.append("backup.restore_drill must be tested or not_required")
        if backup.get("restore_drill") == "not_required":
            _need(backup.get("restore_rationale"), "backup.restore_rationale", errors)
        rollback = _object(data, "rollback", errors)
        _need(rollback.get("artifact_digest"), "rollback.artifact_digest", errors)
        _need(rollback.get("command_reference"), "rollback.command_reference", errors)
        if rollback.get("verified") is not True:
            errors.append("rollback.verified must be true")

    alerting = _object(data, "alerting", errors)
    if alerting.get("in_scope") is True:
        for key in ("failure_path", "recovery_path", "duplicate_suppression"):
            if alerting.get(key) != "pass":
                errors.append(f"alerting.{key} must be pass when alerting is in scope")
        if not isinstance(alerting.get("evidence"), list) or not alerting.get("evidence"):
            errors.append("alerting.evidence must list exact test/observation evidence")

    return errors


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(f"usage: {Path(argv[0]).name} <release-evidence.json>", file=sys.stderr)
        return 2
    path = Path(argv[1])
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"invalid evidence file: {exc}", file=sys.stderr)
        return 2
    if not isinstance(data, dict):
        print("release evidence must be a JSON object", file=sys.stderr)
        return 2

    errors = validate(data)
    if errors:
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        print(f"release evidence: FAIL ({len(errors)} issue(s))", file=sys.stderr)
        return 1
    print("release evidence: PASS (structural checks only; inspect evidence independently)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
