#!/usr/bin/env python3
"""Report whether a task profile's named skills are available in common agent skill roots."""
import argparse
import json
import re
from pathlib import Path

ROOTS = [
    "~/.agents/skills", "~/.codex/skills", "~/.claude/skills",
    "~/.config/opencode/skills", "~/.gemini/skills", "~/.cursor/skills",
    "~/.copilot/skills", "~/.codeium/windsurf/skills",
]

def skill_names(root: Path) -> set[str]:
    names: set[str] = set()
    if not root.exists():
        return names
    for f in root.rglob("SKILL.md"):
        names.add(f.parent.name.lower())
        try:
            head = f.read_text(encoding="utf-8")[:2500]
        except (OSError, UnicodeDecodeError):
            continue
        match = re.search(r"(?m)^name:\s*['\"]?([a-zA-Z0-9_.-]+)", head)
        if match:
            names.add(match.group(1).lower())
    return names

def main() -> int:
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--profile", required=True, help="One of: software-change, security-review, agentic-product, multi-agentic, mcp, frontend-react")
    p.add_argument("--root", action="append", default=[], help="Additional skills root; repeatable")
    p.add_argument("--catalog", default=str(Path(__file__).resolve().parents[1] / "skills/registry.json"))
    args = p.parse_args()
    catalog = json.loads(Path(args.catalog).read_text(encoding="utf-8"))
    if args.profile not in catalog["profiles"]:
        p.error("unknown profile: " + args.profile)
    roots = [Path(x).expanduser() for x in ROOTS + args.root]
    available: set[str] = set()
    for root in roots:
        available |= skill_names(root)
    required = catalog["profiles"][args.profile]
    missing = [name for name in required if name.lower() not in available]
    print(f"profile={args.profile} required={len(required)} available={len(required)-len(missing)} missing={len(missing)}")
    if missing:
        print("Missing skills (use registry links; inspect and install only when task-relevant):")
        for name in missing:
            entry = catalog["skills"].get(name, {})
            print(f"- {name}: {entry.get('source', 'NO_REGISTERED_SOURCE')}")
        return 2
    print("All profile skills detected in configured roots.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
