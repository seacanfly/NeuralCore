# Technology Radar — Non-binding Research References

> **Status: advisory only.** This document is a knowledge index for human and AI exploration. It is not an architecture decision, dependency list, requirement, endorsement, or permission to install or adopt any technology. Nothing here is selected for production merely by being listed.

## 1.1 Candidate status vocabulary

- **Candidate:** a possible option worth knowing about; no evaluation implied.
- **Evaluating:** a bounded experiment has been approved and is in progress.
- **Adopted:** formally selected through an accepted decision/ADR for a defined scope.
- **Rejected:** evaluated and not selected for the stated use case; may be reconsidered with new evidence.
- **Deprecated:** previously adopted but scheduled for replacement/removal.

An entry in this radar is always only a Candidate unless an accepted ADR explicitly changes its status. The radar is deliberately allowed to contain alternatives that may never be used. AI assistants should use it as a source of ideas and comparison questions, not as instructions to add dependencies.

## 1.2 How to use this radar

For every candidate, an AI may explain why it could be relevant, compare alternatives, or propose a bounded experiment. Before production adoption it must provide:

1. a current milestone/task that permits the work;
2. an ADR or accepted decision if architecture/API/dependency changes;
3. official documentation and maintenance/activity review;
4. license and transitive-dependency review;
5. MSRV, platform, security and binary-size impact;
6. a benchmark or correctness experiment against the simplest baseline;
7. a rollback and replacement path.

Do not add crates to `Cargo.toml` merely because this list names them. Prefer the Rust standard library until a measured need justifies a dependency.

## 2. Neural dynamics and neuron models

| Candidate | Why explore it | Caution / possible stage |
|---|---|---|
| Leaky Integrate-and-Fire (LIF) | Simple, deterministic, low-cost reference neuron | Initial baseline in M02; not a claim of biological completeness |
| Izhikevich model | Richer spike patterns at relatively low computational cost | Compare only after baseline; possible later research |
| Adaptive Exponential Integrate-and-Fire (AdEx) | Adds adaptation and richer firing dynamics | Parameter fitting and numerical stability need careful tests |
| Hodgkin–Huxley family | Detailed ion-channel dynamics for selected scientific questions | Likely too costly for the default large-scale core; research-only unless justified |
| Event-driven simulation | Avoids updating inactive neurons at every global time step | Must compare numerical semantics and scheduler complexity |
| Fixed-step simulation | Simpler deterministic reference and easier numerical fixtures | May waste work on inactive units; useful as a correctness baseline |

