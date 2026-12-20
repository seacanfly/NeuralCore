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
    "22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md",
    "23_REQUIREMENTS_TRACEABILITY_MATRIX.md",
    "docs/decisions/ADR-012-ai-operated-git-and-adaptive-roadmap.md",
    "tasks/M00-003-ai-owned-git-and-adaptive-roadmap.md",
    ".github/workflows/repository-backup.yml",
    ".github/workflows/rust-ci.yml",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "rustfmt.toml",
    "src/lib.rs",
    "src/main.rs",
    "src/contracts/health.rs",
    "src/domain/config.rs",
    "src/domain/error.rs",
    "src/domain/health.rs",
    "src/runtime/core.rs",
    "src/adapters/cli.rs",
    "tests/public_api.rs",
    "tests/cli.rs",
    "docs/BUILDING_AND_TESTING.md",
    "docs/FEATURE_VERIFICATION_CATALOG.md",
    "docs/FEATURE_VERIFICATION_STANDARD.md",
    "docs/AI_INTERRUPTION_RECOVERY.md",
    "docs/AI_AUTO_RESUME.md",
    "scripts/ai_auto_resume.py",
    "tests/test_ai_auto_resume.py",
    "scripts/ai_provider_protocol.py",
    "tests/test_ai_provider_protocol.py",
    "scripts/ai_task_lease.py",
    "tests/test_ai_task_lease.py",
    "docs/AI_AGENT_PROVIDER_PROTOCOL.md",
    "docs/schemas/ai-agent-request-v1.schema.json",
    "docs/schemas/ai-agent-response-v1.schema.json",
    ".github/workflows/ai-auto-resume.yml",
    "docs/changes/CP-M04-001-001-topk-seed-inclusive-budget.md",
    "docs/changes/CP-M04-001-002-continuation-integrity.md",
    "docs/changes/CP-M04-001-003-immutable-region-assignments.md",
    "templates/WORKSTREAM_CHECKPOINT.md",
    "workstreams/M04-001.md",
    "templates/FEATURE_VERIFICATION_CARD.md",
    "docs/decisions/ADR-013-minimal-rust-workspace-layout.md",
    "docs/benchmarks/M01-001-frozen-quality-baseline.md",
    "tasks/M01-001-rust-workspace-quality-baseline.md",
    "tasks/M02-001-lif-neuron-dynamics.md",
    "docs/decisions/ADR-014-lif-discrete-time-semantics.md",
    "docs/benchmarks/M02-001-lif-reference-vectors.md",
    "docs/gates/M02_GATE_REVIEW_2026-12-20.md",
    "docs/gates/M03_GATE_REVIEW_2026-12-20.md",
    "tasks/M04-001-sparse-activation.md",
    "docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md",
    "docs/benchmarks/M04-001-sparse-activation-reference-vectors.md",
    "docs/gates/M04_PLANNING_GATE_REVIEW_2026-12-20.md",
    "tasks/M03-001-sparse-graph-and-event-propagation.md",
    "docs/decisions/ADR-015-sparse-graph-and-event-semantics.md",
    "docs/benchmarks/M03-001-sparse-graph-reference-vectors.md",
    "src/domain/neuron.rs",
    "src/domain/graph.rs",
    "src/graph/sparse.rs",
    "src/graph/ids.rs",
    "tests/sparse_graph.rs",
    "examples/sparse_graph_demo.rs",
    "benches/sparse_graph_baseline.rs",
    "src/contracts/neuron.rs",
    "src/neuron/lif.rs",
    "src/simulation/sequence.rs",
    "tests/neuron.rs",
    "examples/lif_demo.rs",
    "benches/lif_baseline.rs",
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


def active_workstream_state_entries_from_ledger(ledger_text: str) -> list[tuple[str, str]]:
    """Return every active or blocked Ledger row without collapsing duplicates."""
    pattern = r"(?m)^- \*\*([A-Z]\d{2}-\d{3})\*\* — (IN_PROGRESS|BLOCKED)\b"
    return re.findall(pattern, ledger_text)


def active_workstream_states_from_ledger(ledger_text: str) -> dict[str, str]:
    """Return states only when every active Task ID appears exactly once."""
    entries = active_workstream_state_entries_from_ledger(ledger_text)
    if len({task_id for task_id, _state in entries}) != len(entries):
        return {}
    return dict(entries)


def active_workstream_ids_from_ledger(ledger_text: str) -> list[str]:
    return list(active_workstream_states_from_ledger(ledger_text))


def checkpoint_execution_state(checkpoint_text: str) -> str | None:
    """Reject a checkpoint whose explicit execution-state markers disagree."""
    states = set(
        re.findall(
            r"Execution status:\s*(ACTIVE|BLOCKED|PAUSED|COMPLETE)\b",
            checkpoint_text,
        )
    )
    return next(iter(states)) if len(states) == 1 else None


