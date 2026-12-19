# Modular Architecture and Runtime Hot-Swap Standard

> Status: **Normative architecture requirement**
> Applies to: every NeuralCore subsystem, implementation milestone, AI agent and contributor.
> Scope: architecture contract only; concrete runtime implementation is delivered incrementally by its assigned milestones.

## 1. Objective

NeuralCore must be built so that a capability can be replaced by another implementation without rewriting its callers or unrelated source code. Where compatibility and state-safety permit, the replacement must happen while the NeuralCore host process remains running.

This requirement applies to more than external AI models. It includes neural-network instances and neuron models, graph and compute backends, activation and learning algorithms, encoders, datasets, memory and retrieval engines, persistence backends, schedulers, evaluation strategies, input/output adapters and observability components.

The design target is **replaceability by contract, runtime composability and reversible activation**. It is not a requirement to make every line of code a dynamically loaded plugin. Stable boundaries and safe lifecycle control take priority over plugin quantity.

## 2. Normative principles

1. **Depend on capabilities, not concrete implementations.** A module may call another module only through a documented contract/port or versioned event protocol. It must not reach into another module's private data structures.
2. **Keep the domain core vendor-neutral.** No supplier SDK, cloud account, model-specific request object, database client or UI framework may become a required dependency of the neural domain core.
3. **Separate control plane from data plane.** The control plane discovers, configures, validates, activates, observes and retires modules. The data plane performs high-volume neural simulation, graph traversal, learning and retrieval. Hot-swap indirection must not impose unmeasured per-neuron/per-synapse overhead.
4. **Separate algorithms from learned state.** An implementation of an algorithm is not the owner of the only copy of the network's durable state. State must be exportable, versioned and migratable through explicit contracts.
5. **Version independently.** Module implementation version, interface/API version, configuration schema, persistent-state schema, event schema and representation-space identity are distinct fields.
6. **Keep old versions until the replacement is proven.** No active data, model or plugin is overwritten in-place as the first step of a replacement.
7. **Fail closed, roll back safely.** Incompatible, unhealthy, untrusted or partially migrated candidates never become active.
8. **Preserve provenance and reproducibility.** Every activation, migration, dataset switch and rollback produces an audit record containing component identity, version, generation, state/data revision and outcome.
9. **Avoid premature micro-crates.** Logical boundaries are mandatory from the beginning; separate Cargo crates or processes are introduced when they provide real compatibility, build, security, scaling or ownership value.
10. **No false zero-downtime promise.** A compatible component can usually be switched without restarting the host. An incompatible host executable, runtime ABI, operating-system dependency or process-wide allocator/kernel change may require a controlled process restart or rolling replacement.

## 3. Target architecture

The architecture is organized into six cooperating areas:

### 3.1 Stable contracts and domain types

Owns stable identifiers, units, event envelopes, errors, capability descriptors and public data-transfer structures. Contracts describe *what* a capability does, not its internal data layout or vendor-specific details.

Examples include:
- `NeuronModel`, `GraphBackend`, `ActivationPolicy`, `PlasticityRule`;
- `Encoder`, `RepresentationAligner`, `ConceptResolver`;
- `DatasetSource`, `Retriever`, `MemoryStore`, `SnapshotStore`;
- `Scheduler`, `Evaluator`, `InputAdapter`, `OutputAdapter`.

Interfaces at a runtime replacement boundary must be versioned and suitable for runtime dispatch. Rust trait objects, function tables or equivalent dispatch may be used inside the host. High-throughput internal kernels may use static dispatch when the selected implementation is fixed for an execution batch; the runtime must still be able to select another implementation at a safe boundary.

### 3.2 Domain engines

Contains the neural simulation, graph, plasticity, activation, knowledge, memory and prediction domain logic. Each bounded context owns its invariants and private state. Cross-context operations use contracts, commands, queries or versioned events.

### 3.3 Runtime host and module registry

The host is the long-lived coordinator. It owns:
- module discovery and registry;
- configuration and capability negotiation;
- dependency graph and activation ordering;
- module lifecycle and generation tracking;
- routing of commands, queries and events;
- health checks, metrics, audit records and rollback;
- resource budgets, timeouts and isolation policies.

