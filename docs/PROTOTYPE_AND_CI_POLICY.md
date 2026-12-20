# Prototype, Testing, CI and CD Policy

> Binding policy for prototype, testing and CI. M00–M03 are accepted and merged. M04-001 planning Gate is READY; its first implementation exists on open PR #14, not on main and not Gate-accepted. PR #14 is currently diverged from live main and has unresolved integration/specification evidence issues; see workstreams/M04-001.md. M05 remains PLANNED. This header is a policy note, not live branch status.


## 1. Decision summary

- **Testing infrastructure is active.** The repository contains a dependency-free specification validator, documentation CI, a verified main-backup workflow, and the M01 Rust quality CI workflow.
- **Feature-level test prototypes are created alongside the milestone that needs them**, not as a large speculative implementation before M01/M02.
- **A reference test and acceptance fixture must be designed before or alongside production implementation.** For algorithmic code, use a test-first workflow: freeze equations, units, input vectors, expected outputs and tolerances before coding.
- **M00 CI includes documentation validation and verified repository backup.** `docs-ci.yml` checks required specs, traceability IDs, policy consistency and local links. `repository-backup.yml` runs on main pushes and weekly, creates a full main Bundle, verifies it, restores into a clean directory, validates the restored docs and uploads the Bundle plus SHA-256/manifest as an Actions artifact. It uses read-only `contents` permission. This is a GitHub-hosted recovery copy, not an independent cross-provider/offline disaster-recovery copy.
- M01 Rust build/lint/test/doc CI is accepted on the frozen Windows/Linux matrix. M02 extends it with the deterministic LIF demo and informational benchmark smoke. Add property, concurrency, fuzz and long-run jobs only when the related capability needs them.
- **CD/deployment is not enabled now.** NeuralCore is not yet a distributable runtime product. Add release packaging and publishing only when M13 has an accepted release candidate and a separate owner-approved release workflow.

## 2. Prototype policy

### 2.1 Do not build a speculative full prototype now

M00 was documentation/governance only and M01 established engineering infrastructure. M02-001 is the first accepted feature-level prototype and is deliberately limited to one deterministic LIF neuron plus a replaceable model contract. M03-001 graph/event fixtures were frozen before implementation; graph implementation is ACCEPTED and merged, with post-merge CI and Repository Backup verified. M04-001 activation fixtures, ADR-016 and reference vectors v1.0.0 were frozen before implementation. The implementation, tests, demo and benchmark exist on PR #14 but are not merged or accepted; see the active checkpoint for current branch divergence and spec issues. Learning/plasticity prototypes remain deferred.

### 2.2 Build a small proof at the right milestone

For each milestone:
1. Freeze the question, hypothesis, scope and measurable success condition.
2. Create a minimal fixture or prototype that tests only that question.
3. Keep exploratory code in `experiments/<task-id>/` or a milestone-local `examples/` path; never import it into production crates by accident.
4. Compare at least one baseline or control where the claim requires comparison.
5. Record environment, seed, data provenance, resource use, results and limitations.
6. Decide: discard, repeat, or promote through a normal task and review.

### 2.3 Prototype promotion rules

A prototype is not production code. Promotion requires:
- current milestone scope permits it;
- AI Technical Lead-approved task under GOV-AUTONOMY-001 and, where needed, accepted ADR;
- production API and failure behavior defined;
- deterministic tests and regression fixtures;
- memory/compute budget and error handling;
- documented license and dependency review;
- benchmark evidence when performance is part of the claim.

No future-milestone prototypes may be merged into production code early. A research-only experiment may be approved separately, but it does not unlock a later milestone.

## 3. Test strategy by stage

| Stage | Test infrastructure / prototype to add |
|---|---|
| M00 | This docs validator; milestone/relative-link consistency; repository backup/restore drill |
| M01 | Rust workspace smoke test; `fmt`, `check`, Clippy, unit/integration/doc tests; Windows + Linux CI |
| M02 | LIF reference vectors, boundary cases, deterministic replay; add property tests only after invariants are explicit |
| M03–M04 | Hand-computed graph fixtures, event ordering, ID lifecycle, sparse-activation counters |
| M05–M07 | Serialization fixtures, corruption/version rejection, STDP/plasticity reference cases, bounded-growth stress tests |
| M08–M12 | Synthetic knowledge datasets, leakage-safe splits, recall/prediction/generalization metrics, replay/forgetting controls |
| M13 | End-to-end reproducibility, clean-install, adapter failure isolation, persistence/restart and regression suite |
| M14–M17 | Adapter contract tests, multimodal benchmark suite, scale/soak tests, concurrency exploration and resource profiling |

Tests should use small deterministic fixtures in pull-request CI. Large benchmarks, long soak tests and GPU tests may run on scheduled or manually triggered runners, but release gates must retain their evidence.

