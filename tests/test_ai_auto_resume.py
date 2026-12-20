from __future__ import annotations

import sys
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))

from validate_docs import (  # noqa: E402
    active_workstream_ids_from_ledger,
    active_workstream_states_from_ledger,
    active_workstream_state_entries_from_ledger,
    checkpoint_execution_state,
    workstream_state_matches,
)
from ai_auto_resume import (  # noqa: E402
    active_task_ids,
    active_task_states,
    auto_resume_configured,
    branch_endpoint_path,
    comparison_allows_resume,
    attempt_marker,
    checkpoint_field,
    checkpoint_status,
    exact_ci_state,
    failed_ci_is_actionable,
    jobs_show_runner_execution,
    execution_state_allows_resume,
    has_attempt_marker,
    has_open_recovery_pr,
    is_recovery_branch,
    is_same_repository_pr,
    is_stale,
    ledger_checkpoint_state_matches,
    protected_recovery_paths,
    recovery_pr_candidates,
    recovery_lease_details,
    select_unique_candidate,
)


class ActiveTaskParsingTests(unittest.TestCase):
    def test_docs_validator_parses_active_workstream_markdown(self) -> None:
        ledger = """
- **M04-001** — COMPLETE / ACCEPTED / MERGED
- **M05-001** — IN_PROGRESS (implementation active)
- **M06-001** — PLANNED
"""
        self.assertEqual(active_workstream_ids_from_ledger(ledger), ["M05-001"])

    def test_docs_validator_finds_blocked_workstream_and_rejects_ambiguity(self) -> None:
        blocked = "- **M05-001** — BLOCKED (awaiting exact-head CI)"
        self.assertEqual(active_workstream_ids_from_ledger(blocked), ["M05-001"])
        ambiguous = (
            "- **M05-001** — IN_PROGRESS\n"
            "- **M05-002** — BLOCKED\n"
        )
        self.assertEqual(
            active_workstream_ids_from_ledger(ambiguous),
            ["M05-001", "M05-002"],
        )

    def test_ledger_state_parser_preserves_the_state_not_only_the_task_id(self) -> None:
        ledger = (
            "- **M05-001** — IN_PROGRESS (implementation active)\n"
            "- **M05-002** — BLOCKED (awaiting dependency)\n"
        )
        expected = {"M05-001": "IN_PROGRESS", "M05-002": "BLOCKED"}
        self.assertEqual(active_workstream_states_from_ledger(ledger), expected)
        self.assertEqual(active_task_states(ledger), expected)
        self.assertEqual(
            active_workstream_ids_from_ledger(ledger),
            ["M05-001", "M05-002"],
        )

    def test_duplicate_active_ledger_task_ids_are_rejected(self) -> None:
        ledger = (
            "- **M05-001** — IN_PROGRESS (first row)\n"
            "- **M05-001** — BLOCKED (duplicate row)\n"
        )
        self.assertEqual(active_workstream_state_entries_from_ledger(ledger), [
            ("M05-001", "IN_PROGRESS"),
            ("M05-001", "BLOCKED"),
        ])
        self.assertEqual(active_workstream_states_from_ledger(ledger), {})
        self.assertEqual(active_task_states(ledger), {})
        self.assertEqual(active_task_ids(ledger), [])

    def test_ledger_and_checkpoint_states_must_match(self) -> None:
        self.assertTrue(ledger_checkpoint_state_matches("IN_PROGRESS", "ACTIVE"))
        self.assertTrue(ledger_checkpoint_state_matches("BLOCKED", "BLOCKED"))
        self.assertFalse(ledger_checkpoint_state_matches("IN_PROGRESS", "BLOCKED"))
        self.assertFalse(ledger_checkpoint_state_matches("BLOCKED", "ACTIVE"))
        self.assertFalse(ledger_checkpoint_state_matches("READY", "ACTIVE"))

    def test_checkpoint_status_rejects_conflicting_markers(self) -> None:
        consistent = (
            "Execution status: ACTIVE\n"
            "Execution status: ACTIVE\n"
        )
        conflicting = (
            "Execution status: ACTIVE\n"
            "Execution status: BLOCKED\n"
        )
        self.assertEqual(checkpoint_execution_state(consistent), "ACTIVE")
        self.assertIsNone(checkpoint_execution_state(conflicting))

    def test_auto_resume_requires_explicit_secret_configured_flag(self) -> None:
        self.assertTrue(auto_resume_configured("true"))
        self.assertTrue(auto_resume_configured(" TRUE "))
        self.assertFalse(auto_resume_configured("false"))
        self.assertFalse(auto_resume_configured(""))
        self.assertFalse(auto_resume_configured(None))

    def test_slash_in_git_branch_is_url_encoded_for_branch_api(self) -> None:
        self.assertEqual(
            branch_endpoint_path("feat/M05-001-snapshot-roundtrip-ready"),
            "/branches/feat%2FM05-001-snapshot-roundtrip-ready",
        )

    def test_branch_comparison_rejects_behind_or_diverged_history(self) -> None:
        self.assertTrue(comparison_allows_resume({"status": "ahead", "behind_by": 0}))
        self.assertTrue(comparison_allows_resume({"status": "identical", "behind_by": 0}))
        self.assertFalse(comparison_allows_resume({"status": "behind", "behind_by": 1}))
        self.assertFalse(comparison_allows_resume({"status": "diverged", "behind_by": 2}))
        self.assertFalse(comparison_allows_resume({"status": "ahead", "behind_by": 1}))
        self.assertFalse(comparison_allows_resume({"status": "ahead"}))

    def test_ledger_state_and_checkpoint_state_mapping_is_strict(self) -> None:
        self.assertTrue(ledger_checkpoint_state_matches("IN_PROGRESS", "ACTIVE"))
        self.assertTrue(ledger_checkpoint_state_matches("BLOCKED", "BLOCKED"))
        self.assertFalse(ledger_checkpoint_state_matches("IN_PROGRESS", "BLOCKED"))
        self.assertFalse(ledger_checkpoint_state_matches("BLOCKED", "ACTIVE"))

    def test_resume_state_guard_allows_active_and_blocked_but_not_paused(self) -> None:
        self.assertTrue(execution_state_allows_resume("ACTIVE"))
        self.assertTrue(execution_state_allows_resume("BLOCKED"))
        self.assertFalse(execution_state_allows_resume("PAUSED"))

    def test_finds_exactly_the_active_task_row(self) -> None:
        ledger = """
- **M04-001** — COMPLETE / ACCEPTED / MERGED
- **M05-001** — IN_PROGRESS (implementation active)
- **M06-001** — PLANNED
"""
        self.assertEqual(active_task_ids(ledger), ["M05-001"])

    def test_finds_blocked_task_but_not_completed_task(self) -> None:
        ledger = """
- **M04-001** — COMPLETE
- **M05-001** — BLOCKED (awaiting exact-head CI)
"""
        self.assertEqual(active_task_ids(ledger), ["M05-001"])

    def test_candidate_selection_refuses_multiple_active_task_prs(self) -> None:
        one = {"task_id": "M05-001"}
        self.assertEqual(select_unique_candidate([one]), one)
        self.assertIsNone(select_unique_candidate([]))
        with self.assertRaises(RuntimeError):
            select_unique_candidate([one, {"task_id": "M05-002"}])

    def test_does_not_invent_task_when_index_is_ambiguous(self) -> None:
        ledger = """
- **M05-001** — IN_PROGRESS
- **M05-002** — BLOCKED
"""
        self.assertEqual(len(active_task_ids(ledger)), 2)

    def test_checkpoint_status_and_branch_are_read_from_checkpoint(self) -> None:
        checkpoint = """
> **Execution status: ACTIVE** — continue from the next safe action.
- Task branch: feat/M05-001-snapshot-roundtrip-ready
- Last durable checkpoint commit: abcdef0123456789
"""
        self.assertEqual(checkpoint_status(checkpoint), "ACTIVE")
        self.assertEqual(
            checkpoint_field(checkpoint, "Task branch"),
            "feat/M05-001-snapshot-roundtrip-ready",
        )


