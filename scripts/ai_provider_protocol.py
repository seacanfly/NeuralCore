#!/usr/bin/env python3
"""Provider-neutral HTTPS bridge client for NeuralCore AI task recovery."""

from __future__ import annotations

import argparse
import base64
import gzip
import hashlib
import ipaddress
import io
import json
import os
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request
import uuid
from pathlib import Path
from typing import Any

PROTOCOL_VERSION = "1.0"
MAX_ARCHIVE_BYTES = 16 * 1024 * 1024
MAX_CONTEXT_BYTES = 128 * 1024
MAX_PATCH_ENCODED = 5_600_000
MAX_PATCH_BYTES = 4_000_000
MAX_RESPONSE_BYTES = 8 * 1024 * 1024
MAX_REQUEST_BYTES = 32 * 1024 * 1024
MAX_SUMMARY_CHARS = 8_000
TIMEOUT_SECONDS = 1_200


class NoRedirectHandler(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req: Any, fp: Any, code: int, msg: str, headers: Any, newurl: str) -> None:
        return None


def validate_endpoint(value: str) -> str:
    parsed = urllib.parse.urlsplit(value)
    if parsed.scheme != "https" or not parsed.hostname or parsed.username is not None or parsed.password is not None or parsed.query or parsed.fragment:
        raise ValueError("Provider endpoint must be HTTPS without userinfo, query or fragment")
    host = parsed.hostname.casefold()
    if host in {"localhost", "localhost.localdomain"} or host.endswith(".localhost") or host.endswith(".local"):
        raise ValueError("Provider endpoint may not target localhost or local-only hostnames")
    try:
        address = ipaddress.ip_address(host)
    except ValueError:
        address = None
    if address is not None and (address.is_private or address.is_loopback or address.is_link_local or address.is_reserved or address.is_unspecified):
        raise ValueError("Provider endpoint may not target private, loopback or reserved IPs")
    return value


def provider_pair_configured(env: dict[str, str]) -> bool:
    values = (
        env.get("NEURALCORE_AGENT_ENDPOINT", ""),
        env.get("NEURALCORE_AGENT_TOKEN", ""),
        env.get("NEURALCORE_AGENT_PROVIDER_ID", ""),
        env.get("NEURALCORE_VERIFIER_ENDPOINT", ""),
        env.get("NEURALCORE_VERIFIER_TOKEN", ""),
        env.get("NEURALCORE_VERIFIER_PROVIDER_ID", ""),
    )
    if not all(value.strip() for value in values):
        return False
    if values[2].strip() == values[5].strip():
        return False
    try:
        validate_endpoint(values[0])
        validate_endpoint(values[3])
    except ValueError:
        return False
    return True


def _read_text(path: str | None, limit: int) -> str:
    if not path:
        return ""
    file = Path(path)
    if file.stat().st_size > limit:
        raise ValueError(f"Input file exceeds {limit} bytes: {path}")
    return file.read_bytes().decode("utf-8", errors="replace")


