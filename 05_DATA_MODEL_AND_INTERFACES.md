# 資料模型、事件格式與插件接口

> 本文件定義架構契約，不是最終 Rust 程式碼。具體型別可依實作調整，但不得破壞語義和版本相容要求。

## 1. 通用 ID 與版本規則

- 所有持久資料使用穩定 ID，不使用記憶體地址作 ID。
- 可回收的神經元 slot 使用 generation counter，避免舊 handle 指向新實體。
- 事件有唯一 `event_id`、`schema_version`、時間戳和來源。
- encoder 輸出必須含 `representation_space_id` 和版本。
- 神經快照含 neuron model、learning rule 和參數版本。

## 2. 核心資料概念

### 2.1 Neuron

概念欄位：

- `id: NeuronId`
- `model_kind: ModelKind`
- `membrane_state: f32` 或模型專屬狀態
- `threshold: f32`
- `resting_state: f32`
- `reset_state: f32`
- `refractory_until: SimTime`
- `activity_trace: f32`
- `homeostatic_state: ...`
- `region_id: RegionId`
- `flags: NeuronFlags`

不要把所有模型的內部狀態強行塞入同一個固定欄位；應允許模型專屬狀態以版本化 payload 或策略型儲存。

### 2.2 Synapse

概念欄位：

- `id: SynapseId`
- `source: NeuronId`
- `target: NeuronId`
- `weight_na: f64` — M03 使用有限、非負的 nA 電流幅值；零值允許
- `polarity: Excitatory | Inhibitory` — 獨立表示符號，送達時分別轉為正／負 current contribution
- `delay_steps: NonZeroU32` — M03 使用正整數 simulation step，不使用浮點毫秒作事件佇列排序
- `pre_trace / post_trace / eligibility_trace` — M06/M07 學習階段才引入，不屬於 M03
- `last_update: SimTime`、`created_at / age`、`usage_trace / importance_score` — 依後續學習／可塑性任務引入
- `flags`

M03 的唯一規範語義見 ADR-015：每個有序 `(source, target)` pair 最多一條邊；反向邊獨立；self-edge 允許；polarity 與非負 weight 分離；delay 使用正整數 step。更改這些語義必須更新 ADR-015、M03 task brief 和 frozen reference vectors。

### 2.3 Neural Assembly

- `assembly_id`
- `member_neuron_ids` 或可重建的 membership rule
- `concept_bindings`（可為多對多）
- `region_id`
- `stability / usage / last_active`
- `version`

Assembly 是可重組的活動群組，不應假設永遠固定或互斥。

### 2.4 Observation

- `observation_id`
- `modality`
- `payload_ref` 或小型 payload
- `content_hash`
- `timestamp`
- `context_ref`
- `source_ref`
- `encoder_id / encoder_version`
- `representation_space_id`
- `features / encoded_events`
- `labels / feedback_ref`（可選）

### 2.5 Concept 與 Claim

**Concept：**

- `concept_id`
- `canonical_label`（可選）
- `aliases`
- `representation_refs`
- `assembly_refs`
- `context_scope`
- `status`

**Claim：**

- `claim_id`
- `subject_id`
- `predicate_id`
- `object_id` 或 literal value
- `context`
- `valid_time`（可選）
- `epistemic_status`
- `confidence` + `confidence_method`
- `source_refs`
- `supporting / contradicting evidence refs`

Claim 是可追溯主張，不是神經突觸。不能把 claim confidence 直接等同 synapse weight。

### 2.6 Episode

- `episode_id`
- 一組 observation、activation、prediction、feedback 和 learning events
- 時間順序
- 任務上下文
- outcome / reward（可選）
- provenance refs

## 3. 插件接口草案

以下是概念性 Rust trait 示意；正式實作時可調整 async、錯誤型別和 payload，但要保持接口方向。

```rust
pub trait EncoderAdapter: Send + Sync {
    fn descriptor(&self) -> EncoderDescriptor;

    fn encode(
        &self,
        input: &RawObservation,
        options: &EncodeOptions,
    ) -> Result<EncodedObservation, AdapterError>;
}

pub trait ConceptProposalAdapter: Send + Sync {
    fn propose(
        &self,
        observation: &EncodedObservation,
        context: &KnowledgeContext,
    ) -> Result<Vec<ConceptProposal>, AdapterError>;
}

pub trait VerifierAdapter: Send + Sync {
    fn evaluate(
        &self,
        claim: &ClaimCandidate,
        evidence: &[EvidenceRef],
    ) -> Result<VerificationAssessment, AdapterError>;
}

pub trait AlignmentAdapter: Send + Sync {
    fn align(
        &self,
        source: &Representation,
        target_space: &RepresentationSpace,
    ) -> Result<Representation, AdapterError>;
}
```

接口重點：

- core 只依賴 trait 和標準資料型別，不依賴特定供應商 SDK。
- adapter 必須宣告能力、版本、表示空間、輸入限制和資源限制。
- adapter 錯誤要分類（timeout、invalid input、unavailable、model error、incompatible space），不能吞掉錯誤。
- 外部模型輸出都視為候選資料；不得越過驗證層直接永久修改知識或神經圖。
- 為避免供應商耦合，adapter 的配置由使用者／部署環境提供，不寫入核心模組。

