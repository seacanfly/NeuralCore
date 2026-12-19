#!/usr/bin/env python3
"""Dependency-free validation for the NeuralCore specification repository."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REQUIRED_FILES = (
    "AGENTS.md",
    "README.md",
    "00_START_HERE.md",
    "01_PROJECT_STATUS.md",
    "06_ROADMAP_AND_ACCEPTANCE.md",
    "19_MILESTONE_EXECUTION_SPEC.md",
    "20_EVALUATION_AND_GATE_POLICY.md",
    "21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md",
    "PROJECT_LEDGER.md",
    "MODEL_PORTABLE_CONTEXT.md",
    "templates/TASK_BRIEF.md",
    "templates/CHANGE_PROPOSAL.md",
    "templates/IMPLEMENTATION_REPORT.md",
    "templates/HANDOFF.md",
    "templates/ADR_TEMPLATE.md",
    "templates/BENCHMARK_SPEC.md",
    "templates/INCIDENT_REPORT.md",
    "templates/MILESTONE_GATE_REVIEW.md",
    "docs/research/TECHNOLOGY_RADAR.md",
    "docs/PROTOTYPE_AND_CI_POLICY.md",
    "docs/REPOSITORY_BOOTSTRAP.md",
)


def fail(message: str) -> None:
    print(f"FAIL: {message}", file=sys.stderr)


def main() -> int:
    errors: list[str] = []

    for relative in REQUIRED_FILES:
        if not (ROOT / relative).is_file():
            errors.append(f"required file missing: {relative}")

    milestone_file = ROOT / "19_MILESTONE_EXECUTION_SPEC.md"
    if milestone_file.is_file():
        text = milestone_file.read_text(encoding="utf-8")
        found = re.findall(r"^## (M\d{2})\s*/", text, flags=re.MULTILINE)
        expected = [f"M{i:02d}" for i in range(18)]
        if found != expected:
            errors.append(
                "milestone headings must appear exactly once and in order M00..M17; "
                f"found: {found}"
            )

    # Validate local Markdown links. External URLs and in-page anchors are not fetched.
    for markdown in ROOT.rglob("*.md"):
        if ".git" in markdown.parts:
            continue
        content = markdown.read_text(encoding="utf-8")
        for target in re.findall(r"\[[^\]]+\]\(([^)]+)\)", content):
            target = target.strip()
            if not target or target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            path_part = target.split("#", 1)[0]
            if not path_part:
                continue
            candidate = (markdown.parent / path_part).resolve()
            try:
                candidate.relative_to(ROOT.resolve())
            except ValueError:
                errors.append(f"link escapes repository: {markdown.relative_to(ROOT)} -> {target}")
                continue
            if not candidate.exists():
                errors.append(f"broken local link: {markdown.relative_to(ROOT)} -> {target}")

    if errors:
        for error in errors:
            fail(error)
        return 1

    print(f"PASS: {len(REQUIRED_FILES)} required files present.")
    print("PASS: milestone sequence is exactly M00 through M17.")
    print("PASS: local Markdown links resolve inside the repository.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