class RecoveryPRReconciliationTests(unittest.TestCase):
    def test_recovery_pr_body_parses_lease_metadata_for_release(self) -> None:
        body = (
            "Task ID: M05-001\n"
            "Task PR: #50\n"
            "Lease holder: github-actions:123456:1\n"
        )
        self.assertEqual(
            recovery_lease_details(body),
            ("M05-001", "github-actions:123456:1"),
        )

    def test_recovery_pr_body_rejects_missing_or_malformed_lease_metadata(self) -> None:
        self.assertIsNone(recovery_lease_details("Task ID: M05-001\n"))
        self.assertIsNone(
            recovery_lease_details(
                "Task ID: invalid\nLease holder: github-actions:123456:1\n"
            )
        )

    def test_reconcile_candidates_only_include_same_repository_bot_prs(self) -> None:
        pull_requests = [
            {
                "number": 1,
                "head": {
                    "ref": "bot/auto-resume/M05-001-123",
                    "repo": {"full_name": "seacanfly/NeuralCore"},
                },
                "base": {"ref": "feat/M05-001-snapshot-roundtrip-ready"},
            },
            {
                "number": 2,
                "head": {
                    "ref": "bot/auto-resume/M05-001-124",
                    "repo": {"full_name": "attacker/NeuralCore"},
                },
                "base": {"ref": "feat/M05-001-snapshot-roundtrip-ready"},
            },
            {
                "number": 3,
                "head": {
                    "ref": "bot/auto-resume/M05-001-125",
                    "repo": {"full_name": "seacanfly/NeuralCore"},
                },
                "base": {"ref": "main"},
            },
            {
                "number": 4,
                "head": {
                    "ref": "feature/unrelated",
                    "repo": {"full_name": "seacanfly/NeuralCore"},
                },
                "base": {"ref": "feat/M05-001-snapshot-roundtrip-ready"},
            },
        ]
        self.assertEqual(
            [pr["number"] for pr in recovery_pr_candidates(
                pull_requests, "seacanfly/NeuralCore"
            )],
            [1],
        )


