#!/usr/bin/env python3
"""Atomic, provider-neutral task leases stored on per-task Git refs."""

from __future__ import annotations

import argparse
import base64
import datetime as dt
import json
import os
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from typing import Any

API_ROOT = "https://api.github.com"
TASK_PATTERN = re.compile(r"^[A-Z]\d{2}-\d{3}$")
SHA_PATTERN = re.compile(r"^[0-9a-f]{40}$")
DEFAULT_TTL_MINUTES = 90
MAX_TTL_MINUTES = 24 * 60


class GitHubError(RuntimeError):
    def __init__(self, status: int, message: str) -> None:
        super().__init__(message)
        self.status = status


class GitHub:
    def __init__(self, repository: str, token: str) -> None:
        if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repository):
            raise ValueError("Invalid GITHUB_REPOSITORY")
        if not token:
            raise ValueError("GITHUB_TOKEN is required")
        self.repository = repository
        self.token = token

    def request(self, method: str, path: str, body: dict[str, Any] | None = None) -> Any:
        data = None if body is None else json.dumps(body).encode("utf-8")
        request = urllib.request.Request(
            API_ROOT + "/repos/" + self.repository + path,
            data=data,
            method=method,
            headers={
                "Accept": "application/vnd.github+json",
                "Authorization": "Bearer " + self.token,
                "X-GitHub-Api-Version": "2022-11-28",
                "Content-Type": "application/json",
                "User-Agent": "NeuralCore-Task-Lease/1.0",
            },
        )
        try:
            with urllib.request.urlopen(request, timeout=25) as response:
                payload = response.read()
                return None if not payload else json.loads(payload.decode("utf-8"))
        except urllib.error.HTTPError as error:
            detail = error.read().decode("utf-8", errors="replace")
            raise GitHubError(error.code, f"GitHub API {method} {path}: {detail[:1000]}") from error
        except urllib.error.URLError as error:
            raise RuntimeError(f"GitHub API connection failed: {error}") from error

    def ref_path(self, branch: str) -> str:
        return "/git/ref/" + urllib.parse.quote("heads/" + branch, safe="")

    def update_ref_path(self, branch: str) -> str:
        return "/git/refs/" + urllib.parse.quote("heads/" + branch, safe="")

    def get_ref_sha(self, branch: str) -> str:
        result = self.request("GET", self.ref_path(branch))
        return result["object"]["sha"]

    def ensure_branch(self, branch: str) -> str:
        try:
            return self.get_ref_sha(branch)
        except GitHubError as error:
            if error.status != 404:
                raise
        main = self.request("GET", "/branches/main")["commit"]["sha"]
        try:
            self.request("POST", "/git/refs", {
                "ref": "refs/heads/" + branch,
                "sha": main,
            })
        except GitHubError as error:
            if error.status != 422:
                raise
        return self.get_ref_sha(branch)

    def read_lease(self, branch: str) -> dict[str, Any] | None:
        query = urllib.parse.urlencode({"ref": branch})
        try:
            result = self.request("GET", "/contents/lease.json?" + query)
        except GitHubError as error:
            if error.status == 404:
                return None
            raise
        if result.get("encoding") != "base64":
            raise RuntimeError("Unexpected lease file encoding")
        raw = base64.b64decode(result.get("content", ""))
        record = json.loads(raw.decode("utf-8"))
        if not isinstance(record, dict):
            raise RuntimeError("Lease file must contain a JSON object")
        return record

    def write_lease(self, branch: str, parent_sha: str, record: dict[str, Any]) -> str:
        parent = self.request("GET", "/git/commits/" + parent_sha)
        blob = self.request("POST", "/git/blobs", {
            "content": json.dumps(record, ensure_ascii=False, sort_keys=True, indent=2) + "\n",
            "encoding": "utf-8",
        })
        tree = self.request("POST", "/git/trees", {
            "base_tree": parent["tree"]["sha"],
            "tree": [{"path": "lease.json", "mode": "100644", "type": "blob", "sha": blob["sha"]}],
        })
        commit = self.request("POST", "/git/commits", {
            "message": f"chore(lease): {record['status']} {record['task_id']} by {record['holder_id']}",
            "tree": tree["sha"],
            "parents": [parent_sha],
        })
        self.request("PATCH", self.update_ref_path(branch), {
            "sha": commit["sha"],
            "force": False,
        })
        return commit["sha"]