A module manifest must declare at least:
- stable module ID and implementation version;
- interface contract IDs and supported versions;
- provided and required capabilities;
- configuration schema version;
- state/snapshot schema versions and migration support;
- representation-space IDs where applicable;
- platform/architecture and runtime requirements;
- resource limits, trust level and isolation mode;
- deterministic/replay properties where relevant.

The registry must reject duplicate active identities, missing dependencies, incompatible versions, unsupported capabilities and untrusted artifacts.

### 3.4 Adapters and integration modules

External AI providers, files, databases, devices, network services and user interfaces live behind adapters. They may fail, be disconnected or be replaced without making the domain core depend on them.

Adapter failure must return a typed error or trigger a documented fallback. It must never silently corrupt neural state or convert unverified model output into durable knowledge.

### 3.5 Versioned state and data plane

Durable network state, learned weights, memories, event histories and datasets have stable IDs and independent revisions. Engines may hold optimized runtime representations, but those representations must be reconstructible from a validated snapshot or event/state contract.

The same logical data may be consumed by multiple compatible engine implementations during validation. A plugin must not make its private in-memory object graph the only recoverable source of truth.

### 3.6 Observability and control API

A supported control API/CLI must eventually be able to inspect the active implementation and revision of each capability, list compatible alternatives, stage a candidate, validate it, activate it, roll it back, and inspect the audit trail. These operations are control-plane actions and must not require direct edits to source code.

## 4. Module boundary rules

Every independently replaceable capability must satisfy all of the following:

- A documented contract with request/input, response/output, error and lifecycle semantics.
- No caller dependence on private implementation types, memory addresses, internal collection layout or vendor-specific objects.
- Stable logical IDs; reusable slots include generation counters.
- Explicit ownership and concurrency rules for mutable state.
- Bounded input sizes, execution budgets, timeouts and resource consumption.
- Versioned configuration and persistent-state formats.
- A conformance test suite that every implementation must pass.
- A reference implementation or golden test vectors for behavior that must remain equivalent.
- A health/readiness probe and a deterministic shutdown/drain path.
- An explicit policy for state export/import, migration, or declaring the module stateless.

A module may expose optional capabilities, but callers must negotiate them rather than assume their presence. Unknown optional fields may be ignored only where the schema says that is safe; unknown required fields or semantics must be rejected.

## 5. Runtime replacement lifecycle

A replacement is a transaction, not a pointer assignment. The normative lifecycle is:

1. **Discover** — locate a candidate artifact or built-in implementation and read its manifest.
2. **Verify** — validate identity, integrity/trust policy, interface versions, required capabilities, resource limits and configuration.
3. **Prepare** — instantiate the candidate in an isolated, inactive generation; do not route production work to it yet.
4. **Import or migrate state** — load a compatible snapshot, run a declared migration, or explicitly initialize a stateless candidate. Preserve the old state and old implementation.
5. **Validate** — run schema checks, invariants, health checks, conformance vectors and resource checks.
6. **Shadow/canary** — where deterministic or safe, replay mirrored inputs or a controlled traffic sample and compare outputs, state deltas, latency and error rates. Shadow mode must not commit duplicate learning side effects.
7. **Activate atomically** — publish the candidate as the active generation through a synchronized routing/configuration switch. A request or simulation batch must observe one complete generation, never a mixture of incompatible generations.
8. **Drain** — allow in-flight work pinned to the previous generation to finish, or cancel/replay it under an idempotent protocol. Do not unload code or release state while it is still referenced.
9. **Finalize** — record the activation, retain the previous generation and rollback checkpoint for the defined recovery window, then retire it only when safe.
10. **Rollback** — on failed validation, unhealthy behavior or a defined regression trigger, atomically restore the previous route/generation and restore or reconcile state according to the module's rollback policy.

The lifecycle must be observable and idempotent. Repeating an activation request with the same operation ID must not apply a migration twice. A failed candidate must never partially replace the active implementation.

