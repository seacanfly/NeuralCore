from __future__ import annotations

import sys
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))

from ai_task_lease import GitHub, build_lease_record, lease_branch, lease_is_active, lease_owned_by


class TaskLeaseTests(unittest.TestCase):
    def setUp(self) -> None:
        self.now = datetime(2026, 12, 21, 12, 0, tzinfo=timezone.utc)

    def test_lease_expires_and_released_lease_is_inactive(self) -> None:
        active = build_lease_record("M05-001", "agent-a", "provider-a", "feat/task", "a" * 40, 90, self.now)
        self.assertTrue(lease_is_active(active, self.now))
        self.assertFalse(lease_is_active(active, self.now + timedelta(minutes=91)))
        released = dict(active, status="released")
        self.assertFalse(lease_is_active(released, self.now))

    def test_renewal_preserves_original_acquired_at_and_updates_expiry(self) -> None:
        first = build_lease_record("M05-001", "agent-a", "provider-a", "feat/task", "a" * 40, 90, self.now)
        renewed = build_lease_record("M05-001", "agent-a", "provider-a", "feat/task", "b" * 40, 90, self.now + timedelta(minutes=10), first)
        self.assertEqual(renewed["acquired_at"], first["acquired_at"])
        self.assertGreater(renewed["expires_at"], first["expires_at"])
        self.assertEqual(renewed["task_sha"], "b" * 40)

    def test_malformed_active_lease_fails_closed(self) -> None:
        with self.assertRaises(ValueError):
            lease_is_active({"schema_version": 1, "status": "active"}, self.now)
        with self.assertRaises(ValueError):
            lease_is_active({"schema_version": 99, "status": "active", "expires_at": "2026-12-22T00:00:00Z"}, self.now)

    def test_heartbeat_requires_a_live_lease_owned_by_the_same_agent(self) -> None:
        record = build_lease_record("M05-001", "agent-a", "provider-a", "feat/task", "a" * 40, 90, self.now)
        self.assertTrue(lease_owned_by(record, "agent-a", self.now))
        self.assertFalse(lease_owned_by(record, "agent-b", self.now))
        self.assertFalse(lease_owned_by(record, "agent-a", self.now + timedelta(minutes=91)))

    def test_read_and_update_reference_use_correct_git_api_paths(self) -> None:
        gh = GitHub("owner/repo", "test-token")
        self.assertEqual(
            gh.ref_path("locks/M05-001"),
            "/git/ref/heads%2Flocks%2FM05-001",
        )
        self.assertEqual(
            gh.update_ref_path("locks/M05-001"),
            "/git/refs/heads%2Flocks%2FM05-001",
        )

    def test_lease_branch_is_task_scoped_and_task_id_is_validated(self) -> None:
        self.assertEqual(lease_branch("M05-001"), "locks/M05-001")
        with self.assertRaises(ValueError):
            lease_branch("not-a-task")

    def test_rejects_control_characters_in_holder_identity(self) -> None:
        with self.assertRaises(ValueError):
            build_lease_record("M05-001", "agent\\nmalicious", "provider", "feat/task", "a" * 40, 90, self.now)

    def test_rejects_invalid_ttl_or_missing_identity(self) -> None:
        with self.assertRaises(ValueError):
            build_lease_record("M05-001", "", "provider", "feat/task", "a" * 40, 90, self.now)
        with self.assertRaises(ValueError):
            build_lease_record("M05-001", "agent", "provider", "feat/task", "a" * 40, 2, self.now)


if __name__ == "__main__":
    unittest.main()
