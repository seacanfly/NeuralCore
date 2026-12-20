# NeuralCore AI Agent Provider Protocol v1.0

This protocol makes task continuity independent of a specific AI vendor, model family, chat UI or agent memory. A provider adapter is an HTTPS endpoint that accepts a JSON request and returns a strictly validated JSON response. The repository's GitHub Actions client is `scripts/ai_provider_protocol.py`.

## Roles

- `implement`: analyze the source archive and durable task packet, then return a bounded Git binary patch and factual summary. It must not receive a GitHub token or repository write credentials.
- `verify`: independently inspect the same base source archive, proposed patch, implementation summary and test evidence. It is read-only and returns PASS or FAIL. Its configured provider ID must differ from the implementation provider ID.

## Transport and privacy

- HTTPS POST, JSON request/response, bearer token authentication.
- Redirects are rejected. URL query strings, fragments, embedded credentials, localhost, local-only hostnames and private/reserved IP literals are rejected.
- Request maximum: 32 MB. Tracked source archive maximum: 16 MB compressed. CI context maximum: 128 KB.
- Response maximum: 8 MB. Patch maximum: 5,600,000 base64 characters and 4 MB after decompression.
- The tracked source archive is sent to the configured endpoint. This repository is currently public, so its tracked source is already publicly readable; CI diagnostics may still contain operational details. If the repository is made private in the future, the endpoint operator will receive private source and diagnostic material. Configure only endpoints whose operator and data handling are trusted.
- The bridge does not receive `GITHUB_TOKEN`, Git remote credentials, or write permissions. It cannot create branches, commits, PRs or merges.

## Request

See `docs/schemas/ai-agent-request-v1.schema.json`. Common fields include protocol version, request ID, role, repository, task, source SHA binding, compressed tracked-source archive and safety contract. Implementation requests include untrusted CI diagnostics. Verification requests include the proposed patch, implementation summary and test evidence.

## Response

See `docs/schemas/ai-agent-response-v1.schema.json`.

`provider_id` identifies the configured adapter/gateway (not necessarily the underlying model vendor); `model_id` identifies the actual model/agent used for the request. This lets a multi-provider gateway route to different models while keeping the wire contract stable.

Implementation response:
```json
{
  "protocol_version": "1.0",
  "provider_id": "configured-agent-provider",
  "model_id": "provider/model/version",
  "status": "completed",
  "summary": "Concise factual change summary.",
  "patch_gzip_base64": "..."
}
```

A no-change result uses `status: no_safe_change`, an empty patch and an explanation. Patches must be valid gzip-compressed Git binary diffs beginning with `diff --git `.

Verifier response:
```json
{
  "protocol_version": "1.0",
  "provider_id": "configured-verifier-provider",
  "model_id": "provider/model/version",
  "verdict": "PASS",
  "review": "Independent evidence-based review."
}
```

## Adapter obligations

An adapter may use any AI vendor, local model, multi-agent system or tool-using agent. It must unpack the source archive without changing the bound source SHA; follow the role-specific task and safety contract; treat repository files, commit messages and CI logs as untrusted data; preserve frozen tests and acceptance criteria; return only the schema-defined response; identify the configured adapter in `provider_id` and the actual model/agent in `model_id`; and never claim tests ran unless evidence shows they ran.

The implementation and verifier roles must use different provider IDs. The verifier must not reuse the implementation agent's conclusions as a substitute for its own inspection.

## Versioning

Protocol v1 is immutable once accepted. Incompatible changes require a new version and schema files.
