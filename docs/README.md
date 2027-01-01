# Fenestra — AI-Native Operating System

| Field | Value |
|---|---|
| Document ID | WUN-DOC-000 |
| Version | 0.1.4 |
| Status | Proposed baseline; implementation evidence tracked under QA |
| Owner | Project maintainer |
| Created | 2026-12-30 |
| Scope | Fenestra product and engineering specifications |

## 1. Purpose

This catalogue defines the authoritative documentation layout for Fenestra. The specifications use the thirteen-area Software Specification structure from the project's Spec framework, tailored to operating-system and distribution engineering. Each subsystem specification follows the shared project template in templates/software-specification-template.md.

Specifications are currently proposals. They become approved baselines only after maintainer review and explicit status change.

## 2. Product scope

Fenestra is an Ubuntu-based desktop distribution with:
- an original, Windows-inspired desktop workflow;
- upstream Linux kernel and driver ecosystem;
- integrated system services and desktop applications;
- Flatpak / Flathub application distribution;
- two distinct language surfaces: a familiar Unix-like shell for people and Fenestra Command Language (FCL), a compact typed command DSL for AI control of the supported laptop and authorized browser profiles;
- an AI control plane that compiles natural-language goals into FCL plans and executes them through typed capability adapters, scoped permissions, user-controlled memory, sandboxed tools and approval gates;
- Dafny models and proofs for suitable software contracts and state machines.

Fenestra does not aim to:
- reproduce Microsoft's proprietary source code, assets, branding, or undocumented internals;
- replace the Linux kernel with a new kernel;
- write a full hardware driver, GPU, audio, or networking ecosystem from scratch;
- treat third-party antivirus as a substitute for platform security;
- grant the AI agent unrestricted root or administrator access.

## 3. Subsystem specification map

| Subsystem | Specification | Primary responsibility |
|---|---|---|
| Architecture | Architecture/specification.md | Product boundaries, component model, trust and IPC contracts |
| Build | Build/specification.md | Toolchains, reproducibility, image production, CI and emulator tests |
| Boot | Boot/specification.md | Firmware handoff, bootloader, kernel and initramfs startup |
| Kernel | Kernel/specification.md | Upstream kernel configuration, ABI and platform assumptions |
| Drivers | Drivers/specification.md | Device enablement, firmware, driver lifecycle and compatibility |
| Runtime | Runtime/specification.md | User-space base, libc, process startup and runtime services |
| Services | Services/specification.md | systemd services, IPC, identity and system coordination |
| Storage | Storage/specification.md | Block devices, filesystems, encryption and persistence |
| Network | Network/specification.md | NetworkManager integration, protocol stack and APIs |
| Security | Security/specification.md | Threat model, access control, sandboxing, updates and AI/browser trust |
| AI | AI/specification.md | AI control plane, FCL command execution, full-laptop and browser control, authorization and memory |
| Languages | AI/language-architecture.md | Human Unix-like shell, AI FCL grammar, command compilation and token-efficiency design |
| UI | UI/specification.md | Plasma/Wayland desktop, shell, UX, accessibility and settings |
| Apps | Apps/specification.md | Application APIs, packaging, Flathub and Fenestra apps |
| Admin | Admin/specification.md | Configuration, updates, recovery and device administration |
| Installation | Installation/specification.md | Media verification, disk setup, install, first run and migration boundaries |
| Compatibility | Compatibility/feature-coverage-matrix.md | User-facing capability inventory, ownership, scope and release acceptance |
| QA | QA/specification.md | Tests, formal verification, compatibility and release gates |
| Formal verification | Formal-Verification/specification.md | Dafny scope, proof artefacts and implementation traceability |

## 4. Specification family and traceability

The catalogue maps to the Spec framework's thirteen specification areas:

1. General product specification — this catalogue and the product scope.
2. Functional and non-functional requirements — requirements in each subsystem specification and the roadmap.
3. UI/UX and design — UI specification.
4. Architecture and system design — Architecture specification.
5. Technical specification — Build, Kernel, Runtime and subsystem technology decisions.
6. Data and interface specification — Architecture, Services, Storage, Network and AI contracts.
7. Security and privacy — Security specification.
8. Testing and verification — QA and Formal Verification specifications.
9. Deployment and operations — Build, Admin and release process.
10. Situation and exception handling — subsystem failure behaviour and QA requirements.
11. Project execution and task specification — Roadmap.
12. Decision and change management — ADRs and pull-request process.
13. Software structure — this repository layout and subsystem boundaries.

