# Isolated experiments

This directory is reserved for explicitly approved research spikes and disposable prototypes.

Rules:

- Do not create a prototype merely because an AI thinks a future feature might be useful. Tie every experiment to a current milestone or an owner-approved research task.
- Each experiment must have a short brief: question, hypothesis, baseline, input/data provenance, metric, resource budget, stop condition, and result.
- Experiments must not be imported by production crates and must not silently become the architecture.
- Promote code only through a normal milestone task, tests, review, and accepted ADR where the architecture changes.
- Do not store private datasets, secrets, large checkpoints, or generated personal data here.
