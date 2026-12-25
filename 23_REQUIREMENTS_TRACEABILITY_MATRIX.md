# NeuralCore 需求追蹤矩陣

> 狀態基準：規格已建立；所有功能目前均需以 source code、測試及 Gate 證據更新狀態。
> 本矩陣把最終目標、功能需求、模組、任務／階段、測試和驗收證據連接起來。它是活文件，允許 AI 依技術路線重排階段，但不可失去需求覆蓋。

## 1. 狀態與更新規則

| 狀態 | 意義 |
|---|---|
| PLANNED | 有需求及規劃，尚未實作 |
| READY | 前置依賴、brief、測試和門檻已凍結 |
| IN_PROGRESS | 實作中 |
| IMPLEMENTED | 程式／功能存在，未完成全部驗收 |
| VERIFIED | 凍結的技術驗收已有證據並通過 |
| ACCEPTED | AI Gate Manager 根據獨立 Verifier PASS 接受 |
| BLOCKED | 缺少依賴、證據、環境或遇到失敗 |
| DEFERRED | 有理由暫緩，不代表需求已達成 |

更新任何需求時，AI 必須同步記錄實際任務 ID、測試路徑／命令、CI／artifact／report 證據及 commit。規劃階段只表示預定覆蓋範圍，不代表功能已完成。需求 ID 不得因重排而刪除；如需改變需求含義，必須建立 ADR 並保留舊版追蹤。

## 2. 功能需求（FR）追蹤

| 需求 ID | 驗收結果 | 負責模組／能力 | 主要規劃階段 | 核心測試及證據 |
|---|---|---|---|---|
| FR-001 | 建立、查詢、刪除／回收；ID generation 不混淆 | Domain IDs、Neuron Store、Graph Engine | M03 | ID lifecycle、slot reuse、stale-handle tests |
| FR-002 | 固定輸入下符合已凍結 LIF 方程與時間行為 | Neuron Model API、LIF implementation | M02 | analytic/numeric reference vectors、boundary and determinism tests |
| FR-003 | 只向有效 target 投遞，delay／weight／排序正確 | Sparse Graph、Event Scheduler | M03 | hand-calculated single/multi-hop、delay、branch/fan-in、event-order fixtures |
| FR-004 | 活動集合可限制，未觸及節點不進入本輪計算 | Sparse Activation Engine | M04 | active-frontier counters、noise-node scaling、precision/recall tests |
| FR-005 | ACCEPTED（M06 fixed-topology plasticity）：M06-001 STDP、M06-002 Hebbian、M06-003 homeostasis／rule composition／bounded event log 均已 COMPLETE / ACCEPTED / MERGED；不包含自動建邊與修剪（FR-006 / M07） | Plasticity Engine | M06-001 / M06-002 / M06-003 | STDP-001..022、HB-001..015、HC-001..039、MB-001..009；snapshot／restore、atomic weight updates、topology invariants、cross-platform deterministic digests；M06-003 merge `a4dbae31`，post-merge Rust/Docs/Backup #51596954605/#51596954513/#51596954584 PASS |
| FR-006 | 自動建邊／修剪並遵守 budget、去重及 ID 安全 | Structural Plasticity | M07-001（規劃中；ADR-024 尚未接受，未授權實作） | SP-019..026（固定人口、degree/global/regional budget、prune+grow）；SP-071..078（G1000-STRESS：100,000 次已提交拓撲操作、G4000-CLASSIFICATION、20 次完整重播）；SP-135..137（digest/事件 provenance）；實際驗收須待 Planning Gate 接受後執行對應 tests、跨平台 digest 與 benchmark；目前均為 proposed/unexecuted |
| FR-007 | 接收有來源的標準輸入事件 | Ingestion API、Observation Model | M08 | schema validation、idempotency、size limits、invalid-input isolation |
| FR-008 | 已知／相似／新穎／歧義概念處理 | Concept Resolver、Assembly Manager | M09 | frozen synthetic split、macro-F1、novel/abstain and false-merge tests |
| FR-009 | 主張可追溯來源、時間、上下文和抽取版本 | Provenance / Evidence Store | M08 | provenance completeness、conflicting-claim and source-chain tests |
| FR-010 | 舊經驗可抽取重放並測量遺忘 | Episodic Memory、Replay Scheduler | M12 | A/B/C continual-learning sequence、no-replay control、recovery tests |
| FR-011 | 部分線索可召回候選及激活路徑 | Recall Engine、Memory Index、Sparse Activation | M10 | holdout/paraphrase queries、Recall@K、Precision@K、ablation/path trace |
| FR-012 | 記錄預測、結果、誤差及對局部學習的影響 | Prediction / Feedback / Reward Plasticity | M11 | sequence holdout、reward controls、eligibility decay、calibration |
| FR-013 | 保存、載入、校驗及遷移持久狀態 | Persistence、Snapshot、Migration | M05-001 snapshot/restore；M05-002 atomic two-slot store；M05-003 schema migration | round-trip、corruption rejection、interrupted-write、restore-continuation、migration、rollback |
| FR-014 | 替換 encoder 不需修改神經核心 | Encoder Contract、Adapter Registry | M08、M14 | two independent adapters、shared conformance and failure-isolation tests |
| FR-015 | 可檢查網絡、來源、活動和學習事件 | Observability、Trace、Metrics | M03 起逐步；M13 整合 | trace completeness、metrics correctness、CLI/API smoke and export |
| FR-016 | 至少兩個獨立實作遵守同一契約，呼叫端不改 | Capability Contracts、Registry、Adapters | M01 契約基礎；各能力階段；M13 整合 | shared contract conformance suite for each capability |
| FR-017 | H0–H2 相容切換不重啟 host；有狀態遷移、原子啟用、drain、rollback | Runtime Host、Module Registry、State Migration | M01 boundaries; M05-003 snapshot schema migration; M05-004 module-state migration primitive; M13/M14 live runtime integration proof | live-workload switch, mixed-generation, migration, fault-injection, rollback, no-host-restart tests |

