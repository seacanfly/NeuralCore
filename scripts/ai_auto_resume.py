#!/usr/bin/env python3
"""Guarded GitHub-backed detection and integration for NeuralCore AI auto-resume."""

from __future__ import annotations

import argparse
import base64
import datetime as dt
import json
import os
import re
import sys
import time
import subprocess
import urllib.error
import urllib.parse
import urllib.request
from typing import Any

API_ROOT = "https://api.github.com"
REQUIRED_CI = ("Rust CI", "Documentation CI")
RECOVERY_PREFIX = "bot/auto-resume/"
MARKER_PREFIX = "<!-- neuralcore-auto-resume:"
DEFAULT_STALE_MINUTES = 90
PROTECTED_RECOVERY_PATHS = frozenset({
    "AGENTS.md",
    "PROJECT_LEDGER.md",
    "docs/FEATURE_VERIFICATION_CATALOG.md",
    "scripts/ai_auto_resume.py",
    "scripts/ai_provider_protocol.py",
    "scripts/ai_task_lease.py",
    "scripts/validate_docs.py",
    "tests/test_ai_auto_resume.py",
    "tests/test_ai_provider_protocol.py",
    "tests/test_ai_task_lease.py",
    "docs/AI_AUTO_RESUME.md",
    "docs/AI_AGENT_PROVIDER_PROTOCOL.md",
    "docs/AI_INTERRUPTION_RECOVERY.md",
    "docs/schemas/ai-agent-request-v1.schema.json",
    "docs/schemas/ai-agent-response-v1.schema.json",
    "templates/HANDOFF.md",
    "templates/WORKSTREAM_CHECKPOINT.md",
})
PROTECTED_RECOVERY_PREFIXES = (
    "tasks/",
    "docs/decisions/",
    "docs/benchmarks/",
    "docs/gates/",
    "docs/verification/",
)



def protected_recovery_paths(
    paths: list[str], active_task_id: str | None = None
) -> list[str]:
    """Protect governance/specs and allow only the active task checkpoint."""
    active_checkpoint = f"workstreams/{active_task_id}.md" if active_task_id else None
    return sorted(
        path for path in paths
        if path in PROTECTED_RECOVERY_PATHS
        or path.startswith(".github/workflows/")
        or path.startswith(".ai-auto-resume-ci-context-")
        or path.startswith(PROTECTED_RECOVERY_PREFIXES)
        or (path.startswith("workstreams/") and path != active_checkpoint)
    )