### 5.1 Concurrency and generation safety

Every active module instance has a monotonically increasing generation ID. Calls and queued events are pinned to the generation that accepted them, unless an explicitly documented handoff protocol says otherwise. Generation-aware handles prevent stale references from accidentally invoking a replacement instance.

Use safe synchronization/RCU-style publication, reference counting, epoch-based draining or an equivalent proven mechanism. Never free an implementation while a worker, callback, queued event or foreign function pointer can still reach it.

### 5.2 State migration requirements

Stateful replacement must declare one of:
- **State-compatible:** the candidate can read the existing state schema without transformation.
- **Migratable:** a versioned, deterministic migration transforms an immutable source snapshot into a new revision.
- **Reinitializable:** state loss/reset is explicitly acceptable for that capability and is not silently applied to learned knowledge or user data.
- **Not replaceable live:** the change requires a maintenance window or process-level transition.

Migration must be bounded, observable, checksum-validated where applicable, restartable or safely abortable, and tested against old-version fixtures. The source revision remains recoverable until the candidate passes post-migration validation and the rollback window expires.

## 6. Replacement semantics by capability

| Capability | Required replacement behavior | Special compatibility concern |
|---|---|---|
| Neural-network instance/topology | Load or construct a second versioned network instance, validate it, then atomically switch active-network routing; keep the previous instance for rollback | Neuron/synapse IDs, topology references, model-state schema and in-flight simulation time |
| Neuron model | Select another registered model implementation at a safe simulation barrier; migrate per-neuron state or map through an explicit adapter | Different models may have different state dimensions, units, time constants and reset semantics |
| Graph storage/compute backend | Build a candidate backend from the same logical graph revision; verify graph equivalence and traversal results before switching | Ordering, edge identity, deterministic event ordering and sparse layout |
| Activation algorithm | Swap strategy at a batch/step boundary without changing callers | Budget semantics, tie-breaking and output ranking contract |
| Plasticity/learning algorithm | Stage a new rule or rule-set, import traces/parameters or initialize according to a declared policy, then activate at a learning barrier | Eligibility traces, units, update order, weights, stability and replay determinism |
| Encoder/model | Route new observations to the new adapter; preserve encoder/version and representation-space identity | Equal vector dimensions do not imply compatible representation spaces; alignment or re-encoding may be required |
| Dataset/source | Publish an immutable dataset revision and atomically switch the active dataset reference; allow readers to finish against the pinned old revision | Schema, labels, provenance, split identity, content hash and streaming cursor |
| Knowledge/memory/retrieval | Replace the query/index engine over the same versioned records; rebuild indexes in the background and atomically publish them | Record IDs, provenance, ranking semantics and recall regressions |
| Persistence backend | Stage copy or replication, verify checksums and read/write consistency, then cut over; retain source backend until verified | Transaction semantics, durability, ordering, snapshot compatibility and recovery |
| Scheduler/worker pool | Start new workers, route new work, drain old workers | In-flight jobs, deadlines, idempotency and event ordering |
| Evaluation/policy/observability | Switch versioned policy or reporter at a safe boundary | Metric definition and historical comparability |

A user must be able to select a different compatible implementation by configuration or control API. Replacing an implementation must not require changing unrelated callers or editing the neural core.

## 7. Data and network replacement

### 7.1 Immutable data revisions

A dataset, knowledge collection, memory snapshot or network topology is identified by a stable logical ID plus immutable revision. New data is staged as a new revision. The active revision is a pointer/manifest, not a file that is overwritten while readers are using it.

For a normal dataset change:
1. register the new revision and verify checksum/schema/provenance;
2. validate its required indexes, labels and representation-space compatibility;
3. warm caches or build indexes in the background;
4. atomically update the active revision for new requests;
5. let existing readers finish on their pinned revision;
6. keep the prior revision available for rollback and reproducibility.

For streaming inputs, checkpoint offsets and idempotency keys prevent loss or duplicate learning during cutover.

### 7.2 Replacing a neural network