def utc_now() -> dt.datetime:
    return dt.datetime.now(dt.timezone.utc)


def parse_time(value: str) -> dt.datetime:
    parsed = dt.datetime.fromisoformat(value.replace("Z", "+00:00"))
    if parsed.tzinfo is None:
        raise ValueError("Lease timestamps must include a timezone")
    return parsed.astimezone(dt.timezone.utc)


def lease_is_active(record: dict[str, Any] | None, now: dt.datetime) -> bool:
    if not record or record.get("status") != "active":
        return False
    if record.get("schema_version") != 1:
        raise ValueError("Unknown active lease schema; refusing takeover")
    try:
        return parse_time(str(record["expires_at"])) > now
    except (KeyError, TypeError, ValueError) as error:
        raise ValueError("Malformed active lease; refusing takeover") from error


def lease_owned_by(record: dict[str, Any] | None, holder_id: str, now: dt.datetime) -> bool:
    return lease_is_active(record, now) and record.get("holder_id") == holder_id


def lease_branch(task_id: str) -> str:
    if not TASK_PATTERN.fullmatch(task_id):
        raise ValueError("Invalid Task ID")
    return "locks/" + task_id


def build_lease_record(
    task_id: str,
    holder_id: str,
    provider_id: str,
    task_branch: str,
    task_sha: str,
    ttl_minutes: int,
    now: dt.datetime,
    previous: dict[str, Any] | None = None,
) -> dict[str, Any]:
    if not TASK_PATTERN.fullmatch(task_id):
        raise ValueError("Invalid Task ID")
    identity_pattern = re.compile(r"^[A-Za-z0-9._:/@+-]+$")
    if (
        not holder_id or len(holder_id) > 256 or not identity_pattern.fullmatch(holder_id)
        or not provider_id or len(provider_id) > 128 or not identity_pattern.fullmatch(provider_id)
    ):
        raise ValueError("Lease holder/provider identity is missing or invalid")
    if not task_branch or len(task_branch) > 256 or any(ord(char) < 32 for char in task_branch) or not SHA_PATTERN.fullmatch(task_sha):
        raise ValueError("Task branch or source SHA is invalid")
    if not 5 <= ttl_minutes <= MAX_TTL_MINUTES:
        raise ValueError("Lease TTL must be between 5 minutes and 24 hours")
    acquired = previous.get("acquired_at") if previous and previous.get("holder_id") == holder_id else None
    now_text = now.astimezone(dt.timezone.utc).isoformat().replace("+00:00", "Z")
    return {
        "schema_version": 1,
        "task_id": task_id,
        "status": "active",
        "holder_id": holder_id,
        "provider_id": provider_id,
        "task_branch": task_branch,
        "task_sha": task_sha,
        "acquired_at": acquired or now_text,
        "heartbeat_at": now_text,
        "expires_at": (now + dt.timedelta(minutes=ttl_minutes)).astimezone(dt.timezone.utc).isoformat().replace("+00:00", "Z"),
    }


def _outputs(values: dict[str, str]) -> None:
    path = os.environ.get("GITHUB_OUTPUT")
    if not path:
        return
    with open(path, "a", encoding="utf-8") as stream:
        for key, value in values.items():
            stream.write(f"{key}={value}\n")