class GitHub:
    def __init__(self, repository: str, token: str) -> None:
        if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repository):
            raise ValueError("Invalid repository name")
        if not token:
            raise ValueError("GITHUB_TOKEN is required")
        self.repository = repository
        self.token = token

    def request(self, method: str, path: str, body: dict[str, Any] | None = None) -> Any:
        url = API_ROOT + "/repos/" + self.repository + path
        data = None if body is None else json.dumps(body).encode("utf-8")
        request = urllib.request.Request(
            url,
            data=data,
            method=method,
            headers={
                "Accept": "application/vnd.github+json",
                "Authorization": "Bearer " + self.token,
                "X-GitHub-Api-Version": "2022-11-28",
                "Content-Type": "application/json",
                "User-Agent": "NeuralCore-Auto-Resume",
            },
        )
        try:
            with urllib.request.urlopen(request, timeout=25) as response:
                payload = response.read()
                return None if not payload else json.loads(payload.decode("utf-8"))
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", errors="replace")
            raise RuntimeError(
                f"GitHub API {method} {path} failed ({error.code}): {detail[:1200]}"
            ) from error
        except urllib.error.URLError as error:
            raise RuntimeError(f"GitHub API connection failed: {error}") from error

    def get_file(self, path: str, ref: str) -> str | None:
        query = urllib.parse.urlencode({"ref": ref})
        try:
            result = self.request(
                "GET",
                "/contents/" + urllib.parse.quote(path, safe="/") + "?" + query,
            )
        except RuntimeError as error:
            if "failed (404)" in str(error):
                return None
            raise
        if not isinstance(result, dict) or result.get("encoding") != "base64":
            raise RuntimeError(f"Unexpected GitHub contents response for {path}")
        return base64.b64decode(result.get("content", "")).decode("utf-8")

    def open_pull_requests(self) -> list[dict[str, Any]]:
        result = self.request("GET", "/pulls?state=open&per_page=100")
        return result if isinstance(result, list) else []

    def branch_sha(self, branch: str) -> str:
        result = self.request(
            "GET", branch_endpoint_path(branch)
        )
        return result["commit"]["sha"]

    def compare_commits(self, base: str, head: str) -> dict[str, Any]:
        base_ref = urllib.parse.quote(base, safe="")
        head_ref = urllib.parse.quote(head, safe="")
        result = self.request("GET", f"/compare/{base_ref}...{head_ref}")
        return result if isinstance(result, dict) else {}

    def commit_time(self, sha: str) -> dt.datetime:
        result = self.request("GET", "/commits/" + urllib.parse.quote(sha))
        timestamp = (
            result.get("commit", {}).get("committer", {}).get("date")
            or result.get("commit", {}).get("author", {}).get("date")
        )
        if not timestamp:
            raise RuntimeError(f"Commit {sha} has no timestamp")
        return parse_timestamp(timestamp)

    def branch_runs(self, branch: str) -> list[dict[str, Any]]:
        query = urllib.parse.urlencode({"branch": branch, "per_page": 100})
        result = self.request("GET", "/actions/runs?" + query)
        return result.get("workflow_runs", []) if isinstance(result, dict) else []

    def workflow_run_jobs(self, run_id: int) -> list[dict[str, Any]]:
        result = self.request("GET", f"/actions/runs/{run_id}/jobs?per_page=100")
        return result.get("jobs", []) if isinstance(result, dict) else []

    def issue_comments(self, number: int) -> list[dict[str, Any]]:
        result = self.request("GET", f"/issues/{number}/comments?per_page=100")
        return result if isinstance(result, list) else []

    def comment(self, number: int, body: str) -> None:
        self.request("POST", f"/issues/{number}/comments", {"body": body})


def parse_timestamp(value: str) -> dt.datetime:
    parsed = dt.datetime.fromisoformat(value.replace("Z", "+00:00"))
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=dt.timezone.utc)
    return parsed.astimezone(dt.timezone.utc)


def active_task_states(ledger: str) -> dict[str, str]:
    """Return active task states only when each active Task ID occurs once."""
    pattern = re.compile(
        r"(?m)^- \*\*([A-Z]\d{2}-\d{3})\*\*\s+—\s+(IN_PROGRESS|BLOCKED)\b"
    )
    entries = pattern.findall(ledger)
    if len({task_id for task_id, _state in entries}) != len(entries):
        return {}
    return dict(entries)


def active_task_ids(ledger: str) -> list[str]:
    return list(active_task_states(ledger))


def ledger_checkpoint_state_matches(
    ledger_state: str | None, checkpoint_state: str | None
) -> bool:
    expected = {"IN_PROGRESS": "ACTIVE", "BLOCKED": "BLOCKED"}.get(ledger_state or "")
    return expected is not None and checkpoint_state == expected


def comparison_allows_resume(result: dict[str, Any]) -> bool:
    return (
        result.get("status") in ("ahead", "identical")
        and result.get("behind_by") == 0
    )


def auto_resume_configured(value: str | None) -> bool:
    return bool(value and value.strip().lower() == "true")


def execution_state_allows_resume(status: str | None) -> bool:
    # BLOCKED tasks may be re-evaluated, but the agent must obey their recorded
    # blocker/Gate and cannot promote the task merely by restarting.
    return status in ("ACTIVE", "BLOCKED")


def branch_endpoint_path(branch: str) -> str:
    return "/branches/" + urllib.parse.quote(branch, safe="")


def checkpoint_status(checkpoint: str) -> str | None:
    """Return a status only when every explicit checkpoint marker agrees."""
    statuses = set(
        re.findall(r"Execution status:\s*(ACTIVE|BLOCKED|PAUSED|COMPLETE)\b", checkpoint)
    )
    return next(iter(statuses)) if len(statuses) == 1 else None


def checkpoint_field(checkpoint: str, name: str) -> str | None:
    pattern = re.compile(r"(?m)^\s*-\s*" + re.escape(name) + r":\s*(.*?)\s*$")
    match = pattern.search(checkpoint)
    if not match:
        return None
    value = match.group(1).strip().strip(chr(96))
    return value or None


