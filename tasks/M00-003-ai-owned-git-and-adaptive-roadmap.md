# M00-003 — AI-owned Git operations, adaptive roadmap and owner reporting

- Task ID: M00-003
- Milestone: M00 / V0.0 — specification, governance and engineering readiness
- Status: IN_PROGRESS
- Risk: R2 — cross-document governance and planning policy; no runtime code
- Base commit: cc15ad6efc217cd38119e38f9b876234e450b0ab
- Branch: docs/ai-owned-git-adaptive-plan

## Objective

Make the owner's standing delegation operational and consistent across the entire repository:
- AI owns routine Git/GitHub operations end-to-end.
- Owner does not review source code, operate Git, approve routine PR merges or sign routine Gate decisions.
- AI reports implemented features, current progress, exact test methods/results, evidence and concise manual validation steps.
- AI may adapt architecture and milestone planning to the ultimate target using evidence and real dependency relationships.

## Scope

- Add the AI operating model and owner reporting contract.
- Add the FR/FTS/NFR requirements traceability matrix with stable NFR-001..NFR-010 identifiers.
- Add ADR-012 and synchronize authority, Git, roadmap, recovery, templates, status, entry points and repository governance docs.
- Replace strict ordinal milestone locking with dependency-based Gates; keep all final requirements and objective acceptance evidence.
- Correct the M00 backup criterion so the historical Bundle is not counted as current-main evidence.
- Add a read-only GitHub Actions workflow that creates, verifies, restores and stores a current-main Bundle artifact on main pushes and weekly.
- Extend the documentation validator to require and validate the new governance/traceability docs.

## Explicit exclusions

- No Rust workspace, neuron model, graph engine, learning algorithm or runtime hot-swap implementation.
- No repository visibility, branch protection, account permission, credentials, billing or release-publication setting changes.
- No direct write to main; all work remains on this isolated task branch and is integrated through a PR.

## Acceptance criteria

- AI-owned routine Git responsibilities and the owner's report-only role are unambiguous and consistent.
- No normative document/template still requires Owner routine source review, PR merge approval or Gate sign-off.
- The AI retains task branch → PR → exact-head CI → independent Verifier → AI Integrator merge; it never writes directly to main.
- Final outcomes remain intact; milestone dependency Gates permit independent workstreams without skipping prerequisites.
- Every FR-001..FR-017 and FTS-001..FTS-008 appears in the traceability matrix with modules, planned gates and concrete verification directions.
- M00 historical backup evidence is correctly marked historical; current-main bundle/restore remains PENDING until actually verified.
- Documentation validator passes and GitHub Actions CI succeeds on Ubuntu and Windows for the exact PR head.
- After merge, Repository Backup workflow succeeds on the new main commit, uploads the bundle/SHA-256/manifest, and its logs show clean restore plus restored docs validation PASS.
- AI Verifier independently checks the complete diff and Gate Manager records the result. No owner code review or routine approval is required.

## Verification plan

- Check all normative files and templates for obsolete owner-approval language.
- Validate every FR and FTS identifier in the traceability matrix.
- Run python scripts/validate_docs.py and verify all local Markdown links.
- Check exact-head Documentation CI on Ubuntu and Windows.
- Confirm main branch remains private, protected:false, unchanged by this task.
