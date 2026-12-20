from __future__ import annotations

import base64
import gzip
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))

from ai_provider_protocol import provider_pair_configured, validate_endpoint, validate_response


class ProviderConfigurationTests(unittest.TestCase):
    def test_accepts_two_distinct_https_provider_roles(self) -> None:
        env = {
            "NEURALCORE_AGENT_ENDPOINT": "https://agent.example.com/v1/neuralcore",
            "NEURALCORE_AGENT_PROVIDER_ID": "provider-a",
            "NEURALCORE_AGENT_TOKEN": "agent-secret",
            "NEURALCORE_VERIFIER_ENDPOINT": "https://review.example.com/v1/neuralcore",
            "NEURALCORE_VERIFIER_PROVIDER_ID": "provider-b",
            "NEURALCORE_VERIFIER_TOKEN": "review-secret",
        }
        self.assertTrue(provider_pair_configured(env))

    def test_rejects_missing_or_same_provider_identity(self) -> None:
        env = {
            "NEURALCORE_AGENT_ENDPOINT": "https://agent.example.com/run",
            "NEURALCORE_AGENT_PROVIDER_ID": "same",
            "NEURALCORE_AGENT_TOKEN": "secret",
            "NEURALCORE_VERIFIER_ENDPOINT": "https://review.example.com/run",
            "NEURALCORE_VERIFIER_PROVIDER_ID": "same",
            "NEURALCORE_VERIFIER_TOKEN": "secret",
        }
        self.assertFalse(provider_pair_configured(env))
        env["NEURALCORE_VERIFIER_PROVIDER_ID"] = "other"
        env["NEURALCORE_VERIFIER_TOKEN"] = ""
        self.assertFalse(provider_pair_configured(env))


class EndpointValidationTests(unittest.TestCase):
    def test_requires_https_and_rejects_credentials_query_and_private_hosts(self) -> None:
        for endpoint in (
            "http://agent.example.com/run",
            "https://user:pass@agent.example.com/run",
            "https://agent.example.com/run?token=secret",
            "https://agent.example.com/run#fragment",
            "https://localhost/run",
            "https://127.0.0.1/run",
            "https://192.168.1.10/run",
        ):
            with self.subTest(endpoint=endpoint), self.assertRaises(ValueError):
                validate_endpoint(endpoint)

    def test_accepts_public_https_endpoint(self) -> None:
        self.assertEqual(validate_endpoint("https://agent.example.com/v1/run"), "https://agent.example.com/v1/run")


class ProviderResponseTests(unittest.TestCase):
    def test_valid_implementation_patch_is_accepted(self) -> None:
        patch = gzip.compress(b"diff --git a/example.txt b/example.txt\n", mtime=0)
        response = {
            "protocol_version": "1.0",
            "provider_id": "provider-a",
            "model_id": "model-1",
            "status": "completed",
            "summary": "Fixed the root cause.",
            "patch_gzip_base64": base64.b64encode(patch).decode("ascii"),
        }
        self.assertEqual(validate_response("implement", response, "provider-a")["summary"], "Fixed the root cause.")

    def test_completed_status_requires_a_nonempty_patch(self) -> None:
        response = {
            "protocol_version": "1.0",
            "provider_id": "provider-a",
            "model_id": "model-1",
            "status": "completed",
            "summary": "No changes.",
            "patch_gzip_base64": "",
        }
        with self.assertRaises(ValueError):
            validate_response("implement", response, "provider-a")
        response["status"] = "no_safe_change"
        self.assertEqual(validate_response("implement", response, "provider-a")["patch_gzip_base64"], "")

    def test_implementation_response_rejects_identity_mismatch_and_extra_fields(self) -> None:
        response = {
            "protocol_version": "1.0",
            "provider_id": "wrong",
            "model_id": "model-1",
            "status": "completed",
            "summary": "Change",
            "patch_gzip_base64": "",
        }
        with self.assertRaises(ValueError):
            validate_response("implement", response, "provider-a")
        response["provider_id"] = "provider-a"
        response["unexpected"] = "not allowed"
        with self.assertRaises(ValueError):
            validate_response("implement", response, "provider-a")

    def test_verifier_must_return_explicit_pass_or_fail(self) -> None:
        response = {
            "protocol_version": "1.0",
            "provider_id": "provider-b",
            "model_id": "review-model",
            "verdict": "PASS",
            "review": "Patch scope and evidence are acceptable.",
        }
        self.assertTrue(validate_response("verify", response, "provider-b")["verdict"].startswith("VERDICT: PASS"))
        response["verdict"] = "MAYBE"
        with self.assertRaises(ValueError):
            validate_response("verify", response, "provider-b")