## 4. CI policy

### 4.1 M00: active now

The Documentation CI workflow `.github/workflows/docs-ci.yml` validates required documents, M00–M17 planning index and dependency constraints and local Markdown links on Ubuntu and Windows. It has read-only repository permissions, does not expose secrets, and pins `actions/checkout` to a full commit SHA. Its pull-request workflow explicitly checks out the PR head SHA rather than GitHub's synthetic merge ref.

The workflow is enabled. Main push baseline run 50528019992 succeeded on both Ubuntu and Windows for M00-accepted main commit `7e428a98c6a35688c3415479620bf9ea6975dfc7`. PR #7 runs the same validator on the M01 task branch; current exact-head results are recorded in `PROJECT_LEDGER.md`. Platform branch protection is waived, so AI Integrator verifies every applicable exact-head job before merge. No Owner action is required.

### 4.2 M01: mandatory Rust CI

M01 adds and runs:
- pinned stable Rust toolchain;
- `cargo fmt --all -- --check`;
- `cargo check --workspace --all-targets --locked`;
- `cargo clippy --workspace --all-targets --locked -- -D warnings`;
- `cargo test --workspace --locked`;
- `cargo doc --workspace --no-deps --locked`;
- `cargo build --workspace --all-targets --locked`;
- CLI health smoke operation and non-zero invalid-command integration test;
- Windows 2025 / `x86_64-pc-windows-msvc` and Ubuntu 24.04 / `x86_64-unknown-linux-gnu` matrix;
- explicit checkout of `github.event.pull_request.head.sha` on pull requests so CI evidence maps to the exact PR head;
- Cargo.lock policy and reproducible clean-checkout build using the exact pinned Rust 1.100.1 toolchain.

M01 CI is implemented on `feat/M01-001-rust-workspace-quality-baseline`. M01 is ACCEPTED: exact-head Documentation CI and Rust CI passed on Windows/Linux for PR #7 using fresh runner checkouts; AI Verifier PASS and Gate Review ACCEPTED are recorded. The PR awaits a final CI rerun after Gate/status documentation updates and merge.

Only commands applicable to existing workspace targets run. Do not create fake crates or placeholder tests merely to make the pipeline green.

### 4.3 Later CI jobs

Add a job only when the relevant capability and its dependencies are ready; the AI Technical Lead may parallelize independent tracks.
- M02 numerical reference tests;
- M03–M07 graph invariants, property tests and concurrency tests;
- M05 checkpoint compatibility and corruption tests;
- M06+ Miri where unsafe code or low-level memory assumptions justify it;
- M07+ stress/resource budget checks;
- M08+ dataset schema/provenance validation;
- M13 end-to-end and adapter contract jobs;
- M16 scale benchmark and soak jobs.

Keep fast pull-request checks separate from heavy scheduled/manual jobs. A mandatory gate must not depend on an unrecorded local-only test.

## 5. CD / release policy

No deployment or automatic publication is enabled in M00/M01. CI verifies changes; CD packages and publishes an accepted version. They are separate responsibilities.

At M13 or later, a release workflow may be proposed to:
- trigger only from an owner-approved version tag or release event;
- rebuild from a clean commit with locked dependencies;
- produce checksums and build metadata;
- publish artifacts only after all release-gate checks pass;
- never publish model state, private datasets, secrets or unreviewed checkpoints;
- use least-privilege, short-lived credentials where supported;
- support release withdrawal and artifact traceability.

CD requires a separate R2 proposal/ADR and independent AI review. Public publication, credentials, secrets, billing and external deployments remain Owner-reserved under GOV-AUTONOMY-001. Do not add deployment keys or publish tokens to repository files or ordinary CI jobs.

## 6. Workflow security

- Use least-privilege `permissions` for each workflow.
- Pin third-party actions to full commit SHAs; periodically review updates through isolated changes.
- Do not execute untrusted pull-request code with write permissions or secrets.
- Do not use `pull_request_target` to check out and execute untrusted fork code.
- Do not let CI auto-commit, auto-push, auto-merge, rewrite files or weaken tests.
- Treat workflow changes and secrets as R2/R3-controlled repository configuration.

## 7. Completion evidence

For each CI change, record workflow path, expected triggers, permission set, action commit SHAs, successful run URL/ID, runner OS and exact checks. A local YAML file is not proof that CI has run; a successful run is not a required merge gate unless repository protection enforces it.


## 8. Official GitHub references

Repository owners and AI contributors must consult current official GitHub documentation when configuring remote protection or Actions security:

- [About protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
- [Available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)
- [GitHub Actions security hardening](https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions)
- [Workflow dependency lockfiles](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles)

Feature availability may depend on repository visibility and account plan. Verify the actual UI and plan rather than assuming a private repository has the same ruleset options as a public repository.
