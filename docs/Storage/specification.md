# Storage and Persistence Specification

| Field | Value |
|---|---|
| Document ID | WUN-STORAGE-001 |
| Version | 0.1.1 |
| Status | Proposed |
| Owner | Storage/platform engineering |
| Approver | Project maintainer |
| Scope | Block devices, filesystems, encryption, mounts and user data |
| Updated | 2026-12-30 |

## 1. Purpose

Define reliable storage, filesystem and data-persistence behaviour for system, user, application and AI-memory data.

## 2. Scope

The initial system uses the filesystem and installer tooling supported by the selected Ubuntu LTS release. ext4 is the initial default candidate for the root filesystem. LUKS2-backed full-disk encryption is a target installer option and must be validated with recovery and key-management workflows. Btrfs snapshots or other filesystems remain optional decisions pending compatibility and maintenance testing.

## 3. Definitions

| Term | Definition |
|---|---|
| Block device | Addressable storage device or virtual block device |
| Filesystem | Structure for files, directories and metadata |
| Mount | Attaching a filesystem into the directory hierarchy |
| Full-disk encryption | Encryption protecting storage at rest when the device is powered off |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-STOR-001 | System and user data MUST have documented ownership, permissions and persistence expectations. | Must | Filesystem layout review |
| WUN-STOR-002 | Installer encryption MUST include tested recovery and credential-loss messaging. | Must | Install/recovery tests |
| WUN-STOR-003 | Updates MUST NOT overwrite user data or AI memory outside declared migration procedures. | Must | Upgrade tests |
| WUN-STOR-004 | AI memory MUST be stored separately from system configuration and have user-visible retention and deletion controls. | Must | Data lifecycle tests |
| WUN-STOR-005 | Filesystem choice MUST be supported by the selected distribution and recovery tooling. | Must | Compatibility review |

## 5. Design, process and implementation

Use upstream Linux block and filesystem support. The installer and base distribution own partitioning and mount mechanisms unless Wunbuntu-specific UX requires a wrapper. System files, application data, user documents, secrets and AI memory should have distinct directories and access controls.

AI memory records must be attributable to a user and memory scope, have a retention policy, and support export and deletion. Deletion must include derived search indexes and cached representations under Wunbuntu's control. Backups must not silently reintroduce deleted memory; the policy for backup expiry and cryptographic erasure must be explicit.

Atomic writes, fsync/rename discipline and database transaction guarantees must be specified for any Wunbuntu-owned persistence service.

## 6. Dependencies and interfaces

Linux block layer, udev, ext4 candidate, LUKS2, initramfs, cryptsetup, installer, systemd mount units, Flatpak data directories, user account system and AI memory service.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-STOR-OQ-001 | Is ext4 retained for all initial installs, or is Btrfs offered as an advanced option? | Recovery and snapshots | Storage | Image and installer prototype |
| WUN-STOR-OQ-002 | What key recovery method is supported without weakening local encryption? | Recoverability | Security/Admin | Threat review |

## 8. Verification and acceptance

Test partition discovery, clean install, full-disk encryption, mount permissions, power-loss recovery where practical, upgrade preservation, backup/restore, AI memory deletion and storage-full behaviour. No encryption feature is accepted based on UI appearance alone.

## 9. Related documents

- [Boot](../Boot/specification.md)
- [Security](../Security/specification.md)
- [Apps](../Apps/specification.md)
- [Admin](../Admin/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial storage specification | Proposed |


## 11. Storage capability requirements

The storage and persistence workflows in WUN-COMP-006, WUN-COMP-018, WUN-COMP-044, WUN-COMP-051, WUN-COMP-061 and WUN-COMP-087 are governed by the [capability matrix](../Compatibility/feature-coverage-matrix.md).

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-STOR-006 | The release MUST publish tested filesystem support for installation, boot, removable media and supported data-exchange workflows. | Must | Filesystem/device compatibility matrix |
| WUN-STOR-007 | Removable-media mount, unmount, eject and permission behaviour MUST be safe, discoverable and tested for supported filesystems. | Must | USB/removable-media tests |
| WUN-STOR-008 | Network shares MUST use documented protocols and credential handling; mounting a share MUST not expose stored credentials in process arguments or logs. | Should | SMB/NFS credential and share tests |
| WUN-STOR-009 | Backup and restore MUST cover user documents and explicitly selected application data, with a documented exclusion and retention policy. | Must | Backup/restore test matrix |
| WUN-STOR-010 | The product MUST explain the limits of snapshots, backups, full-disk encryption and recovery keys; none may be presented as interchangeable. | Must | User documentation review and recovery tests |
| WUN-STOR-011 | Storage-full, read-only filesystem, I/O error and interrupted-write conditions MUST produce diagnosable failure states. | Must | Fault-injection tests |
| WUN-STOR-012 | Wunbuntu-owned metadata services MUST define transaction, atomic-write, durability and migration behaviour before storing irreplaceable user data. | Must | Persistence contract tests |
| WUN-STOR-013 | Data deletion MUST include Wunbuntu-controlled indexes, caches and derived metadata, and backup restoration policy MUST prevent silent reintroduction where feasible. | Must | Deletion/restore lifecycle tests |
| WUN-STOR-014 | Encryption recovery material MUST be handled separately from the encrypted target and must never be logged or uploaded by default. | Must | Key-handling and log audit |\n| WUN-STOR-015 | The product MUST define the supported encrypted removable-volume formats and their limitations; creating a new encrypted removable volume is an explicit operation and is not advertised unless its workflow is tested. | Must | Encrypted removable-media compatibility tests |

Network shares and removable filesystems are not automatically trusted. Apply ownership, mount options, sandbox and user-consent controls appropriate to the protocol and selected desktop integration.

## 12. Change history addendum

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Added removable storage, shares, backup, recovery and durability requirements | Proposed |
