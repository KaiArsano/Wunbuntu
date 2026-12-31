# Installation, Provisioning and First-Run Specification

| Field | Value |
|---|---|
| Document ID | WUN-INSTALL-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Installation and release engineering |
| Approver | Project maintainer |
| Scope | Bootable installation media, disk setup, system installation, first boot and supported migration |
| Updated | 2026-12-30 |

## 1. Purpose

Define a safe, accessible and recoverable installation experience for Fenestra. This document governs the complete user workflow from downloading and verifying installation media through the first usable desktop session.

The installer must reuse supported Ubuntu/Kubuntu installation and storage mechanisms wherever possible. Fenestra owns product decisions, branding, workflow clarity, validation, documentation and integration tests; it does not create a new partitioning or filesystem stack without a separately approved architecture decision.

## 2. Scope and exclusions

Initial target: x86-64 UEFI systems supported by the selected Kubuntu/Ubuntu LTS baseline.

Included:
- installation image provenance and verification;
- live/installer boot path, if supported by the selected image technology;
- hardware and storage discovery;
- installation target and partitioning choices;
- filesystem and encryption choices;
- user, locale, time and keyboard configuration;
- network-optional installation and package-source handling;
- installation progress, errors, logs and recovery;
- first boot and initial configuration;
- upgrade, repair and migration boundaries.

Excluded from the first milestone unless separately approved:
- custom bootloader or partition manager;
- universal support for every storage controller, RAID mode or firmware implementation;
- automated migration of every Windows application, driver, account, registry setting or proprietary data format;
- enterprise fleet deployment and centralized provisioning;
- guaranteed rollback on filesystems/update mechanisms that do not provide it.

## 3. Definitions

| Term | Definition |
|---|---|
| Installation medium | Verified bootable ISO or other published image |
| Target disk | User-selected storage device to receive the installation |
| Destructive operation | An operation that can overwrite, repartition, format or erase storage |
| First run | Initial guided setup after the base system has been installed |
| Recovery | Supported actions to restore a bootable or usable system without silently losing user data |

## 4. Requirements and rules

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-INST-001 | Published installation images MUST include version, architecture, source revision, checksum and provenance information. | Must | Release bundle audit |
| WUN-INST-002 | The installation medium MUST boot on the declared x86-64 UEFI support matrix. | Must | QEMU/UEFI and physical hardware tests |
| WUN-INST-003 | The installer MUST identify the selected target disk by stable device identity and display its size and relevant existing layout before destructive changes. | Must | Installer integration tests |
| WUN-INST-004 | No destructive storage operation may begin without an explicit confirmation that identifies the target and the effect. | Must | Negative and UI tests |
| WUN-INST-005 | The installer MUST distinguish install modes, including whole-disk install and manual partitioning, only where the underlying installer supports them safely. | Must | Install-mode tests |
| WUN-INST-006 | Partitioning and formatting MUST use supported upstream tooling and validate the resulting layout before writing. | Must | Storage inspection |
| WUN-INST-007 | The initial filesystem choice MUST be supported by the selected distribution, boot process, installer and recovery tools. | Must | Compatibility review |
| WUN-INST-008 | Full-disk encryption MUST use a supported Linux encryption mechanism and provide a clear recovery/key-loss explanation before installation. | Must | Encryption and recovery tests |
| WUN-INST-009 | The installer MUST explain Secure Boot state, signing requirements and any limitations that affect third-party modules or drivers. | Must | Secure Boot test matrix |
| WUN-INST-010 | User account creation MUST support a local account without requiring an online provider account. | Must | Offline install test |
| WUN-INST-011 | The installer MUST provide locale, timezone, keyboard and accessibility options appropriate to the selected release. | Must | Localization/accessibility audit |
| WUN-INST-012 | Network connectivity MUST NOT be required for basic installation where the selected package/image design can install from local media. | Should | Offline installation test |
| WUN-INST-013 | If network access is used, the installer MUST state what is downloaded and from which configured sources. | Must | Network trace and UI review |
| WUN-INST-014 | Installation failure MUST preserve diagnostic evidence while redacting secrets and avoiding misleading success states. | Must | Fault-injection and log audit |
| WUN-INST-015 | The installer MUST not report success until the target system passes defined post-install checks and boot configuration is written. | Must | End-to-end tests |
| WUN-INST-016 | The first boot MUST create a usable desktop session without requiring the AI service, external model provider or optional network service. | Must | Fault-isolation tests |
| WUN-INST-017 | The first-run flow MUST allow users to review privacy, update, application-source and AI settings before optional data transfer or plugin activation. | Must | First-run UX tests |
| WUN-INST-018 | Existing user data MUST NOT be migrated, overwritten or deleted without an explicit, scoped user decision. | Must | Data-preservation tests |
| WUN-INST-019 | Dual-boot installation MUST be offered only for storage/firmware layouts that the underlying installer can safely support and test. | Should | Hardware/layout matrix |
| WUN-INST-020 | The installer MUST disclose unsupported RAID, encryption, filesystem, firmware and device configurations rather than guessing. | Must | Negative compatibility tests |
| WUN-INST-021 | Installation media MUST be verifiable before use and official instructions MUST explain how to check its checksum/signature. | Must | Release documentation audit |
| WUN-INST-022 | An interrupted install MUST leave a diagnosable state and must not silently claim the target is bootable. | Must | Power/fault injection |
| WUN-INST-023 | The installer and first-run UI MUST support keyboard navigation, text scaling and supported screen-reader workflows. | Must | Accessibility test |
| WUN-INST-024 | Installer logs and telemetry MUST follow the product privacy policy; telemetry is opt-in and disclosed. | Must | Data-flow and network audit |

