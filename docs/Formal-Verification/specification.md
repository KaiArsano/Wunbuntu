# Dafny Formal Verification Specification

| Field | Value |
|---|---|
| Document ID | WUN-FORMAL-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Formal methods and subsystem owners |
| Approver | Project maintainer |
| Scope | Dafny models, proofs and traceability to Wunbuntu requirements |
| Updated | 2026-12-30 |

## 1. Purpose

Formalize system properties that can be stated as mathematical contracts and prove them with Dafny where the model and implementation boundary make the result meaningful.

## 2. Scope

Dafny is an assurance tool for selected Wunbuntu-owned logic. It is not a replacement for the Linux kernel, C/C++ toolchain, hardware testing or full-system validation. The first targets are finite-state policies, request/approval workflows, capability authorization, data lifecycle rules, update state machines and bounded resource/accounting models.

## 3. Definitions

| Term | Definition |
|---|---|
| Model | Mathematical abstraction of a system component |
| Invariant | Property that must hold in every reachable state |
| Precondition | Condition required before an operation |
| Postcondition | Property guaranteed after an operation |
| Refinement | Argument that a concrete implementation correctly realizes an abstract model |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-FORMAL-001 | Each proof MUST name the requirement and model boundary it supports. | Must | Traceability matrix |
| WUN-FORMAL-002 | State-changing methods MUST specify preconditions, postconditions and relevant invariants. | Must | Dafny verifier |
| WUN-FORMAL-003 | Proof claims MUST distinguish abstract-model correctness from executable implementation correctness. | Must | Review |
| WUN-FORMAL-004 | Dafny toolchain versions and verification commands MUST be pinned. | Must | Reproducible CI job |
| WUN-FORMAL-005 | Unproved assumptions and external trust boundaries MUST be listed explicitly. | Must | Proof audit |
| WUN-FORMAL-006 | No proof may be reported as complete when it relies on untracked assumptions or disabled verification. | Must | Review and CI |

## 5. Design, process and implementation

### 5.1 Initial proof candidates

1. Approval state machine: request, preview, user approval, expiration, consumption, cancellation and denial.
2. Capability policy: a tool call can access only the resources and operations named in its granted capability.
3. Plugin lifecycle: install, review, enable, revoke and uninstall preserve authorization invariants.
4. Memory lifecycle: scope separation, retention, deletion and prevention of reintroduction through controlled indexes.
5. Update state machine: staged, verified, applied, failed and recovered transitions preserve declared system-state invariants.
6. Storage metadata models: atomic update and ownership/permission invariants at an abstract level.

### 5.2 Properties outside initial proof claims

Dafny proofs do not establish correctness of physical devices, Linux kernel internals, GPU drivers, cryptographic algorithm implementations, network infrastructure, external model behaviour or arbitrary upstream applications. These require other assurance methods.

### 5.3 Relation to Rust and C/C++

Wunbuntu-owned runtime code is written primarily in Rust and C/C++. Dafny models will specify and verify selected contracts. Since the current Dafny workflow does not provide direct Rust code generation, the project must not claim that Dafny proofs automatically verify or generate Rust. Each verified model must be linked to code through a reviewed contract mapping, tests and, where justified, refinement evidence.

## 6. Dependencies and interfaces

Dafny verifier, pinned .NET/Z3 environment as required by the chosen Dafny release, Rust/C/C++ implementation repositories, requirement IDs, CI and test harnesses.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-FORMAL-OQ-001 | Which Dafny version is frozen for CI? | Reproducibility | Formal methods | Toolchain spike |
| WUN-FORMAL-OQ-002 | Which contracts are sufficiently stable to formalize first? | Proof effort | Architecture | Contract review |
| WUN-FORMAL-OQ-003 | What evidence is required for model-to-Rust refinement? | Assurance claim | Formal methods | Assurance plan |

## 8. Verification and acceptance

A proof is accepted only when the Dafny verifier exits successfully on the pinned toolchain, the proof has no unchecked assumptions beyond the explicitly listed model boundary, each invariant is connected to a requirement, and an independent reviewer checks whether the model actually represents the intended system property.

## 9. Related documents

- [Architecture](../Architecture/specification.md)
- [Services](../Services/specification.md)
- [Security](../Security/specification.md)
- [QA](../QA/specification.md)
- [Roadmap](../Roadmap/phase-plan.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial Dafny formalization plan | Proposed |


## 11. Capability traceability and proof boundaries

Formal work is selected from stable requirements in the [capability matrix](../Compatibility/feature-coverage-matrix.md) and subsystem documents. The matrix itself is not a proof obligation, and it is neither necessary nor meaningful to formalize every inherited Linux/KDE capability in Dafny.

| Property family | Candidate requirements | Appropriate assurance | Limitation |
|---|---|---|---|
| Privileged-action approval and replay prevention | WUN-ARCH-003, WUN-SEC-005, WUN-COMP-098 | Dafny state machine, service contract tests and adversarial integration tests | Does not prove Polkit, kernel or UI implementation correctness by itself |
| Capability scope and plugin revocation | WUN-ARCH-004, WUN-SEC-007, WUN-COMP-100 | Dafny policy model, isolation tests and implementation mapping | Does not prove a third-party plugin is benign |
| Memory scope, retention and deletion | WUN-SEC-009, WUN-STOR-004, WUN-COMP-099 | Dafny lifecycle model, storage transaction tests and deletion/restore tests | Does not prove deletion from external providers or uncontrolled backups |
| Update and recovery state transitions | WUN-ADM-001 through WUN-ADM-006, WUN-COMP-004 through WUN-COMP-007 | Dafny abstract transition model plus package/image fault-injection tests | Does not prove arbitrary upstream package or filesystem code |
| Installation destructive-action authorization | WUN-INST-003 through WUN-INST-006, WUN-COMP-001 | Model exact-target confirmation and state transitions plus installer/device tests | Does not prove the underlying installer or storage device is free of defects |

### Additional requirements

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-FORMAL-007 | Each formalization MUST identify the exact subsystem and capability requirement IDs it supports. | Must | Proof-to-requirement map |
| WUN-FORMAL-008 | Formal verification effort MUST prioritize Wunbuntu-owned security-critical policies and MUST NOT claim to prove inherited Linux/KDE subsystems without a separate verified refinement scope. | Must | Formal-methods review |
| WUN-FORMAL-009 | A model-to-code mapping MUST identify implementation files, API boundaries, assumptions and tests; the mapping must be reviewed independently. | Must | Refinement/traceability review |

## 12. Change history addendum

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Connected assurance candidates to stable capability and installation requirements | Proposed |