## 2.1 M02-001 task-level traceability

| Task | Requirement coverage | Frozen implementation / test evidence |
|---|---|---|
| M02-001 LIF neuron dynamics | FR-002; NFR-001; NFR-002; NFR-005; NFR-006; NFR-008 | `tasks/M02-001-lif-neuron-dynamics.md`; `docs/decisions/ADR-014-lif-discrete-time-semantics.md`; `docs/benchmarks/M02-001-lif-reference-vectors.md` |
| Explicitly not covered by M02-001 | FR-001 stable neuron ID lifecycle; FR-003 graph/event propagation; FR-005/006 plasticity | These remain mapped to M03, M06 and M07. M02 has one isolated neuron instance and no neuron registry, synapse or graph. |

M02-001 is ACCEPTED and merged by PR #9 at `47652a6435f17e32b47500f465ce902c9fbcc3eb`; exact-head Windows/Linux CI, AI Verifier, Gate, post-merge CI and Repository Backup all passed.

## 2.2 M03-001 task-level traceability

| Task | Requirement coverage | Frozen implementation / test evidence |
|---|---|---|
| M03-001 sparse graph and deterministic spike-event propagation | FR-001; FR-003; FR-015; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008 | tasks/M03-001-sparse-graph-and-event-propagation.md; docs/decisions/ADR-015-sparse-graph-and-event-semantics.md; docs/benchmarks/M03-001-sparse-graph-reference-vectors.md v1.0.0 |

M03-001 is ACCEPTED by `docs/gates/M03_GATE_REVIEW_2026-12-20.md` and merged in PR #11 at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`. The task brief, ADR-015 and reference vectors/benchmark are frozen; graph IDs, sparse adjacency, synapse lifecycle and deterministic event scheduler passed exact-head and fresh-checkout Windows/Linux CI plus AI Verifier. FR-001/FR-003 implementation is now present on main; post-merge Documentation CI, Rust CI and Repository Backup all passed.

## 2.4 M04-001 task-level traceability

| Task | Requirement coverage | Frozen planning / future implementation evidence |
|---|---|---|
| M04-001 selective sparse activation and competitive inhibition | FR-004; FR-015; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008 | `tasks/M04-001-sparse-activation.md`; `docs/decisions/ADR-016-sparse-activation-frontier-and-selection.md`; `docs/benchmarks/M04-001-sparse-activation-reference-vectors.md` v1.0.0; `docs/gates/M04_PLANNING_GATE_REVIEW_2026-12-20.md` |

M04-001 is ACCEPTED and merged in PR #45 at `ce733cda74b59abf6f1c3c9fa0b15ed43ed0f667`. The final implementation has 21 integration tests, Windows/Linux exact-head CI, Verifier PASS and accepted Gate; post-merge Documentation CI, Rust CI and Repository Backup all passed. See `docs/gates/M04_IMPLEMENTATION_GATE_REVIEW_2026-12-21.md`.


## 2.5 M05 task-level traceability

