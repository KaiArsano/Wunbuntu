# Administration, Updates and Recovery Specification

| Field | Value |
|---|---|
| Document ID | WUN-ADMIN-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Platform operations |
| Approver | Project maintainer |
| Scope | System settings, update management, recovery and support workflows |
| Updated | 2026-12-30 |

## 1. Purpose

Make system administration understandable and recoverable while retaining the reliability of Ubuntu's package and service management.

## 2. Scope

Includes settings integration, user/device administration, package and security updates, boot recovery, backup/restore guidance, diagnostics and release support. It does not create a replacement package manager in the first release.

## 3. Definitions

| Term | Definition |
|---|---|
| Update transaction | A controlled package or image update with recorded outcome |
| Recovery | Supported return to a bootable or usable system after failure |
| Rollback | Reverting to a previously working state where technically supported |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-ADM-001 | Updates MUST use supported Ubuntu package/image mechanisms and verified sources. | Must | Update integration tests |
| WUN-ADM-002 | Users MUST be informed about update scope, restart requirements and failure state. | Must | UX tests |
| WUN-ADM-003 | A failed update MUST have a documented recovery procedure. | Must | Fault-injection test |
| WUN-ADM-004 | Administrative actions MUST require authenticated authorization and must be auditable. | Must | Authorization tests |
| WUN-ADM-005 | Diagnostics MUST allow user review before sharing logs externally. | Must | Data disclosure test |
| WUN-ADM-006 | Major updates MUST preserve user files and documented AI-memory data. | Must | Upgrade regression |

## 5. Design, process and implementation

Retain apt and the supported Ubuntu update system for base packages. The Wunbuntu settings UI can orchestrate supported operations, show progress and explain failures; it must not implement its own package resolver. Configuration changes and privileged operations go through the system authorization flow.

Recovery should include booting a previous supported kernel when available, entering a recovery environment, repairing package state and restoring user backups. Atomic rollback or filesystem snapshot features are introduced only if the selected filesystem and boot/update stack can support them reliably.

## 6. Dependencies and interfaces

Ubuntu package tools and repositories, systemd, bootloader, storage, Polkit, update notifier, backup tools, diagnostics and build/release manifests.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-ADM-OQ-001 | What rollback mechanism is supported by the initial filesystem and image format? | Recovery | Admin/Storage | Prototype |
| WUN-ADM-OQ-002 | What support lifetime and release cadence will Wunbuntu publish? | Maintenance | Project authority | Release policy |

## 8. Verification and acceptance

Test normal updates, interrupted updates, failed package configuration, previous-kernel boot, recovery mode, backup/restore, privileged settings, audit logs and privacy-conscious diagnostics.

## 9. Related documents

- [Build](../Build/specification.md)
- [Boot](../Boot/specification.md)
- [Storage](../Storage/specification.md)
- [Security](../Security/specification.md)
- [QA](../QA/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial admin and recovery specification | Proposed |