## 4. 核心服務接口草案

```rust
pub trait NeuralEngine {
    fn submit_observation(
        &mut self,
        observation: EncodedObservation,
    ) -> Result<LearningEpisodeId, EngineError>;

    fn advance(&mut self, budget: SimulationBudget)
        -> Result<SimulationReport, EngineError>;

    fn recall(&self, query: RecallQuery)
        -> Result<RecallResult, EngineError>;

    fn apply_feedback(&mut self, feedback: LearningFeedback)
        -> Result<FeedbackReport, EngineError>;

    fn snapshot(&self, destination: &SnapshotTarget)
        -> Result<SnapshotReport, EngineError>;
}
```

正式 API 可拆成較小 trait，這裡只展示服務責任。核心計算接口不應直接接收任意 prompt 或供應商專有對象。

## 5. 表示空間契約

每個 feature vector 必須聲明：

- 維度；
- 數值型別與範圍；
- 是否已正規化；
- 距離／相似度慣例；
- encoder ID 和版本；
- 其語義是否有穩定定義；
- 與其他 space 是否已對齊。

兩個不同 encoder 產生的向量，即使維度相同，也不能假設在同一空間。更換模型後可採：

1. 保留舊 space，讓舊記憶繼續可讀；
2. 將新觀察放入新 space；
3. 使用配對樣本訓練 alignment；
4. 通過相似度、檢索和回憶測試後，才逐步合併或遷移。

## 6. 外部進程協議

初期優先採同程序 trait 實作；如需跨語言或跨程序，可定義版本化 JSONL／MessagePack／Protocol Buffers 等通訊方式。不得把任何一種序列化方案寫成永久不可更改的核心假設。

跨程序請求至少包含：

- protocol version；
- request ID；
- operation；
- payload schema version；
- deadline／timeout；
- payload size limit；
- result 或標準錯誤。

## 7. FFI 與語言綁定

Rust C ABI 可作未來互通方案，但不應在最初版本阻礙內部 API 演進。若提供 FFI：

- 使用不透明 handle；
- 明確誰負責分配與釋放；
- 不跨 ABI 傳遞 Rust String、Vec 或 trait object；
- 每個函式回傳明確錯誤碼；
- 版本化 API；
- 對所有 unsafe 邊界進行測試。

Python／C++／Godot 等綁定只屬外層接口，不得成為神經核心的必要依賴。


## 8. Versioned module contract and manifest

Every runtime-replaceable implementation must publish a manifest with stable module ID, implementation version, provided/required capabilities, contract IDs and supported versions, config schema version, state/snapshot schema versions, representation-space IDs where relevant, runtime/platform requirements, resource limits, trust/isolation mode and determinism/replay properties.

Do not collapse all version fields into one generic version. Keep independently versioned:
- module implementation;
- capability/API contract;
- configuration schema;
- persistent-state schema;
- event schema;
- representation space and encoder provenance;
- active runtime generation.

At runtime, the host negotiates capabilities and rejects an unsupported required capability or unknown incompatible major version. Optional fields/capabilities may be ignored only when the contract explicitly defines that behavior.

## 9. Stable IDs, data revisions and generation handles

- Every logical network, dataset, knowledge collection, memory snapshot and persisted state has a stable logical ID and immutable revision.
- Active datasets/snapshots are selected through a catalog or manifest reference; do not mutate the active revision while readers are using it.
- Each active module instance has a monotonically increasing `generation_id`. Calls and queued events are pinned to a generation or use an explicit idempotent handoff.
- Recycled runtime slots and domain entity handles use generation-safe IDs. Never use memory addresses as durable identity.
- Representation vectors declare `representation_space_id`, encoder ID/version, dimensions, dtype, normalization and relevant semantics. Equal dimensions do not imply compatibility.
- A state migration records source and target schema/version, source and target revision, migration implementation/version, checksum (where applicable), result and rollback reference.

## 10. Runtime lifecycle contract

The host exposes a versioned lifecycle equivalent to:
`discover → verify → prepare → import/migrate → validate → shadow/canary → activate → drain → finalize`, with rollback at every pre-finalization failure point.

Preparation and validation must not mutate the active instance's durable state. Activation is atomic: each operation observes a complete old or new generation, never an incompatible mixture. Old generations remain alive until requests, callbacks and queued work have safely drained. An operation ID makes retries idempotent.

Stateful modules must declare whether state is compatible, migratable, explicitly reinitializable or not replaceable live. Reinitialization is not allowed to silently erase learned knowledge, memories or user data. Migrations operate on immutable/recoverable source revisions and are validated before the active pointer changes.

Detailed conformance, compatibility, process isolation, rollback and H0–H3 acceptance requirements are normative in `21_MODULARITY_AND_RUNTIME_RECONFIGURATION.md`.

## 11. Rust plugin boundary

Rust trait objects and compiler-layout-dependent Rust types are suitable for internal host interfaces compiled with the host, but they are not a stable ABI for independently compiled dynamic plugins. External extensions should use a sandboxed WASM/WASI-style runtime or an isolated worker with a versioned message protocol. A stable C ABI with opaque handles is an exception requiring demonstrated need, explicit ownership/error/threading rules and independent safety testing. No Rust `String`, `Vec`, reference or trait object crosses such a foreign ABI boundary.
