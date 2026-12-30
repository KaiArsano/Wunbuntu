# Build, Toolchain and Image Production Specification

| Field | Value |
|---|---|
| Document ID | WUN-BUILD-001 |
| Version | 0.1.1 |
| Status | Proposed |
| Owner | Build and release engineering |
| Approver | Project maintainer |
| Scope | Developer environment, CI, ISO/image production and release artefacts |
| Updated | 2026-12-30 |

## 1. Purpose

Establish a dependable build system before target OS implementation. The build system must make toolchain requirements, package inputs, generated artefacts, image construction, emulator testing and release provenance explicit.

## 2. Scope

This specification covers host requirements, cross-compilation, toolchain pinning, build scripts, dependency acquisition, reproducible image packaging, QEMU execution, CI, artefact signing and release evidence. It does not define kernel behaviour or the desktop UX.

Initial target: x86-64 (AMD64) UEFI virtual machines and physical PCs. ARM64 is a later target after the first image pipeline is stable. The first build should derive from the selected Kubuntu/Ubuntu LTS package ecosystem rather than build an entire Linux distribution from unpinned source.

## 3. Definitions

| Term | Definition |
|---|---|
| Build manifest | Machine-readable list of base release, repositories, package versions, toolchains and build inputs |
| Reproducible build | A build whose declared inputs and environment produce bit-identical output, or a documented reproducibility level where upstream image timestamps prevent that |
| Image | Bootable ISO or disk image produced by the pipeline |
| Host toolchain | Compilers and tools running on the build host |
| Target | Architecture and ABI for which the image or binary is produced |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-BUILD-001 | Every build MUST declare its base release, architecture, package sources and versions. | Must | Manifest validation |
| WUN-BUILD-002 | Build tools and compiler versions MUST be pinned or constrained by a checked-in version policy. | Must | CI environment inspection |
| WUN-BUILD-003 | A clean checkout MUST be sufficient to reproduce the documented developer build without undocumented local files. | Must | Clean-room build job |
| WUN-BUILD-004 | Build scripts MUST fail on missing required inputs, checksum mismatch or package-resolution ambiguity. | Must | Negative tests |
| WUN-BUILD-005 | Third-party binaries and source archives MUST be checksum-verified and have recorded provenance and licences. | Must | Dependency audit |
| WUN-BUILD-006 | The project MUST provide automated QEMU/UEFI boot tests for every release candidate image. | Must | CI job artefact and boot log |
| WUN-BUILD-007 | Release images MUST have checksums, version metadata, SBOM/dependency inventory and signed release provenance. | Must | Release bundle inspection |
| WUN-BUILD-008 | Build and test jobs MUST run without host administrator privileges unless an isolated runner explicitly requires them. | Should | Runner configuration |
| WUN-BUILD-009 | Host contamination MUST be prevented by using disposable containers, virtual machines or clean runners for image assembly. | Should | Runner design review |

## 5. Design, process and implementation

### 5.1 Toolchain policy

Rust is the default language for Wunbuntu-owned system services and integration tools. C is used where required by the Linux kernel, low-level interfaces or upstream ecosystem. C++ is used where required for KDE/Qt integration and selected desktop components. Tiny architecture-specific assembly is permitted only where an upstream interface or low-level boundary requires it; it must be isolated and reviewed.

Host build tools may include Rust toolchains, GCC/Clang, LLVM, binutils, CMake/Ninja, Meson, Qt/KDE build tooling, Dafny, Python for build orchestration where justified, package tools and image-generation utilities. Tool versions are locked in the build environment. Python scripts, shell scripts and declarative package manifests are build glue, not alternate implementation languages for core Wunbuntu services.

### 5.2 Cross-compilation

The first target is x86-64 Linux. The build system must distinguish host and target triples, sysroots, linker selection and target package dependencies. ARM64 cross-compilation is introduced only after target-specific kernel, bootloader, firmware and device test coverage is available. Kernel, bootloader and firmware builds should reuse the upstream distribution build process unless a controlled patch requires a custom build.

### 5.3 Image pipeline