| Task | Requirement coverage | Planning / frozen implementation evidence |
|---|---|---|
| M05-001 versioned snapshot model and restore | FR-013; FR-017 foundation; NFR-002; NFR-005; NFR-006; NFR-008 | `tasks/M05-001-versioned-state-persistence.md`; `docs/decisions/ADR-017-versioned-snapshots-and-atomic-commit.md`; `docs/benchmarks/M05-001-persistence-reference-vectors.md` v1.0.0; `docs/gates/M05_PLANNING_GATE_REVIEW_2026-12-21.md` |
| M05-002 atomic two-slot durable snapshot store | FR-013; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008 | `tasks/M05-002-atomic-two-slot-store.md`; `docs/decisions/ADR-018-m05-two-slot-store-locking-and-fault-injection.md`; `docs/benchmarks/M05-002-storage-fault-vectors.md` v1.0.0; `docs/gates/M05-002_PLANNING_GATE_REVIEW_2026-12-21.md` |
| M05-003 versioned snapshot schema migration foundation | FR-013; FR-017 migration foundation; NFR-001; NFR-002; NFR-003; NFR-005; NFR-006; NFR-008 | `tasks/M05-003-versioned-schema-migration.md`; `docs/decisions/ADR-019-versioned-snapshot-schema-migration.md`; `docs/benchmarks/M05-003-schema-migration-vectors.md` MIG-001..023; `docs/gates/M05-003_PLANNING_GATE_REVIEW_2026-12-22.md` |
| M05-004 runtime module-state migration foundation | FR-017 migration foundation only; reuses FR-013 accepted snapshot/recovery guarantees without changing snapshot wire format | `tasks/M05-004-runtime-state-migration-foundation.md`; `docs/decisions/ADR-020-runtime-module-state-migration.md`; `docs/benchmarks/M05-004-runtime-state-migration-vectors.md` RSM-001..025; `docs/benchmarks/M05-004-runtime-state-migration-benchmark.md`; `docs/verification/M05-004-runtime-state-migration.md`; `docs/gates/M05-004_IMPLEMENTATION_VERIFIER_REVIEW_2026-12-23.md`; `docs/gates/M05-004_IMPLEMENTATION_GATE_REVIEW_2026-12-23.md`; `docs/gates/M05_AGGREGATE_GATE_REVIEW_2026-12-23.md` |

M05-001 is ACCEPTED/MERGED at 19221969a951dd88eefa6fd8519a6b1228259350. M05-002 is ACCEPTED/MERGED via PR #53 at a5de16cb5c0ace9cda3d275be1445b0339751f2f; exact-head Rust #50834294495 and Docs #50834294490 PASS, post-merge Rust #50834958665, Docs #50834958729 and Repository Backup #50834958608 PASS. M05-003 Planning Verifier PASS and Planning Gate ACCEPTED/MERGED via PR #55; implementation active on feat/M05-003-schema-migration-impl-sync with v2 codec, bounded registry, durable store migration and failure-injection tests added; exact-head Documentation CI #51029877169 and Rust CI #51029877171 PASS on Ubuntu 24.04/Windows 2025; dedicated 1k/10k codec migration benchmark (5 warm-ups, 100 measured cycles) PASS on both platforms; 100-fixture migrated restore/continue equivalence, reused/deleted neuron-ID slot and pending graph-state preservation, strict v1 unknown-field, unsupported format/future-schema, all resource ceilings, newest-v1 slot preservation and generation overflow tests included. MIG-001..MIG-023 implementation-side test mapping is recorded in `docs/benchmarks/M05-003-schema-migration-vectors.md` §9, including neuron/synapse free-list and retired allocator state, weighted/delayed-event and distinct LIF-state fixtures; Final exact-head Rust CI #51085507567 and Documentation CI #51085507551 PASS on 8a2d5cf5461f999e9defa4d01df54bc961264d3c; PR #58 merged at 03423b5b425bb45f88c4110fab89053b10921fb0; post-merge Rust CI #51086421879, Documentation CI #51086421893 and Repository Backup #51086421858 PASS (artifact 17556709657 verified). M05-003 Implementation Gate ACCEPTED; read-only AI verifier execution-independence limitation is disclosed. M05-004 FR-017 runtime module-state migration primitive is in planning on plan/M05-004-runtime-state-migration; Planning Verifier PASS with disclosed same-model limitation; Planning Gate ACCEPTED; exact-head Docs CI #51109648786 and Rust CI #51109648804 PASS on 03e17c8452be14df8679b90d485a89344a97b5a0; no source implementation started pending planning PR #60 merge. M05 as a whole remains IN_PROGRESS until M05-004 and the final Gate pass.

## 3. 最終需求（FTS）追蹤

