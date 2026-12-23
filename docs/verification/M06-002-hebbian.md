# M06-002 Hebbian Association — Owner Verification Guide

> Status: PLANNING DRAFT. This feature is not implemented. The commands below become usable only after the implementation PR is merged to main. Do not treat this guide as evidence that Hebbian learning currently exists.

## 1. What this feature is intended to do

The proposed binary Oja-style rule updates incoming excitatory synapses when the postsynaptic neuron spikes: a co-active presynaptic input strengthens toward the maximum, while an inactive input to that active target weakens. A source-only spike does not update the edge. It is deliberately separate from M06-001 STDP, which uses the relative timing of pre/post spikes.

The rule does not establish semantic similarity, truth or causality. It only changes a numeric synaptic weight according to an explicit activity rule.

## 2. Current status and prerequisites

- Repository: https://github.com/seacanfly/NeuralCore
- Current planning branch: plan/M06-002-hebbian-association
- Baseline main commit: 327d6e275e76b714b71babdeb57d242da101ca01
- Current implementation availability: NOT IMPLEMENTED.
- Planning Gate: NOT ACCEPTED.
- Required baseline: M03 and M05 accepted; M06-001 merged.
- Supported CI platforms intended: Ubuntu 24.04 and Windows 2025.

No production source changes are permitted until the Planning Gate is ACCEPTED.

## 3. What the eventual tests will verify

The implementation test suite is planned to verify:
1. Same-step source/target co-activity strengthens only the eligible directed excitatory synapse.
2. Source-only, unrelated and empty activity do not change weights; target-only activity weakens incoming excitatory weights by the frozen Oja normalization term.
3. Repeated co-activity follows the frozen numeric reference and saturates within configured bounds.
4. Incoming Oja-style postsynaptic normalization follows the accepted per-edge recurrence and has deterministic, explicit competitive effects.
5. Invalid configuration, stale IDs, duplicate spikes, wrong steps and numeric overflow fail without partial graph mutation.
6. Synapse topology, IDs, endpoints, polarity and delay remain unchanged.
7. Disabled mode does not learn or retain latent activity.
8. Fixed input replay is deterministic.
9. Hebbian-only, STDP-only and no-learning controls distinguish the independent rule effects.
10. A fixed-seed long run remains finite and bounded.

## 4. Planned local verification commands

After implementation has been merged and the required Rust toolchain is installed:

### Windows PowerShell

```powershell
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git switch main
git pull --ff-only
rustc --version
cargo --version
cargo fmt --all -- --check
cargo test --test hebbian
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo bench --bench hebbian_baseline --locked
```

### Ubuntu 24.04

```bash
git clone https://github.com/seacanfly/NeuralCore.git
cd NeuralCore
git switch main
git pull --ff-only
rustc --version
cargo --version
cargo fmt --all -- --check
cargo test --test hebbian
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo bench --bench hebbian_baseline --locked
```

These commands are planned; the test target and benchmark do not exist yet. The exact Rust toolchain version and any additional all-features checks will be synchronized with the repository's pinned toolchain and CI workflow before the guide is marked executable.

## 5. Expected result after implementation

- Every frozen HB vector passes.
- Workspace tests, formatting and Clippy pass.
- Benchmark fixture hashes and deterministic replay digests match the accepted reference.
- No graph topology, synapse ID, endpoint, polarity or delay changes.
- Exact-head Rust and Documentation CI pass on Ubuntu and Windows.
- Implementation Verifier and Implementation Gate are ACCEPTED.

A CI pass alone does not mean the feature is accepted.

## 6. If a test fails

Do not edit reference vectors or reduce tolerances to make the test pass. Capture:
- exact main commit SHA and branch;
- full command and exit code;
- complete test output;
- OS, architecture, rustc and cargo versions;
- benchmark fixture ID and input/final-state hashes, if applicable.

The AI implementation workflow will classify the failure, preserve the evidence, correct the implementation or propose a versioned specification change, and rerun the complete relevant regression suite.
