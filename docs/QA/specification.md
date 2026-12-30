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


## 11. Capability-matrix and installation release gates

The [capability matrix](../Compatibility/feature-coverage-matrix.md) and [installation specification](../Installation/specification.md) are normative QA inputs. QA MUST reconcile test evidence against stable capability IDs, not just test names or subsystem document existence.

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-QA-008 | Every MUST capability ID MUST map to a test, inspection, integration test, physical-device test or explicit upstream package verification record. | Must | Capability traceability report |
| WUN-QA-009 | Every UPSTREAM-owned capability MUST record the upstream package/project, tested version, configuration and relevant compatibility limitation. | Must | Release dependency evidence |
| WUN-QA-010 | Every CONDITIONAL capability MUST state its tested device/provider/configuration conditions and MUST NOT be generalized beyond that evidence. | Must | Published conditional support matrix |
| WUN-QA-011 | Every deferred SHOULD capability MUST have an approved rationale and appear in release limitations where users may expect it. | Must | Release limitation review |
| WUN-QA-012 | Installation testing MUST include destructive-operation confirmation, non-target disk preservation, interrupted install, encryption recovery, offline first run and accessibility checks for advertised modes. | Must | Installer test report |
| WUN-QA-013 | Hardware claims MUST be supported by physical-device evidence; QEMU/emulation results MUST be reported separately. | Must | Hardware test record |
| WUN-QA-014 | Package-source tests MUST verify APT/Flatpak/Snap ownership and confirm that updates do not silently change source or privilege scope. | Must | Clean install/upgrade tests |
| WUN-QA-015 | A release readiness report MUST list capability state, evidence links, known limitations, open defects and exceptions for each MUST/SHOULD item. | Must | Maintainer release sign-off |
| WUN-QA-016 | The release MUST NOT claim Windows API, driver, enterprise or application compatibility beyond the tested optional compatibility matrix. | Must | Compatibility claim review |

### Evidence state rules

A specification is not implementation evidence. An implementation commit is not verification evidence. A green CI job is evidence only for the tests it actually ran. A QEMU pass is not physical hardware evidence. A proof of an abstract Dafny model is not proof of the running OS unless the implementation mapping is separately established and reviewed.

## 12. Change history addendum

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Added capability-matrix traceability and installation acceptance gates | Proposed |