| 最終需求 | 主要模組 | 依賴能力 | 最終驗收證據 |
|---|---|---|---|
| FTS-001 原始資料建立表示 | Input / Encoder / Representation Registry | 多模態 adapter、自監督表示研究 | 每模態獨立 holdout、noise/missing/OOD 測試；表示品質和下游表現 |
| FTS-002 自動形成概念與神經群組 | Concept Formation、Assembly Manager | representation、novelty、memory mapping | 概念區分、穩定度、false merge/split、novelty tests |
| FTS-003 自動建立及修改連接 | Graph、Plasticity、Structural Plasticity | spikes、eligibility、feedback、budgets | growth/strengthen/weaken/prune、false connection、bounded growth |
| FTS-004 相關神經元選擇性激活 | Sparse Activation、Routing、Inhibition | encoder candidate、memory index、graph | activation precision/recall、false activation、sparsity、path trace |
| FTS-005 持續學習與抗遺忘 | Replay、Consolidation、Persistence | provenance、snapshot、memory budget | continual-learning sequence、retention、recovery and replay controls |
| FTS-006 聯想、預測與組合推理 | Recall、Prediction、Evaluation | concept、memory、feedback | unseen combinations、partial cue、calibration、evidence path、abstention |
| FTS-007 自主評估與修正 | Evaluation、Active Learning、Policy / Safety | prediction error、provenance、rollback | noisy/contradictory/OOD fault injection、correction trace、stop/rollback |
| FTS-008 全系統可替換與熱切換 | Contracts、Runtime Host、Registry、Persistence | two implementations per capability、migration、generation safety | full system live-switch, fault injection, no data/event loss, rollback and performance budget |

## 4. 跨領域非功能要求

| 領域 | 必須保留的要求 | 驗證方向 |
|---|---|---|
| 可移植性 | Windows / Linux；CPU fallback | clean-clone CI/build/run matrix |
| 可重現性 | 固定 seed、事件排序、資料版本、參數 | repeat-run hashes、per-seed reports |
| 安全性 | safe Rust 優先；adapter sandbox/bounds；外部輸出驗證 | Clippy、Miri/fuzz where justified、fault injection、supply-chain review |
| 可恢復性 | snapshots、schema version、backup and restore | corruption/interruption/old-version fixtures、restore drills |
| 效能 | sparse work、memory and latency budget | reference CPU benchmark、profile、scale/soak report |
| 可觀測性 | module/generation/state revision/audit trace | structured logs、metrics、switch audit and trace checks |
| 可替換性 | contracts/manifest/conformance/version negotiation | two independent implementations and compatibility suite |
| 熱替換 | H0–H2 live switching; H3 controlled restart | live process identity、atomic generation、drain、rollback |

## 5. 非功能需求（NFR）追蹤

| 需求 ID | 驗收重點 | 負責模組／橫切能力 | 驗證方向 |
|---|---|---|---|
| NFR-001 | safe Rust 優先；unsafe 最小且有安全論證；adapter 隔離和資源限制 | Core safety、Adapter Host、Sandbox | Clippy、unsafe review、Miri/fuzz when justified、malformed-input/fault-injection |
| NFR-002 | 輸入有界、錯誤明確、資料原子提交、崩潰可恢復 | All core modules、Persistence | boundary/error tests、corruption/interrupted-write/recovery tests |
| NFR-003 | 稀疏計算；不得無證據聲稱性能；延遲和資源可量測 | Graph、Scheduler、Compute Backends | deterministic CPU baseline、throughput/latency/memory benchmarks |
| NFR-004 | 分區／分層、並行或多機能力按實際工作負載驗證 | Graph、Runtime Host、Partitioning | scale benchmark、load balance、cross-partition correctness |
| NFR-005 | Windows/Linux 可建置運行；平台中立資料格式；CPU fallback | Workspace、Persistence、Adapters | clean-clone CI/build/run matrix on Windows and Linux |
| NFR-006 | 契約和 schema 版本化、公共 API 有文件、模組低耦合 | Contracts、Domain、Public API | API docs、schema compatibility、dependency boundary checks |
| NFR-007 | 輸入到輸出路徑、module/generation/state revision 可追蹤 | Observability、Tracing、Control API | trace completeness、audit record consistency、export tests |
| NFR-008 | 固定 seed／排序／資料／環境後結果可重現 | Simulation、Learning、Benchmark Harness | repeat-run state/topology hashes、per-seed reports |
| NFR-009 | 主要能力有穩定契約和至少兩個獨立相容實作 | Contracts、Registry、Adapters | shared conformance suite、implementation swap without caller edits |
| NFR-010 | H0–H2 在 host 不重啟下切換；原子啟用、遷移、drain 和 rollback | Runtime Host、Registry、Migration | live process identity、mixed-generation tests、fault injection、rollback and soak tests |

## 5. 規劃與狀態維護

- 本表的階段編號是目前的規劃映射，不是永久限制。AI 可建立更有效的依賴 DAG，允許互不依賴的工作並行。
- 每項功能在開始時建立 Task Brief 和 Frozen Benchmark Specification；完成後連結實際測試與 commit。
- 若重排導致階段編號變化，保留原需求 ID，更新本表、Roadmap、Gate review 和 ledger。
- 最終總驗收時，所有 FR／FTS／NFR 必須有 ACCEPTED 證據；不得用單一 demo 代替完整驗收。
