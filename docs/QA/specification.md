# Quality Assurance, Testing and Release Specification

| Field | Value |
|---|---|
| Document ID | WUN-QA-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Quality and verification |
| Approver | Project maintainer |
| Scope | Requirements verification, integration, compatibility and release gates |
| Updated | 2026-12-30 |

## 1. Purpose

Define evidence required to show that Wunbuntu's specifications are implemented correctly and that every released image is bootable, maintainable and safe to use.

## 2. Scope

Testing covers build inputs, boot, installation, kernel/package integration, drivers, user space, system services, storage, networking, security, UI, applications, updates, recovery, AI tools and Dafny models. Physical hardware tests supplement QEMU tests.

## 3. Definitions

| Term | Definition |
|---|---|
| Smoke test | Short test that confirms a basic build or boot path works |
| Regression test | Test that checks previously working behaviour after a change |
| Proof obligation | A property that must be discharged by formal verification |
| Release candidate | Image proposed for release validation |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-QA-001 | Every Must requirement MUST map to a test, inspection, analysis or proof. | Must | Traceability report |
| WUN-QA-002 | Every release candidate MUST boot in QEMU using UEFI firmware. | Must | CI boot report |
| WUN-QA-003 | Critical system flows MUST have automated regression tests. | Must | CI suite |
| WUN-QA-004 | Security and AI approval paths MUST include negative and adversarial tests. | Must | Security test report |
| WUN-QA-005 | Dafny proofs MUST be reproducible in a pinned verification environment. | Must | Verifier logs |
| WUN-QA-006 | Hardware support claims MUST be backed by physical-device evidence. | Must | Hardware matrix |
| WUN-QA-007 | Release notes MUST disclose unsupported devices and known limitations. | Must | Release review |

## 5. Design, process and implementation

Testing levels: static checks and formatting; unit tests; module/contract tests; service integration tests; QEMU system and installer tests; physical hardware tests; usability/accessibility review; security tests; update/recovery tests; and release acceptance.

AI-specific tests verify that commands remain within granted scope, untrusted content cannot change policy, approvals are bound to exact actions and expire, plugins cannot obtain undeclared capabilities, memory deletion is respected, and offline operation remains available.

Formal verification is applied to suitable abstract models and Dafny-implemented components. A proof about an abstract model is not automatically proof of the compiled Rust/C++ system; a refinement argument, contract mapping and implementation tests are required before making implementation-level claims.

## 6. Dependencies and interfaces

Build pipeline, QEMU/UEFI test runner, CI, hardware test records, test fixtures, Dafny verifier, SBOM and release artefact metadata.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-QA-OQ-001 | Which physical devices are in the first supported matrix? | Coverage | QA/Drivers | Hardware survey |
| WUN-QA-OQ-002 | Which test runner supports QEMU nested virtualization reliably? | CI | Build/QA | Pipeline prototype |
| WUN-QA-OQ-003 | What minimum accessibility and performance thresholds are measurable? | UX acceptance | UI/QA | Product baseline |

## 8. Verification and acceptance

A release candidate requires all mandatory CI jobs green, boot and install smoke tests, update/recovery evidence, security acceptance, SBOM and provenance, known-issues review and maintainer approval. No bypass of a failing required check is allowed without a recorded exception.

## 9. Related documents

- [Build](../Build/specification.md)
- [Security](../Security/specification.md)
- [Formal verification](../Formal-Verification/specification.md)
- [Roadmap](../Roadmap/phase-plan.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial QA and release specification | Proposed |