The pipeline is staged:
1. validate source tree, manifest and version inputs;
2. resolve and record package repositories and package versions;
3. assemble a minimal Ubuntu/Kubuntu root filesystem using the selected supported Ubuntu image tooling;
4. apply Wunbuntu-owned configuration, packages, artwork and system services;
5. generate bootable ISO and, where required, virtual disk images;
6. generate checksums, SBOM, source/provenance metadata and build logs;
7. boot the image with QEMU and UEFI firmware;
8. run smoke, installation, upgrade and recovery tests;
9. publish only after release gates pass.

The exact image-building tool is an open implementation decision. A small prototype must compare the maintained Ubuntu tooling with a declarative image-build alternative before the tool is frozen. Do not assume a Debian live-build recipe is automatically suitable for Ubuntu 26.04.

### 5.4 Emulator and hardware test matrix

QEMU with UEFI firmware is the required initial integration environment. Tests should cover boot-to-login, installer or image first boot, display mode, input, storage discovery, network setup, service health, shutdown and reboot. Physical hardware testing is required before declaring hardware support; an emulator pass is not proof of physical-device compatibility.

### 5.5 CI workflow

CI should validate formatting, static analysis, unit tests, dependency and licence inventory, Dafny verification, build-manifest consistency, image assembly, QEMU boot and artefact checksums. Required branch-protection status contexts are configured only after stable workflow names exist.

### 5.6 Reproducibility levels

- Level 0: documented build, not yet automated.
- Level 1: clean checkout and pinned environment produce a bootable image.
- Level 2: all first-party binaries are reproducible from recorded sources and toolchains.
- Level 3: image output is bit-for-bit reproducible, or every unavoidable nondeterministic field is isolated and explained.

The first milestone targets Level 1, then Level 2. Level 3 is a research/engineering goal and must not be claimed without independent comparison.

## 6. Dependencies and interfaces

Inputs: repository commit, build manifest, package source list, pinned toolchain, keys/certificates managed outside source control, and image configuration. Outputs: ISO/disk image, checksums, SBOM, provenance statement, logs and QEMU test report. The pipeline must not embed secrets in images or logs.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-BUILD-OQ-001 | Which maintained Ubuntu image-building tool supports the chosen release? | Image production | Build | Prototype |
| WUN-BUILD-OQ-002 | Which package snapshot mechanism gives the required retention and mirror availability? | Repeatability | Build | Reproducibility test |
| WUN-BUILD-OQ-003 | Which CI runner can safely run nested virtualization? | QEMU CI | Build | CI prototype |
| WUN-BUILD-OQ-004 | Which signing and key-custody workflow is suitable? | Release integrity | Admin/Security | Release threat review |

## 8. Verification and acceptance

Build subsystem acceptance requires a clean-checkout build; manifest and checksum validation; pinned toolchain evidence; a QEMU UEFI boot report; no credentials in repository or artefacts; SBOM generation; and a release bundle whose image checksum matches the published checksum. A manual developer build alone is insufficient.

## 9. Related documents

- [Architecture](../Architecture/specification.md)
- [Boot](../Boot/specification.md)
- [QA](../QA/specification.md)
- [Admin](../Admin/specification.md)
- [Formal verification](../Formal-Verification/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial build and release specification | Proposed |


## 11. Installation-image and release requirements

The image pipeline supplies WUN-COMP-001 through WUN-COMP-010 and the [installation specification](../Installation/specification.md). The release process must not assume that a successful root-filesystem build implies a safe installer.

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-BUILD-010 | Every published image MUST be accompanied by architecture, source revision, package manifest, checksum, SBOM and verifiable provenance/signature information. | Must | Release bundle audit |
| WUN-BUILD-011 | Image CI MUST test the actual install media and installed target, not only boot a prebuilt root filesystem. | Must | End-to-end installer CI report |
| WUN-BUILD-012 | The release pipeline MUST test the advertised Secure Boot, encryption, recovery and installation modes in an explicitly declared QEMU/physical matrix. | Must | Install/boot security report |
| WUN-BUILD-013 | Build and installer test evidence MUST be attached to the exact source commit and image digest being released. | Must | Provenance verification |
| WUN-BUILD-014 | A release MUST be blocked when its package manifest contains unapproved source changes, unresolved critical provenance failures or missing mandatory install evidence. | Must | Release gate test |

Reproducibility claims must state their achieved level from Section 5.6. Pinned inputs and a successful repeat build do not by themselves demonstrate bit-for-bit reproducibility.

## 12. Change history addendum

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Added installer-media and release-evidence gates | Proposed |