Significant requirements use stable IDs. The intended trace is: requirement → architecture component → implementation module → test or Dafny proof → release evidence.

## 5. Normative language and statuses

- MUST / MUST NOT: mandatory for an approved baseline.
- SHOULD / SHOULD NOT: recommended; deviations require a recorded rationale when they affect risk or compatibility.
- MAY: optional.
- Draft: being authored.
- Proposed: ready for maintainer review but not approved.
- Approved: accepted baseline.
- Superseded: replaced by a later baseline.

Do not label a subsystem implemented merely because its specification is approved.

## 6. Repository development rules

- All changes are proposed on branches and reviewed through pull requests.
- Main is protected; CI checks will be added as workflows become available.
- Cross-subsystem interface changes update every affected specification in the same change or linked coordinated pull requests.
- Upstream code is integrated through package sources, patches, or documented forks; preserve licence and provenance.
- No untracked binary blobs, downloaded executables, credentials, API tokens, or machine-specific paths in source control.
- Build outputs and generated artefacts are not committed unless a specification explicitly requires them. Maintainer-approved exception (2027-01-01): the Linux kernel binary package is vendored under `vendor/` so a clone is self-contained; larger binaries (kernel modules, the full package set, the disk image) are published as release assets instead — see `vendor/README.md`.

## 7. Open decisions

| ID | Question | Impact | Status |
|---|---|---|---|
| WUN-OPEN-001 | Final Ubuntu point-release package snapshot and support policy | Kernel, desktop, package versions and updates | Open |
| WUN-OPEN-002 | Image build tool and reproducibility level achievable with Ubuntu packaging | Build pipeline | Open |
| WUN-OPEN-003 | AI agent framework selection after security and capability evaluation | AI services | Open |
| WUN-OPEN-004 | Default filesystem and installer encryption profile | Storage and deployment | Open |
| WUN-OPEN-005 | Hardware support matrix beyond first x86-64 target | Drivers and QA | Open |
| WUN-OPEN-006 | Which Dafny models should later be linked to executable Rust implementations | Verification assurance | Open |

## 8. Compatibility and installation baselines

The [platform capability and compatibility matrix](Compatibility/feature-coverage-matrix.md) is the normative product-scope inventory. Its stable WUN-COMP identifiers trace user-visible capabilities to subsystem specifications, upstream dependencies and release evidence. The [Installation specification](Installation/specification.md) defines the full installation and first-run lifecycle. A capability listed in either document is a target, not proof of implementation.

The current target is a comprehensive Linux desktop alternative, not a binary-compatible reimplementation of Windows. Windows-specific proprietary APIs, kernel drivers, protected assets and undocumented internals are not implied by desktop-workflow similarity.

## 9. Related documents

- [Shared specification template](templates/software-specification-template.md)
- [Architecture](Architecture/specification.md)
- [Build](Build/specification.md)
- [Security](Security/specification.md)
- [QA](QA/specification.md)
- [Formal verification](Formal-Verification/specification.md)
- [Roadmap](Roadmap/phase-plan.md)
- [References](References/references.md)

## 9.1 Implementation evidence (QA reports)

Specifications remain proposals; the documents below record what has actually
been built and tested. Each report states its environment and limits.

| Report | Content |
|---|---|
| QA/qemu-test-report.md | QEMU/UEFI acceptance suite: boot, services, control plane, file lifecycle, approvals, denials, audit, reboot and shutdown |
| QA/desktop-gui-report.md | Web desktop driven through a headless browser against the running image |
| QA/release-readiness.md | Capability-by-capability state, evidence links, known limitations, open defects and deferrals (WUN-QA-015) |
| Build/implementation-notes.md | Toolchain pins, package inputs and the maintainer-script behaviour the rootless build replicates |


## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Added compatibility matrix and installation specification to the catalogue | Proposed |
| 0.1.2 | 2026-12-31 | Project maintainer | Added the dedicated AI control-plane specification and laptop/browser scope | Proposed |
| 0.1.3 | 2026-12-31 | Project maintainer | Added FCL language architecture and the Fenestra dual-language model | Proposed |
| 0.1.4 | 2026-12-31 | Implementation pass | Catalogued QA evidence reports (QEMU suite, desktop browser suite, release readiness) | Proposed |
