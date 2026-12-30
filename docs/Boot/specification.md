# Boot and Early Startup Specification

| Field | Value |
|---|---|
| Document ID | WUN-BOOT-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Platform engineering |
| Approver | Project maintainer |
| Scope | UEFI firmware handoff through system manager startup |
| Updated | 2026-12-30 |

## 1. Purpose

Specify a reliable and diagnosable boot path from firmware to the interactive user session, reusing the Ubuntu boot chain wherever possible.

## 2. Scope

Initial scope is x86-64 UEFI boot of an Ubuntu/Kubuntu-derived image. Legacy BIOS, unusual firmware, ARM64 boot and custom bootloaders are outside the first milestone unless hardware testing requires them.

## 3. Definitions

| Term | Definition |
|---|---|
| UEFI | Firmware interface used to start the bootloader |
| Bootloader | Signed or distribution-provided component that loads the kernel |
| Initramfs | Early user-space image used to locate and mount the root system |
| Boot entry | A configured operating-system boot target |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-BOOT-001 | The initial image MUST boot on x86-64 UEFI systems supported by the selected Ubuntu base. | Must | QEMU and hardware boot matrix |
| WUN-BOOT-002 | Wunbuntu MUST reuse the supported Ubuntu bootloader and signed boot chain unless an ADR approves a change. | Must | Package and signature inspection |
| WUN-BOOT-003 | Boot failure MUST provide a diagnosable recovery path without silently discarding user data. | Must | Fault-injection and recovery tests |
| WUN-BOOT-004 | Kernel, initramfs and boot parameters MUST be versioned and traceable to the image manifest. | Must | Image manifest audit |
| WUN-BOOT-005 | Boot-time secrets MUST NOT be placed in world-readable configuration or logs. | Must | Image inspection |

## 5. Design, process and implementation

The initial boot flow is firmware → distribution shim/bootloader where required → Linux kernel and initramfs → root filesystem discovery and mount → systemd PID 1 → required system services → display manager → Wayland session → Plasma shell. The exact chain and secure-boot configuration are inherited from the selected Ubuntu/Kubuntu release and documented in the image manifest.

Wunbuntu should change boot artwork and menu defaults only through supported configuration. Recovery entries and previous known-good kernel options should remain available. Kernel command-line parameters must be minimal and tracked. Boot splash must not hide unrecoverable boot errors from logs.

## 6. Dependencies and interfaces

UEFI firmware, shim/GRUB packages from the base distribution, kernel packages, initramfs tooling, filesystem and encryption configuration, systemd, display manager and build pipeline.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-BOOT-OQ-001 | Which secure-boot signing mode and key ownership model will releases use? | Trust and updates | Security/Admin | Release threat review |
| WUN-BOOT-OQ-002 | Is full-disk encryption enabled by default in first installer image? | Install UX and recovery | Storage/Admin | Installer prototype |

## 8. Verification and acceptance

Boot tests must prove firmware-to-login flow in QEMU UEFI, cold boot and reboot, no-boot-device handling, missing root filesystem handling, recovery entry visibility and previous-kernel fallback. Physical hardware checks are required before hardware support claims.

## 9. Related documents

- [Build](../Build/specification.md)
- [Kernel](../Kernel/specification.md)
- [Storage](../Storage/specification.md)
- [Admin](../Admin/specification.md)
- [QA](../QA/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial boot specification | Proposed |


## 11. Installation and boot capability requirements

Boot behaviour supports WUN-COMP-002 through WUN-COMP-005 and WUN-COMP-050 in the [capability matrix](../Compatibility/feature-coverage-matrix.md) and must be consistent with the [installation specification](../Installation/specification.md).

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-BOOT-006 | Boot documentation MUST identify the selected boot chain, firmware mode, supported Secure Boot state and recovery-key implications for each release. | Must | Boot manifest and hardware tests |
| WUN-BOOT-007 | Installation and upgrade MUST preserve a supported recovery/previous-kernel path where the selected base provides one. | Must | Kernel update and boot-failure tests |
| WUN-BOOT-008 | Boot failure diagnostics MUST identify the failed stage where possible and MUST avoid exposing secrets or private disk contents. | Must | Fault-injection and log audit |
| WUN-BOOT-009 | Hibernate, encrypted-root resume and other advanced power/boot modes MUST be advertised only after testing on declared hardware and storage configurations. | Must | Hardware-specific power test report |

The boot chain is inherited from the selected Ubuntu/Kubuntu release unless an ADR approves a change. Boot artwork or menu customization must never alter signature verification or remove recovery entries without a reviewed security decision.

## 12. Change history addendum

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Added installation-linked boot integrity and recovery requirements | Proposed |