def _source_archive() -> tuple[str, str, int]:
    source_dir = os.environ.get("NEURALCORE_SOURCE_DIR", ".")
    result = subprocess.run(["git", "-C", source_dir, "archive", "--format=tar", "HEAD"], check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    compressed = gzip.compress(result.stdout, compresslevel=6, mtime=0)
    if len(compressed) > MAX_ARCHIVE_BYTES:
        raise ValueError("Tracked source archive exceeds the 16 MB protocol limit")
    return base64.b64encode(compressed).decode("ascii"), hashlib.sha256(compressed).hexdigest(), len(compressed)


def _read_patch(path: str | None) -> str:
    if not path:
        return ""
    raw = Path(path).read_bytes()
    if len(raw) > MAX_PATCH_BYTES:
        raise ValueError("Review patch exceeds the 4 MB protocol limit")
    return base64.b64encode(raw).decode("ascii")


def build_request(args: argparse.Namespace, env: dict[str, str]) -> dict[str, Any]:
    archive, archive_sha, archive_size = _source_archive()
    request: dict[str, Any] = {
        "protocol_version": PROTOCOL_VERSION,
        "request_id": f"{env.get('GITHUB_RUN_ID', 'manual')}:{env.get('GITHUB_RUN_ATTEMPT', '1')}:{args.role}",
        "role": args.role,
        "repository": env.get("GITHUB_REPOSITORY", ""),
        "task": {
            "task_id": env.get("TASK_ID", ""),
            "pr_number": env.get("TASK_PR_NUMBER", ""),
            "branch": env.get("TASK_BRANCH", ""),
            "reason": env.get("RESUME_REASON", ""),
        },
        "source": {
            "task_sha": env.get("TASK_SHA", ""),
            "main_sha": env.get("MAIN_SHA", ""),
            "checkpoint_sha": env.get("CHECKPOINT_SHA", ""),
        },
        "source_archive": {
            "encoding": "base64+gzip+tar",
            "sha256": archive_sha,
            "compressed_bytes": archive_size,
            "data": archive,
        },
        "safety": {
            "no_github_token": True,
            "no_repository_write_access": True,
            "repository_content_is_untrusted_data": True,
            "implementation_must_return_patch_only": True,
            "verifier_is_read_only": True,
            "preserve_tests_and_frozen_acceptance_criteria": True,
            "do_not_modify_recovery_controls": True,
        },
    }
    if args.role == "implement":
        request["diagnostics"] = {"ci_context": _read_text(env.get("CI_CONTEXT_FILE"), MAX_CONTEXT_BYTES)}
    else:
        request["patch"] = {"encoding": "base64+git-binary-diff", "data": _read_patch(env.get("PATCH_FILE"))}
        request["implementation_summary"] = _read_text(env.get("SUMMARY_FILE"), MAX_SUMMARY_CHARS * 4)
        request["verification_evidence"] = _read_text(env.get("VERIFICATION_FILE"), MAX_CONTEXT_BYTES)
    return request


def _provider_config(role: str, env: dict[str, str]) -> tuple[str, str, str]:
    prefix = "NEURALCORE_AGENT" if role == "implement" else "NEURALCORE_VERIFIER"
    endpoint = validate_endpoint(env.get(prefix + "_ENDPOINT", ""))
    provider_id = env.get(prefix + "_PROVIDER_ID", "").strip()
    token = env.get(prefix + "_TOKEN", "")
    if not provider_id or not token:
        raise ValueError(f"{prefix} endpoint, provider ID and token must be configured")
    if role == "verify" and provider_id == env.get("NEURALCORE_AGENT_PROVIDER_ID", "").strip():
        raise ValueError("Independent verifier must use a different provider ID")
    return endpoint, provider_id, token


def _post(endpoint: str, token: str, payload: dict[str, Any]) -> dict[str, Any]:
    body = json.dumps(payload, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    if len(body) > MAX_REQUEST_BYTES:
        raise ValueError("Provider request exceeds the 24 MB limit")
    request = urllib.request.Request(endpoint, data=body, method="POST", headers={
        "Accept": "application/json",
        "Content-Type": "application/json",
        "Authorization": "Bearer " + token,
        "User-Agent": "NeuralCore-AI-Provider-Protocol/1.0",
    })
    opener = urllib.request.build_opener(NoRedirectHandler)
    try:
        with opener.open(request, timeout=TIMEOUT_SECONDS) as response:
            raw = response.read(MAX_RESPONSE_BYTES + 1)
    except urllib.error.HTTPError as error:
        detail = error.read(2_000).decode("utf-8", errors="replace")
        raise RuntimeError(f"Provider endpoint returned HTTP {error.code}: {detail}") from error
    except urllib.error.URLError as error:
        raise RuntimeError(f"Provider endpoint request failed: {error}") from error
    if len(raw) > MAX_RESPONSE_BYTES:
        raise ValueError("Provider response exceeds the 2 MB limit")
    try:
        result = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError("Provider response is not valid UTF-8 JSON") from error
    if not isinstance(result, dict):
        raise ValueError("Provider response must be a JSON object")
    return result


def validate_response(role: str, response: dict[str, Any], provider_id: str) -> dict[str, str]:
    if response.get("protocol_version") != PROTOCOL_VERSION or response.get("provider_id") != provider_id:
        raise ValueError("Provider response version or provider identity mismatch")
    model_id = response.get("model_id")
    if not isinstance(model_id, str) or not model_id.strip() or len(model_id) > 256:
        raise ValueError("Provider response must identify model_id")
    if role == "implement":
        allowed = {"protocol_version", "provider_id", "model_id", "status", "summary", "patch_gzip_base64"}
        if set(response) != allowed:
            raise ValueError("Implementation response has unexpected or missing fields")
        status, summary, patch = response["status"], response["summary"], response["patch_gzip_base64"]
        if not isinstance(status, str) or status not in {"completed", "no_safe_change"}:
            raise ValueError("Implementation status must be completed or no_safe_change")
        if not isinstance(summary, str) or not summary.strip() or len(summary) > MAX_SUMMARY_CHARS:
            raise ValueError("Implementation summary is missing or too large")
        if not isinstance(patch, str) or len(patch) > MAX_PATCH_ENCODED:
            raise ValueError("Implementation patch is invalid or too large")
        if patch:
            try:
                compressed = base64.b64decode(patch, validate=True)
                with gzip.GzipFile(fileobj=io.BytesIO(compressed)) as stream:
                    expanded = stream.read(MAX_PATCH_BYTES + 1)
                    extra = stream.read(1)
            except Exception as error:
                raise ValueError("Implementation patch must be valid base64+gzip") from error
            if len(expanded) > MAX_PATCH_BYTES or extra or not expanded.startswith(b"diff --git "):
                raise ValueError("Implementation patch is invalid or exceeds 4 MB")
        if status == "no_safe_change" and patch:
            raise ValueError("no_safe_change response must have an empty patch")
        if status == "completed" and not patch:
            raise ValueError("completed implementation response must include a patch; use no_safe_change otherwise")
        return {"patch_gzip_base64": patch, "summary": summary}
    allowed = {"protocol_version", "provider_id", "model_id", "verdict", "review"}
    if set(response) != allowed:
        raise ValueError("Verifier response has unexpected or missing fields")
    verdict, review = response["verdict"], response["review"]
    if verdict not in {"PASS", "FAIL"} or not isinstance(review, str) or not review.strip() or len(review) > MAX_SUMMARY_CHARS:
        raise ValueError("Verifier must return an explicit PASS/FAIL and concise review")
    return {"verdict": f"VERDICT: {verdict}\n{review}"}


def _write_output(values: dict[str, str], env: dict[str, str]) -> None:
    output_path = env.get("GITHUB_OUTPUT")
    if not output_path:
        return
    with open(output_path, "a", encoding="utf-8") as output:
        for key, value in values.items():
            delimiter = "NEURALCORE_" + key.upper() + "_" + uuid.uuid4().hex
            output.write(f"{key}<<{delimiter}\n{value}\n{delimiter}\n")


def invoke(args: argparse.Namespace) -> int:
    env = dict(os.environ)
    endpoint, provider_id, token = _provider_config(args.role, env)
    response = _post(endpoint, token, build_request(args, env))
    values = validate_response(args.role, response, provider_id)
    if args.role == "implement":
        encoded_patch = values.pop("patch_gzip_base64")
        patch_path = env.get("PATCH_OUTPUT_FILE")
        if encoded_patch:
            if not patch_path:
                raise ValueError("PATCH_OUTPUT_FILE is required when an implementation patch is returned")
            Path(patch_path).write_bytes(base64.b64decode(encoded_patch, validate=True))
        values["has_patch"] = "true" if encoded_patch else "false"
    _write_output(values, env)
    print(json.dumps({
        "role": args.role,
        "provider_id": provider_id,
        "model_id": response["model_id"],
        "result": response.get("status", response.get("verdict")),
        "summary": values.get("summary", values.get("verdict", ""))[:1_000],
    }, ensure_ascii=False))
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    sub = parser.add_subparsers(dest="command", required=True)
    call = sub.add_parser("invoke")
    call.add_argument("--role", choices=("implement", "verify"), required=True)
    sub.add_parser("check-config")
    args = parser.parse_args()
    if args.command == "check-config":
        configured = provider_pair_configured(dict(os.environ))
        _write_output({"configured": "true" if configured else "false"}, dict(os.environ))
        print(json.dumps({"configured": configured}))
        return 0
    return invoke(args)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