class RecoveryPatchGuardTests(unittest.TestCase):
    def test_verification_job_runs_all_recovery_unit_suites(self) -> None:
        workflow = (
            Path(__file__).resolve().parents[1]
            / ".github/workflows/ai-auto-resume.yml"
        ).read_text(encoding="utf-8")
        verify = workflow.split("  verify:\n", 1)[1].split("\n  review:\n", 1)[0]
        self.assertIn('test_ai_auto_resume.py', verify)
        self.assertIn('test_ai_provider_protocol.py', verify)
        self.assertIn('test_ai_task_lease.py', verify)

    def test_documentation_ci_runs_all_recovery_test_suites(self) -> None:
        workflow = (
            Path(__file__).resolve().parents[1]
            / ".github/workflows/docs-ci.yml"
        ).read_text(encoding="utf-8")
        self.assertIn('test_ai_auto_resume.py', workflow)
        self.assertIn('test_ai_provider_protocol.py', workflow)
        self.assertIn('test_ai_task_lease.py', workflow)

    def test_provider_calls_are_isolated_and_artifact_transfer_is_bounded(self) -> None:
        workflow = (
            Path(__file__).resolve().parents[1]
            / ".github/workflows/ai-auto-resume.yml"
        ).read_text(encoding="utf-8")
        self.assertIn("group: neuralcore-auto-resume-global", workflow)
        self.assertIn("queue: max", workflow)
        agent = workflow.split("  agent:\n", 1)[1].split("\n  verify:\n", 1)[0]
        review = workflow.split("  review:\n", 1)[1].split("\n  publish:\n", 1)[0]
        for job, step_id in ((agent, "id: agent"), (review, "id: verifier")):
            self.assertIn(step_id, job)
            after_provider = job.split(step_id, 1)[1]
            self.assertNotIn("openai/codex-action@", job)
            self.assertIn("ai_provider_protocol.py invoke", job)
            if step_id == "id: agent":
                self.assertIn("actions/upload-artifact@", after_provider)
            else:
                self.assertNotRegex(after_provider, r"(?m)^      - ")

    def test_paused_task_blocks_new_and_inflight_recovery_publication(self) -> None:
        self.assertFalse(execution_state_allows_resume("PAUSED"))

        source = (
            Path(__file__).resolve().parents[1] / "scripts/ai_auto_resume.py"
        ).read_text(encoding="utf-8")
        candidate = source.split("def candidate_from_pr(", 1)[1].split(
            "\ndef select_unique_candidate", 1
        )[0]
        pause_guard = candidate.index("if not execution_state_allows_resume(status):")
        force_marker = candidate.index("if not force and has_attempt_marker")
        self.assertLess(pause_guard, force_marker)

        workflow = (
            Path(__file__).resolve().parents[1]
            / ".github/workflows/ai-auto-resume.yml"
        ).read_text(encoding="utf-8")
        self.assertIn("cancel-in-progress: false", workflow)
        self.assertIn("queue: max", workflow)
        publish = workflow.split("  publish:\n", 1)[1].split(
            "\n  record_attempt:", 1
        )[0]
        source_guard = publish.split(
            "- name: Confirm source branch has not advanced", 1
        )[1].split("- name: Publish recovery PR", 1)[0]
        self.assertIn('test "$live_sha" = "$SOURCE_SHA"', source_guard)
        self.assertIn('test "$live_main_sha" = "$MAIN_SHA"', source_guard)

        release = workflow.split("  release_lease:\n", 1)[1].split(
            "\n  integrate_recovery:", 1
        )[0]
        self.assertIn("if: always()", release)
        self.assertIn("python scripts/ai_task_lease.py release", release)

    def test_stop_procedure_documents_remote_cancellation_limit(self) -> None:
        root = Path(__file__).resolve().parents[1]
        recovery = (root / "docs/AI_INTERRUPTION_RECOVERY.md").read_text(
            encoding="utf-8"
        )
        auto_resume = (root / "docs/AI_AUTO_RESUME.md").read_text(
            encoding="utf-8"
        )
        for marker in (
            "Execution status",
            "PAUSED",
            "Cancel workflow",
            "source SHA",
            "client disconnect",
            "provider-side",
        ):
            self.assertIn(marker, recovery)
            self.assertIn(marker, auto_resume)

    def test_recovery_patch_policy_uses_trusted_main_checkout(self) -> None:
        workflow = (
            Path(__file__).resolve().parents[1]
            / ".github/workflows/ai-auto-resume.yml"
        ).read_text(encoding="utf-8")
        verify = workflow.split("  verify:\n", 1)[1].split("\n  review:\n", 1)[0]
        self.assertIn("path: trusted", verify)
        self.assertIn("path: source", verify)
        self.assertIn('os.path.join(os.environ["GITHUB_WORKSPACE"], "trusted", "scripts")', verify)
        self.assertIn('protected_recovery_paths(paths, os.environ["TASK_ID"])', verify)

    def test_provider_calls_use_trusted_main_scripts_and_isolated_task_source(self) -> None:
        workflow = (
            Path(__file__).resolve().parents[1]
            / ".github/workflows/ai-auto-resume.yml"
        ).read_text(encoding="utf-8")
        self.assertIn("path: trusted", workflow)
        self.assertIn("path: source", workflow)
        self.assertIn("NEURALCORE_SOURCE_DIR: ${{ github.workspace }}/source", workflow)
        self.assertIn("working-directory: trusted", workflow)
        self.assertIn("ref: main", workflow)

    def test_recovery_controls_and_transient_ci_context_are_protected(self) -> None:
        paths = [
            ".github/workflows/ai-auto-resume.yml",
            "scripts/ai_auto_resume.py",
            "scripts/validate_docs.py",
            "docs/AI_INTERRUPTION_RECOVERY.md",
            "docs/AI_AUTO_RESUME.md",
            "AGENTS.md",
            "tests/test_ai_auto_resume.py",
            "PROJECT_LEDGER.md",
            "docs/FEATURE_VERIFICATION_CATALOG.md",
            "tasks/M05-001-versioned-state-persistence.md",
            "docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md",
            "docs/benchmarks/M05-001-persistence-reference-vectors.md",
            "docs/verification/M05-001-versioned-snapshot.md",
            "scripts/ai_provider_protocol.py",
            "scripts/ai_task_lease.py",
            "tests/test_ai_provider_protocol.py",
            "tests/test_ai_task_lease.py",
            "docs/AI_AGENT_PROVIDER_PROTOCOL.md",
            "docs/schemas/ai-agent-request-v1.schema.json",
            "docs/schemas/ai-agent-response-v1.schema.json",
            "templates/HANDOFF.md",
            "templates/WORKSTREAM_CHECKPOINT.md",
            ".ai-auto-resume-ci-context-123.md",
            "src/persistence/snapshot.rs",
            "workstreams/M05-001.md",
        ]
        self.assertEqual(
            protected_recovery_paths(paths, "M05-001"),
            [
                ".ai-auto-resume-ci-context-123.md",
                ".github/workflows/ai-auto-resume.yml",
                "AGENTS.md",
                "PROJECT_LEDGER.md",
                "docs/AI_AGENT_PROVIDER_PROTOCOL.md",
                "docs/AI_AUTO_RESUME.md",
                "docs/AI_INTERRUPTION_RECOVERY.md",
                "docs/FEATURE_VERIFICATION_CATALOG.md",
                "docs/benchmarks/M05-001-persistence-reference-vectors.md",
                "docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md",
                "docs/schemas/ai-agent-request-v1.schema.json",
                "docs/schemas/ai-agent-response-v1.schema.json",
                "docs/verification/M05-001-versioned-snapshot.md",
                "scripts/ai_auto_resume.py",
                "scripts/ai_provider_protocol.py",
                "scripts/ai_task_lease.py",
                "scripts/validate_docs.py",
                "tasks/M05-001-versioned-state-persistence.md",
                "templates/HANDOFF.md",
                "templates/WORKSTREAM_CHECKPOINT.md",
                "tests/test_ai_auto_resume.py",
                "tests/test_ai_provider_protocol.py",
                "tests/test_ai_task_lease.py",
            ],
        )

    def test_task_code_and_only_active_checkpoint_remain_editable(self) -> None:
        self.assertEqual(
            protected_recovery_paths(
                ["src/persistence/snapshot.rs", "workstreams/M05-001.md"],
                "M05-001",
            ),
            [],
        )
        self.assertEqual(
            protected_recovery_paths(["workstreams/M04-001.md"], "M05-001"),
            ["workstreams/M04-001.md"],
        )