Useful conceptual reference: [Brian 2 documentation](https://brian2.readthedocs.io/en/stable/), a simulator and modeling reference, not a proposed NeuralCore runtime dependency.

## 3. Synaptic plasticity and learning rules

| Candidate | Possible role | Caution |
|---|---|---|
| Hebbian learning | Local co-activity association | Needs normalization, competition or homeostasis to prevent runaway growth |
| STDP | Timing-dependent synaptic updates | Timing correlation is not semantic truth or causation |
| Reward-modulated STDP / eligibility traces | Delayed feedback and credit assignment | Reward design and stability are difficult |
| Oja's rule | Normalized Hebbian-like representation learning | Validate assumptions and task suitability |
| BCM-like plasticity | Activity-dependent sliding threshold | More parameters and stability analysis required |
| Synaptic scaling / homeostasis | Control mean activity and avoid saturation/silence | May interact with learned representations |
| Replay / offline consolidation | Reinforce old patterns and reduce forgetting | Prevent evaluation leakage and replay imbalance |
| Predictive coding / predictive learning | Use prediction error to shape representations | Define exactly what is predicted and how error is assigned |

No single local plasticity rule should be assumed to produce language understanding, logical reasoning, or reliable factual learning by itself.

## 4. Representation and concept formation

| Candidate | Possible role | Open question |
|---|---|---|
| Sparse Distributed Representations (SDR) | Sparse, robust population-level concept codes | How to learn stable codes and control collisions? |
| Sparse coding / competitive coding | Encourage selective reusable features | Which objective and inhibition rule are suitable? |
| Distributed embeddings | Interface with pretrained or self-trained encoders | Embedding spaces are model/version-specific and may drift |
| Symbolic concept/relation records | Keep explicit predicates, provenance and contradictions | How should symbolic records interact with neural assemblies? |
| Hyperdimensional computing | Compact compositional bindings and associative operations | Compare memory/accuracy trade-offs with simpler vectors |
| Reservoir computing | Reuse dynamic recurrent activity for temporal tasks | Limited internal adaptation may not fit structural growth goals |
| Contrastive/self-supervised objectives | Learn from unlabeled observations | Require careful negative sampling, augmentation and leakage controls |

Explore representations using fixed synthetic tasks first. Do not equate vector similarity with truth.

## 5. Graph layout, memory and identifiers

| Candidate | Possible use | Caution |
|---|---|---|
| CSR / CSC | Compact traversal for mostly stable sparse graphs | Structural updates can be expensive; possible snapshot/compute layout |
| Dynamic adjacency rows / chunked edge blocks | Frequent add/remove of synapses | Fragmentation and cache locality need measurement |
| Structure of Arrays (SoA) | Efficient vectorized traversal of numeric fields | Less convenient when updating individual objects |
| Array of Structures (AoS) | Convenient object-local fields | May load unused fields during propagation |
| Generational IDs / slot maps | Safe node/edge reuse and stale-handle detection | Generation overflow and serialization need explicit policy |
| Event log + periodic snapshot | Auditable learning and recovery | Log compaction, schema evolution and storage budget |
| Memory-mapped / append-only storage | Large state persistence | Crash consistency and platform portability are non-trivial |

Possible graph library for experiments: [petgraph docs](https://docs.rs/petgraph/latest/petgraph/). It is a candidate for prototypes or utility tasks, not a default production choice. Compare it to a purpose-built layout before committing.

## 6. Rust concurrency, performance and correctness tools

| Candidate | What it can help with | When to consider |
|---|---|---|
| Rust stable + Cargo | Core toolchain and reproducible builds | M01 baseline |
| `rustfmt`, Clippy | Consistent formatting and static linting | M01 |
| Rayon | Data-parallel CPU workloads | After profiling identifies independent workloads |
| Crossbeam | Queues, channels and lower-level concurrency primitives | Only when standard channels / simpler ownership are insufficient |
| Loom | Explore possible interleavings in concurrent algorithms | When concurrency invariants exist |
| Miri | Detect certain classes of undefined behavior in unsafe Rust | When unsafe code or low-level abstractions are introduced |
| proptest | Property-based testing with shrinking | Once invariants and generators are defined |
| Criterion.rs | Statistical microbenchmarks and regression comparison | M02+ baseline and optimization work |
| cargo-fuzz / libFuzzer | Parser, deserializer and boundary-input fuzzing | Persistence/input boundaries mature |
| Flamegraph / perf / platform profilers | Find actual hotspots | Before SIMD/GPU redesign |
| SIMD / AVX2 / AVX-512 / portable SIMD | Vectorize suitable numeric kernels | Only after reference implementation and measured bottleneck |
| GPU / WGPU / CUDA | Accelerate suitable workloads | Only after CPU baseline and transfer-cost analysis |

Official/reference sources:
- [The Rust Book: useful development tools](https://doc.rust-lang.org/stable/book/appendix-04-useful-development-tools.html)
- [Criterion.rs guide](https://criterion-rs.github.io/book/)
- [proptest docs](https://docs.rs/proptest/latest/proptest/)
- [Loom docs](https://docs.rs/loom/latest/loom/)
- [Miri overview](https://github.com/rust-lang/miri)
- [Rayon docs](https://docs.rs/rayon/latest/rayon/)
- [Crossbeam docs](https://docs.rs/crossbeam/latest/crossbeam/)

## 7. Model and sensor adapters

| Candidate | Possible role | Non-binding caution |
|---|---|---|
| ONNX Runtime | Run portable exported encoder models | Runtime/provider compatibility and model opset must be tracked |
| Candle | Native Rust tensor/model execution and experimentation | Evaluate model coverage, hardware support and performance per model |
| Burn | Rust deep-learning framework and backend abstraction | Evaluate maturity, backend needs and maintenance before adoption |
| llama.cpp via an adapter/FFI | Local LLM for optional semantic extraction or evaluation | Keep outside neural core; check ABI, build and license details |
| External hosted APIs | Optional text/image/audio encoders | Version, cost, privacy, rate limits and vendor lock-in must stay in adapter layer |
| Custom encoder | Long-term self-developed raw-data representation | Research milestone; do not assume feasible before measured experiments |

The core should consume versioned, typed observations or feature events. It must not depend on any provider's prompt format, SDK objects, token IDs or hidden embedding conventions.

## 8. Storage and provenance options

Potential candidates include SQLite for local metadata/catalogs, append-only event files for learning history, and explicit binary checkpoint formats for large network states. Serialization candidates such as Serde-based formats or schema-oriented formats must be evaluated for versioning, corruption detection, deterministic output, portability, migration and long-term readability. No format is selected in this radar.

Always separate source observations, extracted claims, learned graph state, model checkpoints, benchmark datasets and temporary caches. Keep provenance and licenses.

## 9. Research questions AI assistants may explore

- How can a concept be represented by a distributed assembly without allocating one neuron per token?
- How can semantic relation labels and neural co-activation remain distinct but mutually useful?
- What activity and resource budgets prevent runaway connection growth?
- How can the system merge redundant assemblies while preserving identity and history?
- How can new encoder versions coexist without silently mixing incompatible representation spaces?
- How should reward, prediction error and provenance confidence influence plasticity without making errors self-reinforcing?
- Which replay policy best balances recency, rarity, importance and anti-forgetting?
- Which graph layout wins for the actual ratio of propagation reads to structural writes?
- Which workloads benefit from CPU SIMD, parallelism or GPU, after transfer and synchronization costs?

## 10. Adoption rule

This radar is deliberately open-ended. Any AI may add a candidate with a dated note and sources, but it may not silently convert a candidate into a dependency or design requirement. Adoption requires a scoped task, evidence, license/security checks, and an accepted ADR where appropriate. Routine dependency and technology choices are delegated to the AI Technical Lead under GOV-AUTONOMY-001; Owner approval is needed only when adoption touches an explicitly reserved matter such as billing, secrets, licensing/legal commitments, privacy or external deployment.