def acquire_or_heartbeat(gh: GitHub, operation: str, ttl_minutes: int) -> bool:
    task_id = os.environ.get("TASK_ID", "").strip()
    task_branch = os.environ.get("TASK_BRANCH", "").strip()
    task_sha = os.environ.get("TASK_SHA", "").strip()
    holder_id = os.environ.get("LEASE_HOLDER_ID", "").strip()
    provider_id = os.environ.get("LEASE_PROVIDER_ID", "").strip()
    branch = lease_branch(task_id)
    if not holder_id or not provider_id:
        raise ValueError("LEASE_HOLDER_ID and LEASE_PROVIDER_ID are required")
    for _ in range(5):
        head = gh.ensure_branch(branch)
        previous = gh.read_lease(branch)
        now = utc_now()
        active = lease_is_active(previous, now)
        if active and previous.get("holder_id") != holder_id:
            print(json.dumps({
                "acquired": False,
                "reason": "lease is held by another agent",
                "holder_id": previous.get("holder_id"),
                "expires_at": previous.get("expires_at"),
            }))
            _outputs({"acquired": "false", "holder_id": holder_id})
            return False
        if operation == "heartbeat" and not lease_owned_by(previous, holder_id, now):
            print("Cannot renew a missing, expired or differently owned lease.")
            _outputs({"acquired": "false", "holder_id": holder_id})
            return False
        record = build_lease_record(
            task_id, holder_id, provider_id, task_branch, task_sha,
            ttl_minutes, now, previous if active else None,
        )
        try:
            new_sha = gh.write_lease(branch, head, record)
            print(json.dumps({"acquired": True, "lease_branch": branch, "lease_sha": new_sha, "expires_at": record["expires_at"]}))
            _outputs({"acquired": "true", "holder_id": holder_id, "lease_branch": branch})
            return True
        except GitHubError as error:
            if error.status not in (409, 422):
                raise
    raise RuntimeError("Lease compare-and-swap failed after five attempts; refusing concurrent work")


def release(gh: GitHub) -> bool:
    task_id = os.environ.get("TASK_ID", "").strip()
    holder_id = os.environ.get("LEASE_HOLDER_ID", "").strip()
    branch = lease_branch(task_id)
    if not holder_id:
        raise ValueError("LEASE_HOLDER_ID is required")
    for _ in range(5):
        head = gh.get_ref_sha(branch)
        previous = gh.read_lease(branch)
        if not previous or previous.get("holder_id") != holder_id or not lease_is_active(previous, utc_now()):
            print("Lease is already released, expired or owned by another agent; no mutation.")
            _outputs({"released": "false"})
            return False
        now_text = utc_now().isoformat().replace("+00:00", "Z")
        record = dict(previous)
        record.update({"status": "released", "released_at": now_text, "heartbeat_at": now_text, "expires_at": now_text})
        try:
            new_sha = gh.write_lease(branch, head, record)
            print(json.dumps({"released": True, "lease_branch": branch, "lease_sha": new_sha}))
            _outputs({"released": "true"})
            return True
        except GitHubError as error:
            if error.status not in (409, 422):
                raise
    raise RuntimeError("Lease release compare-and-swap failed after five attempts")


def inspect(gh: GitHub) -> int:
    task_id = os.environ.get("TASK_ID", "").strip()
    record = gh.read_lease(lease_branch(task_id))
    print(json.dumps({"active": lease_is_active(record, utc_now()), "lease": record}, ensure_ascii=False))
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("operation", choices=("acquire", "heartbeat", "release", "inspect"))
    parser.add_argument("--ttl-minutes", type=int, default=DEFAULT_TTL_MINUTES)
    args = parser.parse_args()
    gh = GitHub(os.environ.get("GITHUB_REPOSITORY", ""), os.environ.get("GITHUB_TOKEN", ""))
    if args.operation in ("acquire", "heartbeat"):
        acquire_or_heartbeat(gh, args.operation, args.ttl_minutes)
    elif args.operation == "release":
        release(gh)
    else:
        inspect(gh)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
