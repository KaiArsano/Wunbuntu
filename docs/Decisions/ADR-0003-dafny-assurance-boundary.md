# ADR-0003: Dafny for Selected Contracts and State-Machine Verification

| Field | Value |
|---|---|
| Decision ID | ADR-0003 |
| Status | Proposed |
| Date | 2026-12-30 |
| Decision owner | Project maintainer |

## Context

Wunbuntu includes security-sensitive workflows, especially AI approvals, plugin permissions, memory handling and updates. Some of these can be represented as explicit state machines or mathematical contracts.

## Decision

Use Dafny to model and prove selected Wunbuntu properties. Prioritize approval state transitions, capability scope, plugin lifecycle, memory lifecycle and update-state invariants. Keep executable OS components in Rust/C/C++ and maintain an explicit traceability bridge between each Dafny model and implementation.

Dafny proof success establishes the stated model property under its assumptions. It does not by itself establish that Linux, hardware, upstream software or an implementation conforms to the model. No model-level proof may be described as whole-OS verification.

## Consequences

The project gains precise contracts and machine-checked invariants, with additional maintenance cost for specifications, verifier pinning and model-to-code traceability. Proof scope must remain proportional to stable subsystem contracts.

## Verification / revisit criteria

Proof jobs run in CI using a pinned Dafny toolchain. Independent reviewers inspect the model assumptions, proof obligations and implementation mapping. Revisit the set of target properties as implementation architecture stabilizes.

## References

- https://dafny.org/dafny/
- https://dafny.org/dafny/DafnyRef/DafnyRef