def workstream_state_matches(ledger_state: str, checkpoint_state: str | None) -> bool:
    expected = {"IN_PROGRESS": "ACTIVE", "BLOCKED": "BLOCKED"}.get(ledger_state)
    return expected is not None and checkpoint_state == expected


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

    # Validate the frozen M01 Rust workspace/toolchain and CI contract.
    manifest_file = ROOT / "Cargo.toml"
    toolchain_file = ROOT / "rust-toolchain.toml"
    rust_workflow_file = ROOT / ".github/workflows/rust-ci.yml"
    if manifest_file.is_file():
        manifest = manifest_file.read_text(encoding="utf-8")
        for required in (
            'name = "neuralcore"',
            'version = "0.1.0"',
            'edition = "2024"',
            'rust-version = "1.100"',
            'members = ["."]',
            'resolver = "3"',
        ):
            if required not in manifest:
                errors.append("Cargo.toml is missing frozen M01 setting: " + required)
        if "[dependencies]" in manifest or "[dev-dependencies]" in manifest:
            errors.append(
                "M01 baseline must remain free of third-party Rust dependencies; update ADR/benchmark/validator together if this changes"
            )

    if toolchain_file.is_file():
        toolchain = toolchain_file.read_text(encoding="utf-8")
        for required in ('channel = "1.100.1"', 'profile = "minimal"', '"rustfmt"', '"clippy"'):
            if required not in toolchain:
                errors.append("rust-toolchain.toml is missing frozen setting: " + required)

    if rust_workflow_file.is_file():
        workflow = rust_workflow_file.read_text(encoding="utf-8")
        for required in (
            "contents: read",
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "ref: ${{ github.event.pull_request.head.sha || github.sha }}",
            "ubuntu-24.04",
            "windows-2025",
            "x86_64-unknown-linux-gnu",
            "x86_64-pc-windows-msvc",
            "rustc 1.100.1",
            "cargo fmt --all -- --check",
            "cargo check --workspace --all-targets --locked",
            "cargo clippy --workspace --all-targets --locked -- -D warnings",
            "cargo test --workspace --locked",
            "cargo doc --workspace --no-deps --locked",
            "cargo build --workspace --all-targets --locked",
            "cargo run --locked -- health ci-smoke",
        ):
            if required not in workflow:
                errors.append("Rust CI is missing frozen M01 check: " + required)
        if "contents: write" in workflow or "secrets." in workflow:
            errors.append("Rust CI must remain read-only and must not access secrets")

    docs_workflow_file = ROOT / ".github/workflows/docs-ci.yml"
    if docs_workflow_file.is_file():
        docs_workflow = docs_workflow_file.read_text(encoding="utf-8")
        if "ref: ${{ github.event.pull_request.head.sha || github.sha }}" not in docs_workflow:
            errors.append("Documentation CI must check out the exact PR head SHA")

    rust_workflow_file = ROOT / ".github/workflows/rust-ci.yml"
    if rust_workflow_file.is_file():
        rust_workflow = rust_workflow_file.read_text(encoding="utf-8")
        for required in (
            "cargo run --example lif_demo --locked",
            "cargo bench --bench lif_baseline --locked",
            "cargo run --example sparse_graph_demo --locked",
            "cargo bench --bench sparse_graph_baseline --locked",
        ):
            if required not in rust_workflow:
                errors.append("Rust CI is missing frozen feature verification command: " + required)

    # Validate the frozen M02 LIF numerical contract before implementation.
    m02_task = ROOT / "tasks/M02-001-lif-neuron-dynamics.md"
    m02_adr = ROOT / "docs/decisions/ADR-014-lif-discrete-time-semantics.md"
    m02_vectors = ROOT / "docs/benchmarks/M02-001-lif-reference-vectors.md"
    if m02_task.is_file() and m02_adr.is_file() and m02_vectors.is_file():
        task_text = m02_task.read_text(encoding="utf-8")
        adr_text = m02_adr.read_text(encoding="utf-8")
        vector_text = m02_vectors.read_text(encoding="utf-8")
        for required in ("M02-001", "1e-5 mV", "f64", "transactional"):
            if required not in task_text:
                errors.append("M02 task brief is missing frozen requirement: " + required)
        if not any(status in task_text for status in ("Status: READY", "Status: IN_PROGRESS", "Status: ACCEPTED")):
            errors.append("M02 task brief must have an explicit READY or IN_PROGRESS status")
        for required in ("exact exponential", "exp(-h / tau_m)", "step endpoint", "transactional", "not whole-batch atomic", "f64 resolution"):
            if required not in adr_text:
                errors.append("M02 ADR is missing numerical contract: " + required)
        for required in ("Version: 1.0.0", "1e-5 mV", "threshold", "refractory", "100", "pattern[n % 4]", "cargo bench --bench lif_baseline --locked", "failing index"):
            if required not in vector_text:
                errors.append("M02 reference vectors are missing frozen test coverage: " + required)
        gate_review_file = ROOT / "docs/gates/M02_GATE_REVIEW_2026-12-20.md"
        if gate_review_file.is_file():
            gate_review = gate_review_file.read_text(encoding="utf-8")
            for required in ("Decision: ACCEPTED", "AI Verifier: PASS", "50534950415", "50534950527"):
                if required not in gate_review:
                    errors.append("M02 Gate Review is missing acceptance evidence: " + required)

    # Validate the frozen M03 sparse-graph and event-delivery contract.
    m03_task = ROOT / "tasks/M03-001-sparse-graph-and-event-propagation.md"
    m03_adr = ROOT / "docs/decisions/ADR-015-sparse-graph-and-event-semantics.md"
    m03_vectors = ROOT / "docs/benchmarks/M03-001-sparse-graph-reference-vectors.md"
    if m03_task.is_file() and m03_adr.is_file() and m03_vectors.is_file():
        task_text = m03_task.read_text(encoding="utf-8")
        adr_text = m03_adr.read_text(encoding="utf-8")
        vector_text = m03_vectors.read_text(encoding="utf-8")
        for required in ("M03-001", "Status: ACCEPTED", "NeuronId", "SynapseId", "delay_steps", "transactional"):
            if required not in task_text:
                errors.append("M03 task brief is missing frozen requirement: " + required)
        for required in ("Status: Accepted", "generation: u32", "positive integer", "target_id, source_id, synapse_id, event_id", "transactional"):
            if required not in adr_text:
                errors.append("M03 ADR is missing graph/event contract: " + required)
        for required in ("Version: 1.0.0", "Single-edge delay", "Branch and fan-in", "u32::MAX", "cargo bench --bench sparse_graph_baseline --locked"):
            if required not in vector_text:
                errors.append("M03 reference vectors are missing frozen coverage: " + required)

    # Validate the M03 Gate Review and its exact-head/fresh-checkout evidence.
    m03_gate = ROOT / "docs/gates/M03_GATE_REVIEW_2026-12-20.md"
    if m03_gate.is_file():
        gate_text = m03_gate.read_text(encoding="utf-8")
        for required in ("Decision: ACCEPTED", "AI Verifier: PASS", "50538477269", "50538477293", "50538626314", "50538626426", "8804c06915b742a89405b77ad5661efacdadd305", "e2d410b9d8de551718d330075d76f2d0cb991714", "f5537ed2581bad56cc1555b5d57c4946ad346d1c", "50539177281", "50539177331", "50539177249", "17330263047"):
            if required not in gate_text:
                errors.append("M03 Gate Review is missing acceptance evidence: " + required)

    # Validate M04 planning readiness without misreporting it as implemented.
    m04_task = ROOT / "tasks/M04-001-sparse-activation.md"
    m04_adr = ROOT / "docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md"
    m04_vectors = ROOT / "docs/benchmarks/M04-001-sparse-activation-reference-vectors.md"
    m04_gate = ROOT / "docs/gates/M04_PLANNING_GATE_REVIEW_2026-12-20.md"
    readme_file = ROOT / "README.md"
    if m04_task.is_file() and m04_adr.is_file() and m04_vectors.is_file() and m04_gate.is_file():
        task_text = m04_task.read_text(encoding="utf-8")
        adr_text = m04_adr.read_text(encoding="utf-8")
        vector_text = m04_vectors.read_text(encoding="utf-8")
        gate_text = m04_gate.read_text(encoding="utf-8")
        for required in ("M04-001", "Status: READY", "ActivationEngine", "ActivationContinuation", "Recall@K", "False Activation Rate"):
            if required not in task_text:
                errors.append("M04 task brief is missing frozen requirement: " + required)
        for required in ("Status: Accepted", "active frontier", "TopKPerRegionPolicy", "ThresholdInhibitionPolicy", "ActivationContinuation"):
            if required not in adr_text:
                errors.append("M04 ADR is missing planning contract: " + required)
        for required in ("Version: 1.0.0", "Top-K and tie-break", "Sparse scaling fixture", "Recall and false-activation metrics", "Continuation fixture"):
            if required not in vector_text:
                errors.append("M04 reference vectors are missing planning coverage: " + required)
        for required in ("Planning decision: READY", "50541120645", "50541120650", "d6046cf5dce47a503d79c029f7bcbc266eceb28a"):
            if required not in gate_text:
                errors.append("M04 Planning Gate is missing merge/CI evidence: " + required)
        if readme_file.is_file():
            readme = readme_file.read_text(encoding="utf-8")
            for required in (
                "## 唯一功能進度入口",
                "docs/FEATURE_VERIFICATION_CATALOG.md",
            ):
                if required not in readme:
                    errors.append("README must point to the sole feature catalog: " + required)
            for forbidden in (
                "## Status icon legend",
                "## Current feature status",
                "## Automated test coverage on main",
                "## Manual reproduction guide",
                "cargo run --example lif_demo --locked",
                "cargo run --example sparse_graph_demo --locked",
                "cargo test --test sparse_graph",
                "| Capability / function |",
            ):
                if forbidden in readme:
                    errors.append("README duplicates the canonical feature table or test procedures: " + forbidden)

    # Validate requirement IDs and AI delegation/traceability baselines.
    matrix_file = ROOT / "23_REQUIREMENTS_TRACEABILITY_MATRIX.md"
    if matrix_file.is_file():
        matrix = matrix_file.read_text(encoding="utf-8")
        required_ids = (
            [f"FR-{i:03d}" for i in range(1, 18)]
            + [f"FTS-{i:03d}" for i in range(1, 9)]
            + [f"NFR-{i:03d}" for i in range(1, 11)]
        )
        missing_ids = [item for item in required_ids if item not in matrix]
        if missing_ids:
            errors.append(
                "requirements traceability matrix is missing IDs: "
                + ", ".join(missing_ids)
            )

    operating_model = ROOT / "22_AI_OPERATING_MODEL_AND_ADAPTIVE_ROADMAP.md"
    if operating_model.is_file():
        policy = operating_model.read_text(encoding="utf-8")
        for required_phrase in (
            "AI 全權負責的日常操作",
            "exact-head CI",
            "AI Verifier",
            "手動驗證指南標準",
            "依賴式 Gate",
        ):
            if required_phrase not in policy:
                errors.append(
                    "AI operating model is missing required policy section: "
                    + required_phrase
                )

    backup_workflow = ROOT / ".github/workflows/repository-backup.yml"
    if backup_workflow.is_file():
        workflow = backup_workflow.read_text(encoding="utf-8")
        required_backup_steps = (
            "contents: read",
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "git bundle create",
            "git bundle verify",
            "git clone --branch main",
            "scripts/validate_docs.py",
            "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            "retention-days: 90",
        )
        for required in required_backup_steps:
            if required not in workflow:
                errors.append(
                    "repository backup workflow is missing required safeguard: "
                    + required
                )
        if "contents: write" in workflow or "secrets." in workflow:
            errors.append(
                "repository backup workflow must remain read-only and must not access secrets"
            )

    # Validate the guarded, checkpoint-based AI auto-resume runner.
    auto_resume_workflow_file = ROOT / ".github/workflows/ai-auto-resume.yml"
    auto_resume_doc_file = ROOT / "docs/AI_AUTO_RESUME.md"
    auto_resume_doc = (
        auto_resume_doc_file.read_text(encoding="utf-8")
        if auto_resume_doc_file.is_file()
        else ""
    )
    auto_resume_script_file = ROOT / "scripts/ai_auto_resume.py"
    auto_resume_tests_file = ROOT / "tests/test_ai_auto_resume.py"
    if auto_resume_workflow_file.is_file():
        workflow = auto_resume_workflow_file.read_text(encoding="utf-8")
        for required in (
            "workflow_run:",
            "schedule:",
            'cron: "*/15 * * * *"',
            "group: neuralcore-auto-resume-global",
            "queue: max",
            "has_patch",
            "PATCH_OUTPUT_FILE",
            "neuralcore-agent-response-",
            "AGENT_PATCH_GZIP_FILE",
            "NEURALCORE_AGENT_ENDPOINT",
            "NEURALCORE_VERIFIER_ENDPOINT",
            "NEURALCORE_AGENT_PROVIDER_ID",
            "NEURALCORE_VERIFIER_PROVIDER_ID",
            "ai_provider_protocol.py check-config",
            "path: trusted",
            "path: source",
            "NEURALCORE_SOURCE_DIR: ${{ github.workspace }}/source",
            "working-directory: trusted",
            "ai_provider_protocol.py invoke --role implement",
            "ai_provider_protocol.py invoke --role verify",
            'python -m unittest discover -s tests -p "test_ai_auto_resume.py" -v',
            'python -m unittest discover -s tests -p "test_ai_provider_protocol.py" -v',
            'python -m unittest discover -s tests -p "test_ai_task_lease.py" -v',
            "ai_task_lease.py acquire --ttl-minutes 90",
            "ai_task_lease.py release",
            "lease:",
            "release_lease:",
            "failed_ci_is_actionable",
            "jobs_show_runner_execution",
            "gzip.GzipFile",
            "protected_recovery_paths",
            "PROTECTED_RECOVERY_PREFIXES",
            "git diff --cached --binary HEAD",
            "workflow_dispatch:",
            "--stale-minutes 90",
            "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            "actions/download-artifact@37930b1c2abaa49bbe596cd826c3c89aef350131",
            "neuralcore-recovery-",
            "integrate_recovery:",
            "actions/workflows/rust-ci.yml/dispatches",
            "actions/workflows/docs-ci.yml/dispatches",
            "report_recovery_failure:",
            "reconcile_recovery:",
            "python scripts/ai_auto_resume.py reconcile",
            "record_attempt:",
            "Source task HEAD",
            "Source main SHA",
            "VERDICT: PASS",
        ):
            if required not in workflow:
                errors.append("AI auto-resume workflow is missing safeguard: " + required)
        global_permissions = workflow.partition("jobs:")[0]
        if any(
            permission in global_permissions
            for permission in ("contents: write", "pull-requests: write", "issues: write", "actions: write")
        ):
            errors.append("AI auto-resume workflow global permissions must remain read-only")
        if "openai/codex-action@" in workflow or "OPENAI_API_KEY" in workflow:
            errors.append("AI auto-resume workflow must not be locked to a single model provider")
        for job_name, step_id, next_job in (
            ("agent", "agent", "verify"),
            ("review", "verifier", "publish"),
        ):
            job_start = workflow.find(f"  {job_name}:\n")
            job_end = workflow.find(f"  {next_job}:\n", job_start + 1)
            if job_start < 0 or job_end < 0:
                errors.append(f"AI auto-resume is missing job boundary: {job_name} -> {next_job}")
                continue
            job_text = workflow[job_start:job_end]
            step_marker = f"        id: {step_id}\n"
            step_start = job_text.find(step_marker)
            if step_start < 0 or "ai_provider_protocol.py invoke" not in job_text[step_start:]:
                errors.append(f"AI auto-resume is missing provider protocol step {job_name}.{step_id}")
                continue
            after_provider = job_text[step_start + len(step_marker):]
            if job_name == "review" and re.search(r"(?m)^      - ", after_provider):
                errors.append("Read-only verifier provider call must be the final step in review")
            if job_name == "agent":
                if "actions/upload-artifact@" not in after_provider:
                    errors.append("Implementation provider output must be transferred as a bounded artifact")
                if re.search(r"(?m)^      - (?!name: Transfer bounded patch as workflow artifact)", after_provider):
                    errors.append("Only the bounded patch artifact transfer may follow the implementation provider call")
        for required in (
            "last pushed",
            "90 minutes",
            "read-only",
            "NEURALCORE_AGENT_ENDPOINT",
            "NEURALCORE_VERIFIER_ENDPOINT",
            "provider-neutral",
            "ChatGPT UI",
            "cannot",
        ):
            if required.casefold() not in auto_resume_doc.casefold():
                errors.append("AI auto-resume documentation is missing limitation or setup: " + required)
    lease_script_file = ROOT / "scripts/ai_task_lease.py"
    lease_tests_file = ROOT / "tests/test_ai_task_lease.py"
    if lease_script_file.is_file() and lease_tests_file.is_file():
        lease_script = lease_script_file.read_text(encoding="utf-8")
        lease_tests = lease_tests_file.read_text(encoding="utf-8")
        for required in (
            "lease_is_active",
            "lease_owned_by",
            "build_lease_record",
            "ensure_branch",
            "write_lease",
            "update_ref_path",
            "force",
            "lease compare-and-swap",
        ):
            if required not in lease_script:
                errors.append("AI task lease is missing safeguard: " + required)
        for required in (
            "test_lease_expires_and_released_lease_is_inactive",
            "test_renewal_preserves_original_acquired_at_and_updates_expiry",
            "test_lease_branch_is_task_scoped_and_task_id_is_validated",
            "test_read_and_update_reference_use_correct_git_api_paths",
            "test_malformed_active_lease_fails_closed",
            "test_heartbeat_requires_a_live_lease_owned_by_the_same_agent",
            "test_rejects_invalid_ttl_or_missing_identity",
            "test_rejects_control_characters_in_holder_identity",
        ):
            if required not in lease_tests:
                errors.append("AI task lease tests are missing case: " + required)

    provider_protocol_file = ROOT / "scripts/ai_provider_protocol.py"
    provider_tests_file = ROOT / "tests/test_ai_provider_protocol.py"
    if provider_protocol_file.is_file() and provider_tests_file.is_file():
        provider_script = provider_protocol_file.read_text(encoding="utf-8")
        provider_tests = provider_tests_file.read_text(encoding="utf-8")
        for required in (
            'PROTOCOL_VERSION = "1.0"',
            "validate_endpoint",
            "provider_pair_configured",
            "build_request",
            "validate_response",
            "MAX_PATCH_BYTES",
            "NoRedirectHandler",
        ):
            if required not in provider_script:
                errors.append("AI provider protocol client is missing safeguard: " + required)
        for required in (
            "test_accepts_two_distinct_https_provider_roles",
            "test_rejects_missing_or_same_provider_identity",
            "test_requires_https_and_rejects_credentials_query_and_private_hosts",
            "test_valid_implementation_patch_is_accepted",
            "test_completed_status_requires_a_nonempty_patch",
            "test_implementation_response_rejects_identity_mismatch_and_extra_fields",
            "test_verifier_must_return_explicit_pass_or_fail",
        ):
            if required not in provider_tests:
                errors.append("AI provider protocol tests are missing case: " + required)

    if auto_resume_script_file.is_file() and auto_resume_tests_file.is_file():
        script = auto_resume_script_file.read_text(encoding="utf-8")
        tests = auto_resume_tests_file.read_text(encoding="utf-8")
        for required in (
            "exact_ci_state",
            "select_unique_candidate",
            "has_attempt_marker",
            "has_open_recovery_pr",
            "is_same_repository_pr",
            "is_stale",
            "branch_sha",
            "branch_endpoint_path",
            "execution_state_allows_resume",
            "comparison_allows_resume",
            "active_task_states",
            "ledger_checkpoint_state_matches",
            "failed_ci_is_actionable",
            "jobs_show_runner_execution",
            "auto_resume_configured",
            "recovery_pr_candidates",
            "reconcile",
            "mergeable",
        ):
            if required not in script:
                errors.append("AI auto-resume coordinator is missing guard: " + required)
        for required in (
            "active_workstream_states_from_ledger",
        "active_workstream_state_entries_from_ledger",
            "checkpoint_execution_state",
            "workstream_state_matches",
            "test_docs_validator_parses_active_workstream_markdown",
            "test_docs_validator_finds_blocked_workstream_and_rejects_ambiguity",
            "test_ledger_state_parser_preserves_the_state_not_only_the_task_id",
            "test_duplicate_active_ledger_task_ids_are_rejected",
            "test_ledger_and_checkpoint_states_must_match",
            "test_checkpoint_status_rejects_conflicting_markers",
            "test_ledger_state_and_checkpoint_state_mapping_is_strict",
            "test_candidate_selection_refuses_multiple_active_task_prs",
            "test_finds_exactly_the_active_task_row",
            "test_auto_resume_requires_explicit_secret_configured_flag",
            "test_does_not_invent_task_when_index_is_ambiguous",
            "test_attempt_marker_is_specific_to_task_and_sha",
            "test_auto_resume_rejects_fork_pull_requests",
            "test_recovery_pr_lookup_rejects_fork_owned_branch",
            "test_exact_head_ci_requires_both_workflows_and_green_conclusions",
            "test_pending_or_failed_ci_never_counts_as_pass",
            "test_slash_in_git_branch_is_url_encoded_for_branch_api",
            "test_resume_state_guard_allows_active_and_blocked_but_not_paused",
            "test_branch_comparison_rejects_behind_or_diverged_history",
            "test_recovery_controls_and_transient_ci_context_are_protected",
            "test_task_code_and_only_active_checkpoint_remain_editable",
            "test_provider_calls_are_isolated_and_artifact_transfer_is_bounded",
            "test_documentation_ci_runs_all_recovery_test_suites",
            "test_verification_job_runs_all_recovery_unit_suites",
            "test_provider_calls_use_trusted_main_scripts_and_isolated_task_source",
            "test_recovery_patch_policy_uses_trusted_main_checkout",
            "test_runner_allocation_failure_is_not_an_actionable_code_failure",
            "test_failed_ci_is_actionable_only_after_a_runner_executes_steps",
            "test_reconcile_candidates_only_include_same_repository_bot_prs",
        ):
            if required not in tests:
                errors.append("AI auto-resume unit tests are missing case: " + required)

    # Reject a few known obsolete routine-owner-approval statements that
    # contradict GOV-AUTONOMY-001. Reserved owner-only actions remain allowed.
    obsolete_policy_phrases = (
        "owner alone records ACCEPTED",
        "the owner inspects the complete diff and decides whether to merge manually",
        "the owner must manually confirm all applicable CI jobs are green before merging",
        "必須由專案負責人接受後，才可進下一階段",
    )
    for markdown in ROOT.rglob("*.md"):
        if ".git" in markdown.parts:
            continue
        content = markdown.read_text(encoding="utf-8")
        for phrase in obsolete_policy_phrases:
            if phrase.casefold() in content.casefold():
                errors.append(
                    f"obsolete owner-approval policy remains in {markdown.relative_to(ROOT)}: {phrase}"
                )

    # Enforce one canonical progress table and dynamically validate its linked guides.
    catalog_file = ROOT / "docs/FEATURE_VERIFICATION_CATALOG.md"
    guide_paths: set[str] = set()
    if catalog_file.is_file():
        catalog = catalog_file.read_text(encoding="utf-8")
        for required in (
            "## 2. 功能進度與驗收總表",
            "## 3. 唯一來源的維護規則",
        ):
            if required not in catalog:
                errors.append("feature catalog is missing canonical section: " + required)

        feature_section = catalog.partition("## 2. 功能進度與驗收總表")[2]
        feature_section = feature_section.partition("\n## ")[0]
        for line in feature_section.splitlines():
            if not line.lstrip().startswith("|"):
                continue
            cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
            if len(cells) < 7 or cells[0] == "功能":
                continue
            status = cells[1]
            if not any(token in status for token in ("✅", "🧪", "🔄", "❌")):
                continue
            links = re.findall(r"\[[^\]]+\]\(([^)]+)\)", line)
            guides = [
                target.split("#", 1)[0]
                for target in links
                if target.startswith("verification/")
            ]
            if not guides:
                errors.append("implemented/in-progress catalog row has no standalone guide: " + line)
                continue
            for target in guides:
                candidate = (catalog_file.parent / target).resolve()
                try:
                    relative = candidate.relative_to(ROOT.resolve()).as_posix()
                except ValueError:
                    errors.append("catalog guide link escapes repository: " + target)
                    continue
                if not candidate.is_file():
                    errors.append("catalog guide file missing: " + target)
                    continue
                guide_paths.add(relative)

    canonical_catalog = ROOT / "docs/FEATURE_VERIFICATION_CATALOG.md"
    duplicate_headings = (
        "## Current feature status",
        "## Current feature table",
        "## 功能進度與驗收總表",
        "## 功能驗收總表",
    )
    duplicate_table_headers = (
        re.compile(r"^\s*\|\s*(?:功能|領域|capability\s*/\s*function)\s*\|\s*(?:狀態|目前狀態|status)\s*\|", re.IGNORECASE),
    )
    for markdown in ROOT.rglob("*.md"):
        if ".git" in markdown.parts or markdown.resolve() == canonical_catalog.resolve():
            continue
        content = markdown.read_text(encoding="utf-8")
        if any(heading in content for heading in duplicate_headings):
            errors.append(
                f"duplicate feature-progress section outside canonical catalog: {markdown.relative_to(ROOT)}"
            )
        for line in content.splitlines():
            if any(pattern.search(line) for pattern in duplicate_table_headers):
                errors.append(
                    f"duplicate feature-progress table outside canonical catalog: {markdown.relative_to(ROOT)}"
                )
                break

    if readme_file.is_file():
        readme = readme_file.read_text(encoding="utf-8")
        if re.search(r"^\s*(?:cargo\s+(?:test|run|bench)|python\s+scripts/validate_docs\.py)\b", readme, re.MULTILINE):
            errors.append("README must link to test guides instead of containing runnable test procedures")

    required_guide_sections = (
        "## 1. 測試這",
        "## 2. 前置條件和完整起點",
        "## 3. 執行",
        "## 4. 每項測試在驗證什麼",
        "## 5. 預期結果與錯誤回報",
    )
    for relative in sorted(guide_paths):
        guide = ROOT / relative
        guide_text = guide.read_text(encoding="utf-8")
        for heading in required_guide_sections:
            if heading not in guide_text:
                errors.append(f"test guide {relative} is missing self-contained section: {heading}")
        if "git clone https://github.com/seacanfly/NeuralCore.git" not in guide_text:
            errors.append("test guide must include a complete repository starting point: " + relative)
        if "git status --short" not in guide_text:
            errors.append("test guide must explain safe handling of an existing local clone: " + relative)
        if "git rev-parse HEAD" not in guide_text:
            errors.append("test guide must identify the exact commit being tested: " + relative)
        if "作業系統" not in guide_text:
            errors.append("test guide must state supported operating systems: " + relative)
        if "必要工具" not in guide_text:
            errors.append("test guide must list required tools and versions: " + relative)
        if not any(term in guide_text for term in ("Repository 根目錄", "工作目錄")):
            errors.append("test guide must state its working directory: " + relative)
        if "exit code" not in guide_text.casefold():
            errors.append("test guide must specify expected exit codes: " + relative)
        if "PowerShell" not in guide_text:
            errors.append("test guide must explain exit-code handling for PowerShell: " + relative)

    # Validate durable AI workstream checkpoint and interruption recovery policy.
    recovery_file = ROOT / "docs/AI_INTERRUPTION_RECOVERY.md"
    checkpoint_template = ROOT / "templates/WORKSTREAM_CHECKPOINT.md"
    m04_checkpoint = ROOT / "workstreams/M04-001.md"
    handoff_template = ROOT / "templates/HANDOFF.md"
    task_template = ROOT / "templates/TASK_BRIEF.md"
    report_template = ROOT / "templates/IMPLEMENTATION_REPORT.md"
    ledger_file = ROOT / "PROJECT_LEDGER.md"
    agents_file = ROOT / "AGENTS.md"
    status_file = ROOT / "01_PROJECT_STATUS.md"

    if recovery_file.is_file():
        recovery_text = recovery_file.read_text(encoding="utf-8")
        for required in (
            "Message delivery timed out",
            "workstreams/<TASK-ID>.md",
            "遠端操作可能已成功",
            "mergeable=false",
            "最後持久化 commit",
            "唯一下一個安全動作",
        ):
            if required not in recovery_text:
                errors.append("interruption recovery policy is missing mandatory rule: " + required)

    if checkpoint_template.is_file():
        checkpoint_text = checkpoint_template.read_text(encoding="utf-8")
        for required in (
            "## 1. Identity and live refs",
            "## 4. Completed work",
            "## 5. Current work in progress",
            "## 6. Tests and CI evidence",
            "## 8. Next single allowed action",
            "## 9. Explicitly forbidden next actions",
            "## 10. Recovery integrity",
        ):
            if required not in checkpoint_text:
                errors.append("workstream checkpoint template is missing section: " + required)

    if m04_checkpoint.is_file():
        checkpoint_text = m04_checkpoint.read_text(encoding="utf-8")
        valid_execution_states = (
            "Execution status: ACTIVE",
            "Execution status: BLOCKED",
            "Execution status: PAUSED",
            "Execution status: COMPLETE",
        )
        if not any(state in checkpoint_text for state in valid_execution_states):
            errors.append("active M04 workstream checkpoint is missing a recognized execution status")
        for required in (
            "Live main SHA:",
            "Task branch live HEAD:",
            "mergeable: false",
            "Frozen Top-K vector inconsistency",
            "Next single allowed action",
        ):
            if required not in checkpoint_text:
                errors.append("active M04 workstream checkpoint is missing verified handoff state: " + required)

    if ledger_file.is_file():
        ledger_text = ledger_file.read_text(encoding="utf-8")
        if "active_workstream_ids_from_ledger" not in globals():
            errors.append("documentation validator is missing active workstream detection")
        if "workstreams/M04-001.md" not in ledger_text:
            errors.append("PROJECT_LEDGER must retain the completed M04 workstream checkpoint")

        active_task_entries = active_workstream_state_entries_from_ledger(ledger_text)
        active_task_states = active_workstream_states_from_ledger(ledger_text)
        active_task_ids = list(active_task_states)
        if len(active_task_entries) != len(active_task_states):
            errors.append("PROJECT_LEDGER contains duplicate active/blocked Task ID rows")
        if len(active_task_ids) > 1:
            errors.append(
                "PROJECT_LEDGER must identify at most one active or blocked workstream; "
                f"found {active_task_ids}"
            )
        for task_id in active_task_ids:
            active_checkpoint = ROOT / "workstreams" / f"{task_id}.md"
            if not active_checkpoint.is_file():
                errors.append(f"active workstream checkpoint is missing: {active_checkpoint.relative_to(ROOT)}")
                continue
            active_text = active_checkpoint.read_text(encoding="utf-8")
            checkpoint_state = checkpoint_execution_state(active_text)
            if not workstream_state_matches(active_task_states[task_id], checkpoint_state):
                errors.append(
                    f"{task_id} Ledger state {active_task_states[task_id]} does not match "
                    f"checkpoint execution state {checkpoint_state}"
                )
            for required in (
                "Task branch live HEAD:",
                "PR mergeable:",
                "Last durable checkpoint commit:",
                "Local Owner clone/worktree/uncommitted changes:",
                "## 5. Current work in progress",
                "## 6. Tests and CI evidence",
                "## 8. Next single allowed action",
                "## 10. Recovery integrity",
            ):
                if required not in active_text:
                    errors.append(f"{task_id} checkpoint is missing recovery field: {required}")

    if agents_file.is_file():
        agents_text = agents_file.read_text(encoding="utf-8")
        if "docs/AI_INTERRUPTION_RECOVERY.md" not in agents_text or "workstreams/<TASK-ID>.md" not in agents_text:
            errors.append("AGENTS.md must make interruption recovery and pushed workstream checkpoints mandatory")

    if task_template.is_file() and "workstreams/<TASK-ID>.md" not in task_template.read_text(encoding="utf-8"):
        errors.append("Task Brief template must record the unique workstream checkpoint path")

    if report_template.is_file():
        report_text = report_template.read_text(encoding="utf-8")
        if "## Owner-facing feature verification (required)" in report_text:
            errors.append("Implementation Report must not create a second feature progress table")
        for required in (
            "docs/FEATURE_VERIFICATION_CATALOG.md",
            "docs/verification/",
            "workstreams/<TASK-ID>.md",
        ):
            if required not in report_text:
                errors.append("Implementation Report must point to canonical feature docs and workstream checkpoint: " + required)

    if handoff_template.is_file():
        handoff_text = handoff_template.read_text(encoding="utf-8")
        if "workstreams/<TASK-ID>.md" not in handoff_text or "docs/AI_INTERRUPTION_RECOVERY.md" not in handoff_text:
            errors.append("HANDOFF template must point to the unique workstream checkpoint and recovery policy")

    if status_file.is_file():
        status_text = status_file.read_text(encoding="utf-8")
        for obsolete in ("Live main HEAD", "Latest main Documentation CI", "Latest main Rust CI", "當前能力階段："):
            if obsolete in status_text:
                errors.append("01_PROJECT_STATUS must not store volatile feature/HEAD/CI snapshot: " + obsolete)

    # Historical changelog entries may describe a past planning release, but must date the statement.
    changelog_file = ROOT / "CHANGELOG.md"
    if changelog_file.is_file():
        changelog = changelog_file.read_text(encoding="utf-8")
        for line in changelog.splitlines():
            if "M04 implementation has not started" in line and "at the time of this planning release" not in line:
                errors.append("CHANGELOG M04 planning note must be explicitly historical, not current status")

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