def is_stale(
    commit_time: dt.datetime,
    now: dt.datetime,
    stale_minutes: int = DEFAULT_STALE_MINUTES,
) -> bool:
    if commit_time > now:
        return False
    return (now - commit_time).total_seconds() >= stale_minutes * 60


def attempt_marker(task_id: str, sha: str) -> str:
    return f"{MARKER_PREFIX}{task_id}:{sha} -->"


def has_attempt_marker(
    comments: list[dict[str, Any]], task_id: str, sha: str
) -> bool:
    marker = attempt_marker(task_id, sha)
    return any(marker in str(comment.get("body", "")) for comment in comments)


def is_recovery_branch(branch: str) -> bool:
    return branch.startswith(RECOVERY_PREFIX)

def recovery_lease_details(body: str) -> tuple[str, str] | None:
    """Extract the task-scoped lease owner from a recovery PR body."""
    task_match = re.search(r"(?m)^Task ID:\s*([A-Z]\d{2}-\d{3})\s*$", body)
    holder_match = re.search(r"(?m)^Lease holder:\s*(.+)\s*$", body)
    if not task_match or not holder_match:
        return None
    return task_match.group(1), holder_match.group(1).strip()


def is_same_repository_pr(pr: dict[str, Any], repository: str) -> bool:
    return pr.get("head", {}).get("repo", {}).get("full_name") == repository


def has_open_recovery_pr(
    pull_requests: list[dict[str, Any]], task_branch: str, repository: str
) -> bool:
    return any(
        pr.get("base", {}).get("ref") == task_branch
        and is_recovery_branch(pr.get("head", {}).get("ref", ""))
        and is_same_repository_pr(pr, repository)
        for pr in pull_requests
    )


def jobs_show_runner_execution(jobs: list[dict[str, Any]]) -> bool:
    """A failed CI run is actionable only after a runner executed job steps."""
    return any(
        job.get("runner_id") not in (None, 0) and bool(job.get("steps"))
        for job in jobs
    )


def failed_ci_is_actionable(
    runs: list[dict[str, Any]],
    sha: str,
    jobs_by_run: dict[int, list[dict[str, Any]]],
) -> bool:
    """Reject pre-runner failures (runner_id=0 / no steps) as infrastructure faults."""
    exact = [run for run in runs if run.get("head_sha") == sha]
    failed_runs: list[dict[str, Any]] = []
    for workflow_name in REQUIRED_CI:
        candidates = [run for run in exact if run.get("name") == workflow_name]
        if not candidates:
            return False
        latest = max(
            candidates,
            key=lambda item: (
                int(item.get("run_attempt", 1)),
                item.get("updated_at", ""),
                item.get("created_at", ""),
            ),
        )
        if latest.get("status") != "completed":
            return False
        if latest.get("conclusion") != "success":
            failed_runs.append(latest)
    if not failed_runs:
        return False
    for run in failed_runs:
        run_id = run.get("id")
        if not isinstance(run_id, int) or not jobs_show_runner_execution(jobs_by_run.get(run_id, [])):
            return False
    return True


def exact_ci_state(
    runs: list[dict[str, Any]], sha: str
) -> tuple[bool, bool, str]:
    exact = [run for run in runs if run.get("head_sha") == sha]
    selected: list[dict[str, Any]] = []
    for workflow_name in REQUIRED_CI:
        candidates = [run for run in exact if run.get("name") == workflow_name]
        if not candidates:
            return False, False, f"{workflow_name} has no run for {sha[:8]}"
        latest = max(
            candidates,
            key=lambda item: (
                int(item.get("run_attempt", 1)),
                item.get("updated_at", ""),
                item.get("created_at", ""),
            ),
        )
        selected.append(latest)
    pending = [run["name"] for run in selected if run.get("status") != "completed"]
    if pending:
        return False, False, "CI still running: " + ", ".join(pending)
    failed = [
        f"{run['name']}={run.get('conclusion')}"
        for run in selected
        if run.get("conclusion") != "success"
    ]
    if failed:
        return True, True, "; ".join(failed)
    return True, False, "both exact-head CI workflows passed"


