# Fenestra Development Roadmap

| Field | Value |
|---|---|
| Document ID | WUN-PLAN-001 |
| Version | 0.1.3 |
| Status | Proposed |
| Owner | Project maintainer |
| Updated | 2026-12-30 |

## 1. Execution policy

The project is specification-first. Each phase has its own scope, deliverables, acceptance evidence and pull request. Cross-phase dependencies must be satisfied before implementation begins. A phase is not complete merely because files or code exist.

## 2. Proposed phases

| Phase | Domain | Main deliverable | Exit gate |
|---:|---|---|---|
| 00 | Architecture and product coverage | Approved product boundaries, trust model, subsystem contracts, ADRs and complete first-release capability matrix | Maintainer approval; every capability classified; no unowned MUST item or unresolved critical architecture conflict |
| 01 | Build | Pinned developer environment, clean build scripts, package manifest and CI skeleton | Clean-checkout build and reproducibility report |
| 02 | Boot and installation | Bootable base ISO, supported installer flow, disk/encryption decisions, first-run path and QEMU UEFI runner | Repeatable clean-install and boot-to-login tests; destructive-operation, data-preservation and recovery tests |
| 03 | Kernel | Selected Ubuntu kernel configuration and update policy | Provenance, config diff, boot and regression tests |
| 04 | Drivers | Initial target hardware matrix and device integration | Physical hardware evidence for each claimed device family |
| 05 | Runtime and Services | Base user-space integration, service catalogue and IPC contracts | Service health, permission and contract tests |
| 06 | Storage and Network | Installer storage, data persistence and desktop connectivity | Encryption/recovery, storage, network and offline tests |
| 07 | Security baseline | AppArmor, sandboxing, authorization, update security and threat model | Security acceptance suite |
| 08 | UI | Fenestra desktop layout, settings and original visual assets | UX, accessibility and performance acceptance |
| 09 | Apps | Flathub integration and first-party application set | Install/update/uninstall and permission tests |
| 10 | Admin and recovery | Update UI, diagnostics, backup/recovery workflows | Fault injection and restore evidence |
| 11 | AI-native language and control plane | Unix-like human shell boundary; FCL grammar/parser/type checker; natural-language-to-FCL planning; full-laptop and browser adapters; command catalogue; sandbox; persistent memory; plugins; authorization broker; audit and reuse review of maintainer-provided code | Parser/type-system suite; shell/FCL isolation; full laptop/browser command trace; profile isolation; secret-flow; prompt-injection; approval/revocation and adversarial test suites; token-efficiency benchmark |
| 12 | Formal assurance | Dafny proof models and model-to-code traceability | Independent proof and mapping review |
| 13 | Release qualification | Full integration, compatibility, capability-matrix reconciliation and release candidate | All MUST capabilities implemented or inherited and verified; approved SHOULD deferrals and published conditional limitations; all mandatory release gates pass |

The phases may overlap only where interfaces are stable and dependencies are explicitly reviewed. The roadmap can be revised through an ADR or approved plan change.

## 3. Pull-request policy

- Each phase is proposed in a distinct feature branch and pull request.
- Architecture/interface changes update affected specifications.
- Implementation PRs link requirement IDs and include tests or proof evidence.
- Main remains protected.
- Do not merge a phase while mandatory exit criteria are outstanding.

## 4. First milestone

The current specification baseline includes the architecture, subsystem specifications, capability/compatibility matrix, installation and first-run specification, initial ADRs, Dafny assurance boundary and phased roadmap. It does not implement a bootable OS or claim any runtime feature exists. Phase 00 must baseline product scope before implementation phases are accepted.

## 5. Risks

| ID | Risk | Mitigation |
|---|---|---|
| WUN-RISK-001 | Scope grows into a from-scratch kernel and driver ecosystem | Retain upstream kernel and drivers |
| WUN-RISK-002 | Desktop customizations diverge from KDE and become costly | Prefer configuration, plugins and small patches |
| WUN-RISK-003 | AI agent has broader access than intended | Unprivileged agent, scoped tools, independent broker and HITL |
| WUN-RISK-004 | Release cannot be reproduced | Pinned inputs, clean CI runners, provenance and QEMU |
| WUN-RISK-005 | Security is mistakenly outsourced to antivirus | Keep OS-level security as a release requirement |
| WUN-RISK-006 | Dafny models are mistaken for full-system proof | State model boundaries and require traceability |

## 6. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial phased roadmap | Proposed |
| 0.1.1 | 2026-12-30 | Project maintainer | Added product coverage and installation acceptance gates | Proposed |
| 0.1.2 | 2026-12-31 | Project maintainer | Expanded Phase 11 to full-laptop and browser command control | Proposed |
| 0.1.3 | 2026-12-31 | Project maintainer | Added Unix-like shell and FCL language/parser work to Phase 11 | Proposed |