A network replacement is an instance/topology revision switch, not an in-place destruction of the active graph. The candidate may be a newly initialized network, a restored checkpoint, a forked network or a migrated topology. It must pass invariant, recall/regression, resource and persistence tests before activation. Existing sessions either finish against the old generation or migrate using a declared state-transfer protocol.

### 7.3 Representation spaces

Every representation has a stable `representation_space_id` and version, plus dimension, dtype, normalization, modality/meaning and encoder provenance. A new encoder creates a new space unless a conformance proof establishes exact compatibility. Alignment, dual-space search or background re-encoding is required before old and new vectors can be mixed. The system must retain the original raw-data reference and old representation metadata while migration is incomplete.

## 8. Rust plugin and execution safety

Rust's native language ABI is not a stable cross-version plugin contract. Therefore:

- Do not load independently compiled Rust dynamic libraries and exchange Rust trait objects, `String`, `Vec`, references, enums or other compiler-layout-dependent types across an assumed stable ABI.
- Built-in strategies compiled into the host may be selected and hot-swapped as runtime instances behind internal contracts, without unloading machine code.
- For third-party or independently built extensions, prefer a sandboxed WASM/WASI-style module or an isolated worker process communicating through a versioned protocol. Choose the concrete runtime only after M01+ benchmarking and security review.
- A stable C ABI with opaque handles may be considered only for a demonstrated performance/interoperability need. It must prohibit Rust-owned layout types across the boundary and define allocator ownership, error codes, threading, cancellation, version negotiation and unload safety.
- Untrusted or remote adapters must not receive unrestricted filesystem, process, network or host-memory access. Grant least-privilege capabilities and explicit resource budgets.
- Plugin crashes, panics, timeouts or protocol violations must be contained and must not corrupt the active host or durable core state.

The hot data path must be benchmarked. A replaceability abstraction that materially harms per-neuron/per-synapse throughput must be redesigned so dispatch happens at module/batch boundaries, not on every inner-loop operation without evidence.

## 9. Configuration and capability discovery

Configuration is versioned and validated as a whole before activation. A configuration change follows:
- parse into a candidate revision;
- validate schema, dependencies, ranges and resource budgets;
- resolve module and capability versions;
- compute the affected dependency subgraph;
- prepare and health-check affected modules;
- atomically publish the new configuration generation;
- retain the previous generation for rollback.

Avoid scattered environment-variable reads, hard-coded provider names, global mutable singletons and hidden fallback behavior. Defaults are documented. Secrets are referenced through a secret provider and never embedded in manifests, logs or persisted ordinary configuration.

## 10. Compatibility and versioning

Versions are independent:
- `module_version`: implementation release;
- `contract_version`: runtime API/capability contract;
- `config_schema_version`: configuration representation;
- `state_schema_version`: durable module state;
- `event_schema_version`: event payload;
- `representation_space_id/version`: feature meaning and coordinate system;
- `generation_id`: currently active runtime instance.

A minor/patch implementation update may be activated live only if it satisfies the same contract and state compatibility rules. A breaking contract change requires a new major contract version and an explicit compatibility bridge or migration window. Unknown major versions are rejected. A successful compile is not evidence of semantic compatibility.

## 11. Hot-swap availability levels

Classify changes before implementation and report the actual level:

| Level | Meaning | Expected process behavior |
|---|---|---|
| H0 — Configuration/routing | Change parameters, provider route or active immutable data revision within a compatible contract | No process restart; atomic configuration/revision switch |
| H1 — Stateless/compatible module | Replace a stateless or state-compatible strategy/adapter | No host-process restart; prepare, activate and drain |
| H2 — Stateful migration | Replace a module requiring state/schema/index migration | No host-process restart is the target; prepare/migrate in background, bounded cutover, rollback retained |
| H3 — Host/runtime incompatibility | Replace executable, runtime ABI, process-wide allocator/kernel or an incompatible host dependency | Controlled restart or rolling process replacement may be required; do not label it H0–H2 |

The project should maximize H0–H2 coverage. H3 is an explicit engineering boundary, not a design failure.