def candidate_from_pr(
    gh: GitHub,
    pr: dict[str, Any],
    mode: str,
    workflow_branch: str,
    workflow_sha: str,
    force: bool,
    stale_minutes: int,
    all_open_prs: list[dict[str, Any]],
) -> dict[str, str] | None:
    branch = pr.get("head", {}).get("ref", "")
    sha = pr.get("head", {}).get("sha", "")
    number = int(pr["number"])
    if pr.get("base", {}).get("ref") != "main":
        return None
    if pr.get("mergeable") is None:
        pr = gh.request("GET", f"/pulls/{number}")
    if pr.get("mergeable") is not True:
        return None
    # Never expose the OpenAI credential to pull requests from forks.
    if not is_same_repository_pr(pr, gh.repository):
        return None
    if not branch or not sha or is_recovery_branch(branch):
        return None
    if gh.branch_sha(branch) != sha:
        return None
    main_sha = gh.branch_sha("main")
    if not comparison_allows_resume(gh.compare_commits(main_sha, sha)):
        return None
    if has_open_recovery_pr(all_open_prs, branch, gh.repository):
        return None
    if mode == "workflow_run" and (branch != workflow_branch or sha != workflow_sha):
        return None

    ledger = gh.get_file("PROJECT_LEDGER.md", branch)
    if not ledger:
        return None
    active_states = active_task_states(ledger)
    active_ids = list(active_states)
    if len(active_ids) != 1:
        return None
    task_id = active_ids[0]
    ledger_state = active_states[task_id]

    if mode == "manual":
        requested_task = os.environ.get("TASK_ID", "").strip()
        if requested_task and requested_task != task_id:
            return None
    checkpoint = gh.get_file(f"workstreams/{task_id}.md", branch)
    if not checkpoint:
        return None
    status = checkpoint_status(checkpoint)
    if not ledger_checkpoint_state_matches(ledger_state, status):
        return None
    recorded_branch = checkpoint_field(checkpoint, "Task branch")
    if recorded_branch != branch:
        return None
    last_checkpoint_sha = checkpoint_field(checkpoint, "Last durable checkpoint commit")
    if not last_checkpoint_sha or not re.fullmatch(r"[0-9a-f]{40}", last_checkpoint_sha):
        return None
    if not comparison_allows_resume(gh.compare_commits(last_checkpoint_sha, sha)):
        return None
    if not execution_state_allows_resume(status):
        return None

    if not force and has_attempt_marker(gh.issue_comments(number), task_id, sha):
        return None

    runs = gh.branch_runs(branch)
    complete, failed, ci_detail = exact_ci_state(runs, sha)
    if not complete:
        return None
    if failed:
        failed_jobs = {
            int(run["id"]): gh.workflow_run_jobs(int(run["id"]))
            for run in runs
            if run.get("head_sha") == sha
            and run.get("name") in REQUIRED_CI
            and run.get("status") == "completed"
            and run.get("conclusion") != "success"
            and isinstance(run.get("id"), int)
        }
        if not failed_ci_is_actionable(runs, sha, failed_jobs):
            return None

    if mode == "workflow_run":
        if not failed:
            return None
        reason = "exact-head CI failure: " + ci_detail
    else:
        if not force:
            latest_time = gh.commit_time(sha)
            now = dt.datetime.now(dt.timezone.utc)
            if not is_stale(latest_time, now, stale_minutes):
                return None
            reason = (
                f"active checkpoint has had no pushed progress for at least "
                f"{stale_minutes} minutes"
            )
        else:
            reason = "manual recovery requested by repository owner"

    return {
        "task_id": task_id,
        "branch": branch,
        "sha": sha,
        "main_sha": main_sha,
        "checkpoint_sha": last_checkpoint_sha,
        "pr_number": str(number),
        "reason": reason,
        "ci_detail": ci_detail,
    }


def select_unique_candidate(candidates: list[dict[str, str]]) -> dict[str, str] | None:
    if len(candidates) > 1:
        raise RuntimeError(
            "More than one eligible task PR; refusing ambiguous automatic recovery"
        )
    return candidates[0] if candidates else None


