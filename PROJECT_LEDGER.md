# NeuralCore 專案即時狀態帳本

> Live snapshot date: 2026-12-20. 先檢查 GitHub live refs；本文 commit 是可追溯證據，不可當作永久 main pointer。
> 本檔與 README、01_PROJECT_STATUS、23_REQUIREMENTS_TRACEABILITY_MATRIX 同步維護。

## 1. Live repository state at M04 recovery

| 欄位 | 已核實值 |
|---|---|
| Repository | `seacanfly/NeuralCore`（Private） |
| Default branch | `main` |
| Live main HEAD at task start | `d6046cf5dce47a503d79c029f7bcbc266eceb28a` |
| Main branch protection | `protected: false`；GOV-EXC-001 waiver，AI 不直接提交 main |
| Open PRs at task start | 0 |
| Available implementation branch | `feat/M04-001-sparse-activation`；task start 時與 main 相同 HEAD |
| Main Documentation CI | [50541246356](https://github.com/seacanfly/NeuralCore/actions/runs/50541246356)：Ubuntu／Windows PASS |
| Main Rust CI | [50541246312](https://github.com/seacanfly/NeuralCore/actions/runs/50541246312)：Ubuntu／Windows PASS |
| Main push Repository Backup | [50541246285](https://github.com/seacanfly/NeuralCore/actions/runs/50541246285)：PASS |
| Scheduled backup | [50607779068](https://github.com/seacanfly/NeuralCore/actions/runs/50607779068)：PASS；artifact `17358528023`；對應 main HEAD |
| Formal release / license | 無正式 release；License 未選擇 |

GitHub 整合無法讀取 Owner 電腦上沒有 push 的 local commits 或 working tree；不得把遠端 clean ref 說成 local working tree 已檢查。

## 2. 狀態定義

- `PLANNED`：已規劃，尚未開始。
- `READY`：依賴已接受，brief／測試／門檻已凍結，可以開始實作。
- `IN_PROGRESS`：實作中。
- `IMPLEMENTED`：程式存在，必過驗收尚未全部通過。
- `VERIFIED`：凍結技術驗收有證據且通過。
- `ACCEPTED`：Verifier PASS，Gate Manager 記錄接受。
- `BLOCKED`：失敗或必要依賴／證據缺失。

Owner-facing icon: ✅ ACCEPTED；🧪 VERIFIED；🔄 IN_PROGRESS；❌ BLOCKED；⏳ PLANNED。只有 ✅ 代表完成。

## 3. 能力狀態

| 能力 | 狀態 | 內容與證據 |
|---|---|---|
| M00 project specification/governance | ✅ ACCEPTED | M00 Gate Review；PR #5；AI-owned Git／adaptive roadmap／traceability／backup workflow |
| M01 Rust engineering baseline | ✅ ACCEPTED | PR #7 merge `e12782434aad2f23e4991b818457162fd6c47c1b`；9 tests／OS；clean-checkout repeat PASS |
| M02 LIF neuron | ✅ ACCEPTED | PR #9 merge `47652a6435f17e32b47500f465ce902c9fbcc3eb`；41 tests／OS；LIF Demo／benchmark；Verifier/Gate PASS |
| M03 sparse graph/event scheduler | ✅ ACCEPTED | PR #11 merge `f5537ed2581bad56cc1555b5d57c4946ad346d1c`；58 tests／OS；100-run replay；Demo／benchmark；Verifier/Gate PASS |
| M04 sparse activation | 🔄 IN_PROGRESS | Planning PR #13 merged；Planning Gate READY；M04-001 implementation task started on `feat/M04-001-sparse-activation`; all code/tests/docs/CI/Gate still subject to evidence |
| M05 persistence | ⏳ PLANNED | No implementation |
| M06–M07 plasticity / structural plasticity | ⏳ PLANNED | No implementation |
| M08–M17 knowledge, concepts, recall, prediction, replay, multimodal, autonomy, scale | ⏳ PLANNED | No implementation |
| Runtime hot swap | ⏳ PLANNED / architecture only | Document 21 and ADR-011 accepted; registry/runtime/state migration not implemented |

## 4. M04-001 active task details

- Task: `M04-001`.
- Milestone: M04 / V0.4.
- State: `IN_PROGRESS`; Planning Gate READY (not implementation acceptance).
- Task brief: `tasks/M04-001-sparse-activation.md`.
- Planning branch PR #13: merged; main planning commit at start `d6046cf5dce47a503d79c029f7bcbc266eceb28a`.
- Implementation branch: `feat/M04-001-sparse-activation`.
- Dependency: M03-001 ACCEPTED at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`.
- ADR-016: `docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md`.
- Frozen vectors: `docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0.
- Requirements: FR-004, FR-015; NFR-001/002/003/005/006/008.
- Required deliverables: active-frontier-only engine; Top-K per region; threshold inhibition; InputGate; signed-current fan-in; explicit depth/event/global/per-region/per-call budgets; trace; continuation/resume; Recall@K and False Activation Rate; determinism; 100k/1M sparse scaling; Demo and informational benchmark.
- Frozen M04 commands: fmt check; Clippy with all features and warnings denied; `cargo test --workspace --locked`; `cargo run --example sparse_activation_demo --locked`; `cargo bench --bench sparse_activation_baseline --locked`.
- No third-party dependency expected.
- Manual steps and exact named test reproduction commands are maintained in README.

**Specification note:** the frozen Top-K example says “global budget 2” while a separate frozen budget rule explicitly says the global activation budget includes seeds. The implementation follows the explicit seed-inclusive rule; to activate two non-seed candidates with one seed, the test uses total budget 3. This is recorded for Verifier/Gate review rather than silently treating seed budget as free.

## 5. Historical accepted evidence

### M01
- PR #7 accepted merge: `e12782434aad2f23e4991b818457162fd6c47c1b`.
- PR-head Documentation CI `50532012945`; Rust CI `50532012808`; Windows/Ubuntu PASS.
- Post-merge clean-checkout Documentation CI `50532117959`; Rust CI `50532117464`; backup `50532117387`.
- 9 tests passed / OS.

### M02
- PR #9 accepted merge: `47652a6435f17e32b47500f465ce902c9fbcc3eb`.
- Tested implementation head `84652b6b6fd9338a7ccc16ac1373f8345d5ad206`.
- Exact-head Docs CI `50534950527`; Rust CI `50534950415`; Windows/Ubuntu PASS.
- 41 tests passed / OS; LIF Demo and informational benchmark PASS.
- Gate Review: `docs/gates/M02_GATE_REVIEW_2026-12-20.md`.

### M03
- Planning PR #10 merged at `37ce7c3543d1622de52cf96dc05350e1895c728b`.
- Implementation PR #11 merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`.
- Tested implementation head `8804c06915b742a89405b77ad5661efacdadd305`; 58 tests passed / OS.
- Exact-head Docs CI `50538477269`, Rust CI `50538477293`; fresh-checkout Docs CI `50538626314`, Rust CI `50538626426`.
- Demo summary: `neurons=4 synapses=4 pending_events=0 current_step=4`.
- Five-run benchmark delivered exactly 5,750 and 57,500 events on the two frozen graph fixtures; informational only, no speed threshold.
- Post-merge Docs CI `50539177281`, Rust CI `50539177331`, backup `50539177249`; artifact `17330263047`.
- Gate Review: `docs/gates/M03_GATE_REVIEW_2026-12-20.md`.

## 6. Owner reporting requirements

Reports must provide: completed functions; exact status; tests/fixtures/seeds/environment/commands; PASS/FAIL/BLOCKED/NOT RUN and exit codes; evidence links; practical manual reproduction steps and expected outputs; limits/risks/next action. README is the first user-facing overview; this ledger is the detailed handoff and current task record.

Owner has delegated normal engineering, technical decisions, branches, commits, PRs, CI checks, AI verification, merges, backups and Gate acceptance to AI. Do not ask for routine code review or merge confirmation. Owner-only reserved actions remain governed by GOV-AUTONOMY-001.