## 12. Required verification

Every replaceable module must provide:
- contract conformance tests shared by all implementations;
- compatibility tests for supported contract and state-schema versions;
- state export/import and migration fixtures where stateful;
- lifecycle tests for prepare, failed prepare, activation, drain, disposal and rollback;
- concurrency tests proving a request/batch never observes a mixed generation;
- fault-injection tests for crash, timeout, corrupt artifact, invalid manifest and partial migration;
- data integrity tests proving the previous active revision remains recoverable;
- deterministic replay tests where deterministic behavior is promised;
- performance measurements for call overhead, cutover latency, peak memory and resource overlap;
- security tests for module trust, capability restrictions and resource limits.

At the system level, tests must repeatedly switch implementations while normal workloads continue. They must check:
1. no corrupted or partially committed state;
2. no lost or duplicated accepted events;
3. no request routed to an unloaded generation;
4. no unbounded memory growth from retained generations;
5. correct rollback after injected failures;
6. recall/learning/prediction quality does not regress beyond the frozen tolerance;
7. exact audit history for every switch.

Numeric latency, throughput, downtime, memory and quality thresholds must be frozen in the relevant milestone benchmark before implementation/testing. Do not invent a universal threshold before the baseline workload and hardware are known.

## 13. Implementation sequencing

This is a cross-cutting requirement, not permission to skip milestones.

- **M00:** freeze this architecture standard and its links. No runtime implementation.
- **M01:** create the Rust workspace and clean logical crate/module boundaries. Build the minimal API/CLI only; no plugin loader or neural behavior.
- **M02–M07:** design neuron, graph, activation and learning contracts so multiple implementations can be conformance-tested; implement only each milestone's assigned behavior.
- **M05:** establish versioned snapshots, stable state IDs and migration foundation before stateful replacement is relied upon.
- **M08–M12:** apply the same contracts to encoders, datasets, knowledge, memory, retrieval, prediction and replay.
- **M13:** integrate the first end-to-end learning core and verify compatible runtime strategy/configuration switching.
- **M14–M17:** extend external/multimodal plugins, self-supervised components, scale-out workers and controlled autonomous reconfiguration.

The AI Technical Lead may refine crate boundaries and select concrete dispatch/runtime technology within the approved goal, using ADRs and benchmarks. It must not implement later-milestone features early.

## 14. Definition of done for a replaceable capability

A capability is **replaceable** only when:
- at least two independent implementations or configurations satisfy the same contract;
- callers do not need implementation-specific source changes;
- registry/configuration can select the implementation;
- compatibility and failure behavior are documented;
- the shared conformance suite passes for each implementation.

A capability is **hot-swappable** only when, in addition:
- the candidate can be prepared and validated while the old generation remains active;
- activation is atomic and generation-safe;
- in-flight work is drained or safely replayed;
- state/data migration is validated and recoverable;
- injected activation failures roll back without corrupting active state;
- the host process remains running (H0–H2);
- measured service interruption and overhead satisfy pre-frozen milestone thresholds.

A module with only a trait definition, a configuration switch that requires restart, or a second implementation that has not passed conformance tests must not be described as hot-swappable.

## 15. Authority and related specifications

This document is the binding cross-cutting modularity/hot-swap standard. Read it together with:
- `03_SYSTEM_ARCHITECTURE.md` — subsystem responsibilities and dependencies;
- `05_DATA_MODEL_AND_INTERFACES.md` — domain data, event and API contracts;
- `09_ARCHITECTURE_DECISIONS.md` — accepted architecture decisions;
- `12_FINAL_TARGET_STATE.md` — final system acceptance;
- `19_MILESTONE_EXECUTION_SPEC.md` — stage boundaries and gate requirements;
- `20_EVALUATION_AND_GATE_POLICY.md` — frozen tests, metrics and evidence;
- `AGENTS.md` and `13_DEVELOPMENT_WORKFLOW.md` — contributor/AI rules.

When a lower-level document or implementation conflicts with this standard, stop and reconcile the contract through a versioned ADR/change proposal before proceeding.