def write_outputs(values: dict[str, str]) -> None:
    output_path = os.environ.get("GITHUB_OUTPUT")
    if not output_path:
        return
    with open(output_path, "a", encoding="utf-8") as output:
        for key, value in values.items():
            safe = (
                str(value)
                .replace("%", "%25")
                .replace("\r", "%0D")
                .replace("\n", "%0A")
            )
            output.write(f"{key}={safe}\n")


def detect(gh: GitHub, args: argparse.Namespace) -> int:
    mode = "manual" if args.mode == "workflow_dispatch" else args.mode
    prs = gh.open_pull_requests()
    workflow_branch = os.environ.get("WORKFLOW_RUN_HEAD_BRANCH", "")
    workflow_sha = os.environ.get("WORKFLOW_RUN_HEAD_SHA", "")
    force = os.environ.get("FORCE_RESUME", "false").lower() == "true"

    enabled = auto_resume_configured(os.environ.get("AUTO_RESUME_ENABLED", "false"))
    if not enabled:
        candidate = None
        reason = "provider endpoints or credentials are not configured; detection only, no attempt recorded"
    elif mode == "workflow_run" and (not workflow_branch or not workflow_sha):
        candidate = None
        reason = "workflow_run did not provide an exact branch and SHA"
    else:
        ordered = sorted(
            prs,
            key=lambda item: item.get("updated_at", ""),
            reverse=True,
        )
        candidates = [
            found
            for pr in ordered
            if (
                found := candidate_from_pr(
                    gh, pr, mode, workflow_branch, workflow_sha,
                    force, args.stale_minutes, prs
                )
            )
        ]
        candidate = select_unique_candidate(candidates)
        reason = candidate["reason"] if candidate else "no eligible active checkpoint"

    values = {
        "should_resume": "true" if candidate else "false",
        "task_id": candidate["task_id"] if candidate else "",
        "branch": candidate["branch"] if candidate else "",
        "sha": candidate["sha"] if candidate else "",
        "main_sha": candidate["main_sha"] if candidate else "",
        "checkpoint_sha": candidate["checkpoint_sha"] if candidate else "",
        "pr_number": candidate["pr_number"] if candidate else "",
        "reason": reason,
    }
    write_outputs(values)
    print(json.dumps(values, ensure_ascii=False))
    return 0


def recovery_pr_candidates(
    pull_requests: list[dict[str, Any]], repository: str
) -> list[dict[str, Any]]:
    return [
        pr for pr in pull_requests
        if is_recovery_branch(pr.get("head", {}).get("ref", ""))
        and pr.get("base", {}).get("ref") != "main"
        and is_same_repository_pr(pr, repository)
    ]


def find_recovery_pr(gh: GitHub, branch: str) -> dict[str, Any] | None:
    matches = [
        pr for pr in recovery_pr_candidates(gh.open_pull_requests(), gh.repository)
        if pr.get("head", {}).get("ref") == branch
    ]
    return matches[0] if len(matches) == 1 else None