## 5. Installation workflow

The implementation should follow these logical stages, using the upstream installer workflow where possible:

1. **Media verification:** confirm image identity, architecture, checksum and release provenance.
2. **Boot and compatibility checks:** identify firmware mode, Secure Boot state, minimum resource requirements, display/input readiness and known limitations.
3. **Welcome and language:** select locale, keyboard, accessibility preferences and time zone.
4. **Network choice:** allow supported offline installation; clearly identify optional network operations and repositories.
5. **Storage discovery:** enumerate disks and existing layouts; show device identity, capacity, mounted state and encryption/RAID limitations.
6. **Installation mode:** offer only the modes supported by the selected installer and tested hardware/layout matrix.
7. **Data protection:** explain partition changes, formatting, encryption, recovery credentials and irreversible consequences; obtain explicit confirmation for the exact target.
8. **User setup:** create the local account, computer name and authentication settings using supported Ubuntu mechanisms.
9. **Package and boot configuration:** install the pinned package set, configure boot entries, install bootloader components and generate initramfs using supported tooling.
10. **Validation:** check package configuration, filesystem mounts, boot entries, required services and installation manifest.
11. **Completion and reboot:** provide clear next steps and remove installation media as required.
12. **First run:** present essential privacy, update, application-source and optional AI controls, without blocking the desktop.

The exact screens and operations are determined by the selected supported Ubuntu installer. This specification constrains outcomes and safety properties; it does not require Fenestra to fork the installer.

## 6. Disk layout, filesystems and encryption

The first release should prefer a conservative layout supported by the chosen distribution and installer. ext4 is the initial root-filesystem candidate. LUKS2-backed encryption is a target option, subject to verified boot, initramfs, recovery and key-handling tests. Btrfs, snapshots, separate home partitions, RAID, ZFS and advanced layouts remain conditional until their install/upgrade/recovery paths are proven.

The installer must distinguish:
- EFI System Partition and boot requirements;
- root filesystem;
- optional separate data/home partitions;
- swap mechanism, if used by the chosen distribution;
- encrypted versus unencrypted target;
- existing partitions that will be preserved, reused or formatted.

No layout should be presented as universally safe. The displayed plan must accurately match the operations that will be performed.

## 7. First-run and post-install configuration

First-run setup should cover:
- local account validation and session sign-in;
- update status and supported update preferences;
- network connection and VPN entry points;
- display, audio and accessibility checks;
- application-source explanation (Ubuntu packages, Flatpak/Flathub, and any supported Snap exceptions);
- privacy and optional diagnostics preferences;
- AI availability, memory scope, plugin permissions and external-provider data disclosures;
- recovery and backup guidance.

Optional AI onboarding must be skippable. No model provider, plugin, telemetry endpoint or cloud identity is activated merely because the installer was run.

## 8. Dependencies and interfaces

Ubuntu/Kubuntu installer and image tools; UEFI firmware; shim/GRUB or release-supported boot chain; kernel and initramfs; partitioning tools; filesystem tools; cryptsetup/LUKS2 where enabled; account/PAM mechanisms; package sources; systemd; display manager; Plasma session; NetworkManager; accessibility infrastructure; Build, Storage, Boot, Security, Admin, Drivers and QA specifications.

## 9. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-INST-OQ-001 | Which maintained Ubuntu installer and image pipeline are selected? | Workflow and packaging | Build/Installation | Working ISO prototype |
| WUN-INST-OQ-002 | Is live-session mode retained in the first product image? | Media architecture | Build | Image prototype |
| WUN-INST-OQ-003 | Which disk layouts and encryption modes are supported on day one? | Storage and support | Storage/Security | Install/recovery matrix |
| WUN-INST-OQ-004 | What Secure Boot signing and key-custody process is used for releases? | Boot integrity | Security/Build | Release threat review |
| WUN-INST-OQ-005 | Which hardware models are included in the first installer support matrix? | QA and user expectations | Drivers/QA | Physical-device tests |
| WUN-INST-OQ-006 | What migration assistance is safe and supportable without promising Windows application/driver migration? | Product scope | Admin/Apps | Migration design review |

## 10. Verification and acceptance

The installation subsystem is accepted only after:
- clean installation from a published, verified image;
- successful UEFI boot in QEMU and on declared physical devices;
- install tests for every advertised storage mode;
- proof that the destructive-operation confirmation matches the actual target;
- encryption, unlock and documented recovery tests for every advertised encrypted mode;
- interrupted installation and failure-path tests;
- offline install and offline first-run tests where offline operation is advertised;
- preservation tests for existing data and non-target disks;
- Secure Boot validation on the declared hardware matrix;
- locale, keyboard, accessibility and account-creation tests;
- first boot to desktop with AI/network services unavailable;
- installer logs and any telemetry verified against the privacy policy;
- release image checksum/provenance and QA evidence attached to the release record.

QEMU tests do not replace physical hardware validation. An unsupported storage layout or device must be documented rather than inferred to work.

## 11. Related documents

- [Capability and compatibility matrix](../Compatibility/feature-coverage-matrix.md)
- [Architecture](../Architecture/specification.md)
- [Build](../Build/specification.md)
- [Boot](../Boot/specification.md)
- [Storage](../Storage/specification.md)
- [Security](../Security/specification.md)
- [Admin](../Admin/specification.md)
- [Drivers](../Drivers/specification.md)
- [QA](../QA/specification.md)

## 12. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial installation and first-run specification | Proposed |
