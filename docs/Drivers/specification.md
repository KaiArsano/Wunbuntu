# Drivers and Hardware Enablement Specification

| Field | Value |
|---|---|
| Document ID | WUN-DRIVERS-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Hardware enablement |
| Approver | Project maintainer |
| Scope | Device discovery, firmware, driver integration and compatibility |
| Updated | 2026-12-30 |

## 1. Purpose

Provide dependable hardware support by selecting and integrating maintained Linux drivers and firmware rather than creating a parallel driver ecosystem.

## 2. Scope

Initial focus is common x86-64 laptops and desktops. Coverage includes storage controllers, USB, keyboards, touchpads, Wi-Fi, Bluetooth, audio, graphics, cameras, printers and power management where supported by the chosen kernel and package archive.

## 3. Definitions

| Term | Definition |
|---|---|
| Device enablement | Making a supported hardware device usable in the distribution |
| Firmware | Device-specific code or data loaded by its driver |
| External module | Kernel module built separately from the upstream kernel |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-DRV-001 | Prefer in-tree and distribution-maintained drivers over custom drivers. | Must | Driver provenance review |
| WUN-DRV-002 | Firmware packages MUST have source, licence and redistribution status recorded. | Must | Licence inventory |
| WUN-DRV-003 | External kernel modules MUST be exceptional, signed where required, and have an update owner. | Must | Module inventory |
| WUN-DRV-004 | Unsupported devices MUST be reported honestly; the OS MUST NOT claim universal compatibility. | Must | Hardware matrix |
| WUN-DRV-005 | Device failures MUST not crash unrelated user-space services. | Should | Fault isolation tests |

## 5. Design, process and implementation

Use upstream Linux device drivers and Ubuntu firmware packages. Device-specific enablement belongs in package selection, kernel configuration, udev rules, firmware integration and desktop configuration. Wunbuntu-specific user-space helpers should be Rust where appropriate. C/C++ integration is used only when required by existing driver or library interfaces.

Modern graphics, GPU, audio and power-management support is a major upstream ecosystem. The project must not promise new proprietary-grade GPU drivers. It should validate Intel, AMD and selected NVIDIA configurations against the chosen upstream and distribution support policies, recording known limitations.

## 6. Dependencies and interfaces

Kernel device model, udev, firmware packages, Mesa, display stack, PipeWire, NetworkManager, power-profiles-daemon or equivalent base services, and hardware test lab.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-DRV-OQ-001 | Which exact laptop/desktop models form the first supported hardware matrix? | QA scope | Hardware | Hardware survey |
| WUN-DRV-OQ-002 | What is the policy for proprietary firmware and optional driver packages? | Licence and usability | Security/Legal | Licence review |

## 8. Verification and acceptance

Each claimed device family needs a repeatable probe and operation test, resume/suspend test where applicable, firmware load evidence, relevant error-log inspection and regression record. Emulator tests do not replace physical hardware tests.

## 9. Related documents

- [Kernel](../Kernel/specification.md)
- [UI](../UI/specification.md)
- [Network](../Network/specification.md)
- [QA](../QA/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial driver specification | Proposed |