def integrate_recovery_pr(
    gh: GitHub, branch: str, event_sha: str | None = None
) -> int:
    if not is_recovery_branch(branch):
        print("SKIP: not an auto-resume branch")
        return 0
    if event_sha is not None and not re.fullmatch(r"[0-9a-f]{40}", event_sha):
        print("SKIP: workflow event did not provide a valid exact recovery SHA")
        return 0

    pr = find_recovery_pr(gh, branch)
    if not pr:
        print("SKIP: no unique open recovery PR")
        return 0
    head_sha = pr.get("head", {}).get("sha")
    base_branch = pr.get("base", {}).get("ref")
    body = str(pr.get("body", ""))
    source_match = re.search(
        r"(?m)^Source task HEAD:\s*([0-9a-f]{40})\s*$", body
    )
    main_match = re.search(r"(?m)^Source main SHA:\s*([0-9a-f]{40})\s*$", body)
    task_pr_match = re.search(r"(?m)^Task PR:\s*#(\d+)\s*$", body)
    if not source_match or not main_match or not task_pr_match:
        print("SKIP: recovery PR is missing the source/task/main SHA binding")
        return 0
    source_sha = source_match.group(1)
    source_main_sha = main_match.group(1)
    task_pr_number = int(task_pr_match.group(1))
    if gh.branch_sha("main") != source_main_sha:
        print("SKIP: main advanced since the recovery patch was generated")
        return 0

    task_pr = gh.request("GET", f"/pulls/{task_pr_number}")
    if (
        task_pr.get("state") != "open"
        or task_pr.get("head", {}).get("ref") != base_branch
        or task_pr.get("head", {}).get("sha") != source_sha
    ):
        print("SKIP: source task PR is no longer open at the recorded task-branch HEAD")
        return 0

    if event_sha is not None and head_sha != event_sha:
        print("SKIP: expected recovery SHA is not the current recovery PR head")
        return 0
    if gh.branch_sha(base_branch) != source_sha:
        print("SKIP: task branch advanced since the recovery PR was created")
        return 0
    if gh.branch_sha("main") != source_main_sha:
        print("SKIP: main advanced before recovery integration")
        return 0
    if pr.get("state") != "open":
        print("SKIP: recovery PR is not open")
        return 0
    if pr.get("mergeable") is None:
        # GitHub computes mergeability asynchronously. Poll briefly; never
        # interpret an unknown value as permission to merge.
        for _ in range(6):
            time.sleep(5)
            pr = gh.request("GET", f"/pulls/{int(pr['number'])}")
            if pr.get("mergeable") is not None:
                break
    if pr.get("mergeable") is not True:
        print("SKIP: recovery PR is not confirmed mergeable")
        return 0
    if pr.get("head", {}).get("sha") != head_sha:
        print("SKIP: recovery PR head changed during mergeability check")
        return 0
    if pr.get("base", {}).get("ref") != base_branch:
        print("SKIP: recovery PR base branch changed during mergeability check")
        return 0

    runs = gh.branch_runs(branch)
    exact = [run for run in runs if run.get("head_sha") == head_sha]
    for workflow_name in REQUIRED_CI:
        candidates = [run for run in exact if run.get("name") == workflow_name]
        if not candidates:
            print(f"WAIT: {workflow_name} has not run for recovery head")
            return 0
        latest = max(candidates, key=lambda item: item.get("created_at", ""))
        if latest.get("status") != "completed":
            print(f"WAIT: {workflow_name} is still running")
            return 0
        if latest.get("conclusion") != "success":
            print(f"STOP: {workflow_name} did not pass")
            return 0

    # Recheck both sides immediately before the merge mutation to narrow the
    # race window after CI completion and mergeability calculation.
    if gh.branch_sha(base_branch) != source_sha:
        print("SKIP: task branch advanced before recovery integration")
        return 0
    if gh.branch_sha("main") != source_main_sha:
        print("SKIP: main advanced immediately before recovery integration")
        return 0
    task_pr = gh.request("GET", f"/pulls/{task_pr_number}")
    if (
        task_pr.get("state") != "open"
        or task_pr.get("head", {}).get("ref") != base_branch
        or task_pr.get("head", {}).get("sha") != source_sha
    ):
        print("SKIP: source task PR changed before recovery integration")
        return 0

    result = gh.request(
        "PUT",
        f"/pulls/{int(pr['number'])}/merge",
        {"sha": head_sha, "merge_method": "squash"},
    )
    if not isinstance(result, dict) or not result.get("merged"):
        raise RuntimeError(f"Recovery PR merge did not succeed: {result}")

    for workflow_id in ("rust-ci.yml", "docs-ci.yml"):
        gh.request(
            "POST",
            f"/actions/workflows/{workflow_id}/dispatches",
            {"ref": base_branch},
        )

    lease_details = recovery_lease_details(body)
    if lease_details:
        lease_env = dict(os.environ)
        lease_env["TASK_ID"], lease_env["LEASE_HOLDER_ID"] = lease_details
        lease_script = os.path.join(os.path.dirname(__file__), "ai_task_lease.py")
        released = subprocess.run(
            [sys.executable, lease_script, "release"],
            env=lease_env,
            capture_output=True,
            text=True,
            check=False,
        )
        if released.returncode != 0:
            print("WARNING: recovery merged but task lease release failed; it will expire by TTL.")
            print(released.stderr[:1000])
    gh.comment(
        task_pr_number,
        (
            f"Automatic recovery patch was integrated into {base_branch} after "
            f"both exact-head CI workflows passed. Merged commit: {result.get('sha', '')}.\n\n"
            f"Recovery PR: #{pr['number']}."
        ),
    )
    print(json.dumps({
        "merged": True,
        "recovery_pr": pr["number"],
        "task_branch": base_branch,
        "merge_sha": result.get("sha"),
    }))
    return 0


