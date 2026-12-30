# Kernel and Platform Specification

| Field | Value |
|---|---|
| Document ID | WUN-KERNEL-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Platform engineering |
| Approver | Project maintainer |
| Scope | Linux kernel selection, configuration and distribution integration |
| Updated | 2026-12-30 |

## 1. Purpose

Define the kernel strategy and the limited conditions under which Wunbuntu maintains kernel patches or configuration changes.

## 2. Scope

Wunbuntu initially uses the Ubuntu/Kubuntu kernel packages for the selected LTS baseline. The project does not create a new kernel or reimplement scheduling, virtual memory, interrupts, system calls or the VFS. Kernel modifications are restricted to necessary, reviewable changes that cannot be achieved through configuration or upstream-supported mechanisms.

## 3. Definitions

| Term | Definition |
|---|---|
| ABI | Application binary interface exposed by the kernel or libraries |
| LSM | Linux Security Module framework |
| In-tree driver | Driver maintained within the upstream Linux kernel source |
| Kernel patch | Wunbuntu-maintained change applied to an upstream kernel |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-KERNEL-001 | The product MUST use a supported Ubuntu kernel package baseline. | Must | Package manifest |
| WUN-KERNEL-002 | Kernel patches MUST be minimal, documented, and linked to an upstream issue or rationale. | Must | Patch review |
| WUN-KERNEL-003 | Kernel configuration MUST be version-controlled and compared against upstream defaults. | Must | Config diff |
| WUN-KERNEL-004 | Kernel updates MUST pass boot, storage, network, graphics and regression tests. | Must | CI/hardware report |
| WUN-KERNEL-005 | Wunbuntu services MUST use documented kernel interfaces and MUST NOT rely on undocumented internal structures. | Must | Interface review |

## 5. Design, process and implementation

Kernel responsibilities remain upstream: process scheduling, memory management, interrupt handling, device model, I/O, networking, filesystems and security hooks. Wunbuntu's responsibilities are package selection, config, boot parameters, compatibility testing and timely security updates.

The kernel is principally written in C; upstream Linux also supports Rust for selected parts behind configuration and toolchain constraints. That does not make a whole kernel rewrite in Rust a suitable project goal. Wunbuntu-owned system services should use Rust, while C is used where the kernel or established low-level interfaces require it.

A kernel fork is avoided. If a patch is required, first determine whether it is already fixed upstream or can be delivered as a loadable user-space component. Submit appropriate changes upstream where practical.

## 6. Dependencies and interfaces

Ubuntu kernel packaging, Linux kernel ABI, DKMS or external module policy if unavoidable, initramfs, device firmware packages, AppArmor/LSM configuration, systemd and hardware support matrix.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-KERNEL-OQ-001 | Which kernel flavour and update channel are selected for the first ISO? | Hardware compatibility | Kernel/Build | Image prototype |
| WUN-KERNEL-OQ-002 | Are any external kernel modules required by target hardware? | Secure Boot and maintenance | Drivers | Hardware audit |

## 8. Verification and acceptance

Verify kernel package provenance, config diff, supported architecture, bootability, module loading, LSM activation, update compatibility, and regression coverage. No custom kernel patch is accepted without a reproducer and rollback strategy.

## 9. Related documents

- [Boot](../Boot/specification.md)
- [Drivers](../Drivers/specification.md)
- [Security](../Security/specification.md)
- [Build](../Build/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial kernel strategy | Proposed |