class ResumeGuardTests(unittest.TestCase):
    def test_stale_detection_uses_utc_commit_age(self) -> None:
        now = datetime(2026, 12, 21, 12, 0, tzinfo=timezone.utc)
        self.assertTrue(is_stale(now - timedelta(minutes=91), now, 90))
        self.assertFalse(is_stale(now - timedelta(minutes=89), now, 90))
        self.assertFalse(is_stale(now + timedelta(minutes=1), now, 90))

    def test_attempt_marker_is_specific_to_task_and_sha(self) -> None:
        sha = "a" * 40
        comments = [{"body": attempt_marker("M05-001", sha)}]
        self.assertTrue(has_attempt_marker(comments, "M05-001", sha))
        self.assertFalse(has_attempt_marker(comments, "M05-002", sha))
        self.assertFalse(has_attempt_marker(comments, "M05-001", "b" * 40))

    def test_auto_resume_rejects_fork_pull_requests(self) -> None:
        same_repo = {"head": {"repo": {"full_name": "seacanfly/NeuralCore"}}}
        fork = {"head": {"repo": {"full_name": "contributor/NeuralCore"}}}
        self.assertTrue(is_same_repository_pr(same_repo, "seacanfly/NeuralCore"))
        self.assertFalse(is_same_repository_pr(fork, "seacanfly/NeuralCore"))
        self.assertFalse(is_same_repository_pr({}, "seacanfly/NeuralCore"))

    def test_recovery_pr_lookup_rejects_fork_owned_branch(self) -> None:
        fork_pr = {
            "head": {
                "ref": "bot/auto-resume/M05-001-123",
                "repo": {"full_name": "contributor/NeuralCore"},
            },
            "base": {"ref": "feat/M05-001-snapshot-roundtrip-ready"},
        }
        same_repo_pr = {
            "head": {
                "ref": "bot/auto-resume/M05-001-124",
                "repo": {"full_name": "seacanfly/NeuralCore"},
            },
            "base": {"ref": "feat/M05-001-snapshot-roundtrip-ready"},
        }
        self.assertFalse(is_same_repository_pr(fork_pr, "seacanfly/NeuralCore"))
        self.assertTrue(is_same_repository_pr(same_repo_pr, "seacanfly/NeuralCore"))

    def test_only_bot_recovery_pr_for_same_base_blocks_another_attempt(self) -> None:
        prs = [
            {
                "head": {
                    "ref": "bot/auto-resume/M05-001-123",
                    "repo": {"full_name": "seacanfly/NeuralCore"},
                },
                "base": {"ref": "feat/M05-001-snapshot-roundtrip-ready"},
            }
        ]
        self.assertTrue(
            has_open_recovery_pr(
                prs,
                "feat/M05-001-snapshot-roundtrip-ready",
                "seacanfly/NeuralCore",
            )
        )
        self.assertFalse(
            has_open_recovery_pr(prs, "feat/M05-002-example", "seacanfly/NeuralCore")
        )
        fork_prs = [
            {
                "head": {
                    "ref": "bot/auto-resume/M05-001-124",
                    "repo": {"full_name": "contributor/NeuralCore"},
                },
                "base": {"ref": "feat/M05-001-snapshot-roundtrip-ready"},
            }
        ]
        self.assertFalse(
            has_open_recovery_pr(
                fork_prs,
                "feat/M05-001-snapshot-roundtrip-ready",
                "seacanfly/NeuralCore",
            )
        )
        self.assertTrue(is_recovery_branch("bot/auto-resume/M05-001-123"))
        self.assertFalse(is_recovery_branch("feat/M05-001-example"))

    def test_exact_head_ci_requires_both_workflows_and_green_conclusions(self) -> None:
        sha = "c" * 40
        runs = [
            {
                "name": "Rust CI",
                "head_sha": sha,
                "status": "completed",
                "conclusion": "success",
                "created_at": "2026-12-21T00:00:00Z",
            },
            {
                "name": "Documentation CI",
                "head_sha": sha,
                "status": "completed",
                "conclusion": "success",
                "created_at": "2026-12-21T00:01:00Z",
            },
        ]
        self.assertEqual(exact_ci_state(runs, sha), (True, False, "both exact-head CI workflows passed"))

    def test_runner_allocation_failure_is_not_an_actionable_code_failure(self) -> None:
        runs = [
            {"id": 11, "name": "Rust CI", "head_sha": "a" * 40, "status": "completed", "conclusion": "failure"},
            {"id": 12, "name": "Documentation CI", "head_sha": "a" * 40, "status": "completed", "conclusion": "success"},
        ]
        self.assertFalse(jobs_show_runner_execution([{"runner_id": 0, "steps": []}]))
        self.assertFalse(failed_ci_is_actionable(runs, "a" * 40, {11: [{"runner_id": 0, "steps": []}]}))

    def test_failed_ci_is_actionable_only_after_a_runner_executes_steps(self) -> None:
        runs = [
            {"id": 21, "name": "Rust CI", "head_sha": "b" * 40, "status": "completed", "conclusion": "failure"},
            {"id": 22, "name": "Documentation CI", "head_sha": "b" * 40, "status": "completed", "conclusion": "success"},
        ]
        jobs = {21: [{"runner_id": 123, "steps": [
            {"name": "Checkout", "conclusion": "success"},
            {"name": "Run tests", "conclusion": "failure"},
        ]}]}
        self.assertTrue(failed_ci_is_actionable(runs, "b" * 40, jobs))
        self.assertFalse(failed_ci_is_actionable(runs, "b" * 40, {}))

    def test_pending_or_failed_ci_never_counts_as_pass(self) -> None:
        sha = "d" * 40
        pending = [
            {
                "name": "Rust CI",
                "head_sha": sha,
                "status": "in_progress",
                "conclusion": None,
                "created_at": "2026-12-21T00:00:00Z",
            },
            {
                "name": "Documentation CI",
                "head_sha": sha,
                "status": "completed",
                "conclusion": "success",
                "created_at": "2026-12-21T00:01:00Z",
            },
        ]
        self.assertFalse(exact_ci_state(pending, sha)[0])

        failed = [
            {
                "name": "Rust CI",
                "head_sha": sha,
                "status": "completed",
                "conclusion": "failure",
                "created_at": "2026-12-21T00:00:00Z",
            },
            {
                "name": "Documentation CI",
                "head_sha": sha,
                "status": "completed",
                "conclusion": "success",
                "created_at": "2026-12-21T00:01:00Z",
            },
        ]
        complete, has_failure, _ = exact_ci_state(failed, sha)
        self.assertTrue(complete)
        self.assertTrue(has_failure)


if __name__ == "__main__":
    unittest.main()