def integrate(gh: GitHub) -> int:
    branch = os.environ.get("WORKFLOW_RUN_HEAD_BRANCH", "")
    event_sha = os.environ.get("WORKFLOW_RUN_HEAD_SHA", "")
    if not branch or not event_sha:
        print("SKIP: workflow event did not identify an exact recovery branch and SHA")
        return 0
    return integrate_recovery_pr(gh, branch, event_sha)


def reconcile(gh: GitHub) -> int:
    """Reconcile open recovery PRs whose workflow_run event may have been displaced."""
    candidates = recovery_pr_candidates(gh.open_pull_requests(), gh.repository)
    for pr in candidates:
        branch = pr.get("head", {}).get("ref", "")
        sha = pr.get("head", {}).get("sha", "")
        if not branch or not sha:
            continue
        print(f"RECONCILE: checking {branch} at {sha}")
        integrate_recovery_pr(gh, branch, sha)
    if not candidates:
        print("RECONCILE: no open auto-resume recovery PRs")
    return 0


def record_attempt(gh: GitHub) -> int:
    pr_number = os.environ.get("TASK_PR_NUMBER", "").strip()
    task_id = os.environ.get("TASK_ID", "").strip()
    sha = os.environ.get("TASK_HEAD_SHA", "").strip()
    if not (
        pr_number.isdigit()
        and re.fullmatch(r"[A-Z]\d{2}-\d{3}", task_id)
        and re.fullmatch(r"[0-9a-f]{40}", sha)
    ):
        raise ValueError("Task PR number, Task ID or SHA is invalid")
    values = {
        "Agent": os.environ.get("AGENT_RESULT", "unknown"),
        "Automated tests": os.environ.get("VERIFY_RESULT", "unknown"),
        "Independent read-only review": os.environ.get("REVIEW_RESULT", "unknown"),
        "Recovery PR publication": os.environ.get("PUBLISH_RESULT", "unknown"),
    }
    lines = [f"- {key}: {value}" for key, value in values.items()]
    body = (
        attempt_marker(task_id, sha)
        + "\n\n"
        + f"AI auto-resume attempt for {task_id} at {sha} completed.\n\n"
        + "\n".join(lines)
        + "\n\nThis SHA is marked as attempted to prevent repeated autonomous runs. "
        + "A new task-branch commit or an explicit manual force-resume starts a new attempt."
    )
    gh.comment(int(pr_number), body)
    print("Recorded one-attempt-per-SHA recovery marker.")
    return 0


def report_failure(gh: GitHub) -> int:
    branch = os.environ.get("WORKFLOW_RUN_HEAD_BRANCH", "")
    pr = find_recovery_pr(gh, branch)
    if not pr:
        print("SKIP: no unique open recovery PR to report")
        return 0
    run_url = os.environ.get("WORKFLOW_RUN_URL", "")
    gh.comment(
        int(pr["number"]),
        (
            "Automatic recovery patch did not pass exact-head CI. It was not merged. "
            "The patch is retained for diagnosis; no further automatic repair loop will run "
            "on this generated branch.\n\n"
            f"Workflow run: {run_url or 'see Actions'}"
        ),
    )
    print(f"Reported failed recovery CI on PR #{pr['number']}.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "operation",
        choices=("detect", "integrate", "reconcile", "record-attempt", "report-failure"),
    )
    parser.add_argument(
        "--mode",
        choices=("workflow_run", "schedule", "workflow_dispatch"),
        default=os.environ.get("GITHUB_EVENT_NAME", "schedule"),
    )
    parser.add_argument("--stale-minutes", type=int, default=DEFAULT_STALE_MINUTES)
    args = parser.parse_args()

    gh = GitHub(
        os.environ.get("GITHUB_REPOSITORY", ""),
        os.environ.get("GITHUB_TOKEN", ""),
    )
    if args.operation == "detect":
        return detect(gh, args)
    if args.operation == "integrate":
        return integrate(gh)
    if args.operation == "reconcile":
        return reconcile(gh)
    if args.operation == "record-attempt":
        return record_attempt(gh)
    return report_failure(gh)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
