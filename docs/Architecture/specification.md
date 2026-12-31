# Architecture and System Design Specification

| Field | Value |
|---|---|
| Document ID | WUN-ARCH-001 |
| Version | 0.1.3 |
| Status | Proposed |
| Owner | Project maintainer / architecture authority |
| Approver | Project maintainer |
| Scope | Whole Fenestra product |
| Updated | 2026-12-30 |

## 1. Purpose

Define Fenestra's goals, system boundaries, component responsibilities, dependency direction, privilege model, IPC rules, and architecture constraints before implementation begins.

## 2. Scope

Fenestra is a desktop Linux distribution based on Ubuntu 26.04 LTS / Kubuntu 26.04 LTS as the initial candidate baseline. It uses the upstream Linux kernel and mature Linux user-space, driver, graphics, audio, networking, and packaging ecosystems. Fenestra-owned engineering focuses on the product integration, desktop experience, AI agent, policy broker, settings, installer customisation, applications, and verification artefacts.

The product is not a new kernel, a Windows binary-compatible operating system, or a clean-room implementation of every Windows subsystem. Feature parity is evaluated by user-visible workflows, not by reproducing proprietary internals.

## 3. Definitions

| Term | Definition |
|---|---|
| Upstream | A project maintained outside Fenestra and integrated without claiming authorship |
| Fenestra-owned | Code, configuration, tests, or documentation maintained in this repository or explicitly governed Fenestra repositories |
| Privilege broker | Small trusted service that mediates requests requiring authority beyond the caller |
| Agent tool | A narrowly scoped operation exposed to the AI agent |
| Approval record | Durable evidence of the exact action approved by the user |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-ARCH-001 | The system MUST preserve a clear kernel/user-space boundary and MUST NOT execute AI agent orchestration in kernel space. | Must | Architecture review and process inventory |
| WUN-ARCH-002 | Fenestra-owned services MUST communicate through documented, versioned IPC/API contracts. | Must | Interface catalogue and contract tests |
| WUN-ARCH-003 | Privileged operations MUST pass through a policy-enforcing broker and the platform authorization mechanism. | Must | State-machine proof and integration tests |
| WUN-ARCH-004 | The AI agent MUST NOT receive a general-purpose root shell, unrestricted host filesystem, or ambient administrator token. | Must | Threat review and sandbox tests |
| WUN-ARCH-005 | Components MUST have least-privilege service identities and explicit data ownership. | Must | Systemd unit and policy inspection |
| WUN-ARCH-006 | Desktop and application components MUST use supported Wayland and desktop portal interfaces rather than relying on unrestricted display-server access. | Should | Compatibility tests |
| WUN-ARCH-007 | Upstream dependencies MUST be pinned, licensed, inventoried, and updateable. | Must | SBOM and build manifest |

## 5. Design, process and implementation

### 5.1 Layer model

1. Firmware and boot chain: UEFI, signed boot components where supported, bootloader and initramfs.
2. Kernel: upstream Linux kernel and Ubuntu kernel configuration.
3. Hardware enablement: in-tree drivers, firmware packages and device-specific integration.
4. Base user space: Ubuntu package archive, systemd, libc, core utilities and system services.
5. Desktop platform: Wayland, KDE Plasma/KWin, Qt/KDE Frameworks, portals, PipeWire and NetworkManager.
6. Fenestra services: settings integration, policy broker, update/recovery integration, AI agent service and system UI.
7. Applications: first-party apps, Flatpak/Flathub applications and Ubuntu packages.
8. Verification and release: CI, image generation, emulation, hardware tests, Dafny models and provenance records.

### 5.2 Dual-language and AI control plane

Fenestra keeps the human Unix-like shell separate from the AI-facing Fenestra Command Language (FCL). Natural-language requests are compiled by the AI into compact typed FCL commands; an ordinary deterministic parser/type checker converts them to a canonical AST; the capability broker and domain adapters authorize and execute them. FCL is not shell text, has no arbitrary eval/exec path, and cannot grant authority. See [Fenestra Language Architecture](../AI/language-architecture.md) and [AI control plane](../AI/specification.md).

### 5.2.1 AI control plane

The AI agent is an ordinary unprivileged user-space service. Its tools are capability-scoped, typed operations, not raw host access. The command plane has separate OS/desktop/device adapters and a browser-control adapter for explicitly selected browser profiles. The browser adapter uses supported browser interfaces and semantic page controls; it does not expose raw credentials, profile secrets or unrestricted desktop input automation to the model. A separate broker validates caller identity, capability, operation type, target resources, user/profile/origin scope, policy, approval expiry and replay protection. Privileged operations are executed by a small trusted helper using Polkit or a narrowly scoped system service. The model itself never decides that user approval has occurred. The full domain contract is specified in [AI Control Plane](../AI/specification.md).

### 5.3 Trust zones

- Kernel and boot chain: highest platform trust; changed only through reviewed distribution updates.
- System services: isolated service identities and restricted IPC.
- User session: user-owned applications and desktop components.
- Flatpak applications: sandboxed by default; portals mediate selected host resources.
- AI agent: unprivileged; tools individually granted and audited.
- Plugins/MCP servers: separate processes or containers with declared capabilities; untrusted until evaluated and explicitly enabled.
- External model providers: receive only the data the user has chosen to send; network transfer is surfaced and configurable.

### 5.4 Dependency direction

The kernel does not depend on Fenestra desktop services. System services may depend on kernel interfaces and base user space. Desktop shell and applications depend on documented services and portals. The AI agent depends on tool contracts and the policy broker; the broker does not depend on model output. Plugins cannot call privileged interfaces directly.

### 5.5 Non-goals and compatibility

Fenestra may provide familiar workflows such as a launcher, taskbar, window snapping, file manager, settings centre, notifications and desktop search. It MUST use original Fenestra branding, icons, artwork and interaction details. It must respect third-party copyrights, trademarks, licences and upstream contribution rules. Windows application support is a separately scoped compatibility project and is not implied by desktop similarity.

## 6. Dependencies and interfaces

Primary dependencies: Ubuntu/Kubuntu base, Linux kernel, systemd, KDE Plasma/KWin, Qt, Wayland, D-Bus, Polkit, NetworkManager, PipeWire, Flatpak, xdg-desktop-portal, AppArmor, QEMU and Dafny. Exact versions are locked in the build manifest after compatibility testing.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-ARCH-OQ-001 | Which exact Ubuntu package snapshot is frozen for the first image? | Reproducibility and support | Build | Build prototype |
| WUN-ARCH-OQ-002 | Which open-source agent framework meets sandbox and HITL requirements? | AI architecture | AI subsystem | Threat-model review |
| WUN-ARCH-OQ-003 | Which components require Fenestra forks instead of configuration/plugins? | Maintenance burden | Architecture | Integration spike |
| WUN-ARCH-OQ-004 | Which maintainer-provided laptop/browser-control code and browser interfaces satisfy the AI command-plane contract? | AI integration and security | Architecture/AI | Code audit and browser integration prototype |

## 8. Verification and acceptance

Architecture acceptance requires: reviewed component diagram; privilege and trust-boundary diagram; IPC catalogue; upstream dependency and licence inventory; traceability from every Must requirement to a test, inspection, or formal model; and no unresolved critical trust-boundary issue.

## 9. Related documents

- [Build](../Build/specification.md)
- [Security](../Security/specification.md)
- [AI control plane](../AI/specification.md)
- [Services](../Services/specification.md)
- [UI](../UI/specification.md)
- [Formal verification](../Formal-Verification/specification.md)
- [Roadmap](../Roadmap/phase-plan.md)

## 11. Platform capability and compatibility requirements

The [capability and compatibility matrix](../Compatibility/feature-coverage-matrix.md) is the normative inventory of user-visible product scope. Every matrix capability must map to an owner and a maintained upstream or Fenestra subsystem. The matrix distinguishes Fenestra-owned work from inherited upstream functionality, conditional support and explicit non-goals.

### Additional architecture requirements

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-ARCH-008 | The product MUST maintain a capability-to-subsystem-to-test trace for every MUST item in the capability matrix. | Must | Generated or reviewed traceability report |
| WUN-ARCH-009 | Every inherited capability MUST identify its upstream project/package boundary, version policy, configuration owner and compatibility test. | Must | Dependency inventory and release audit |
| WUN-ARCH-010 | Installation, local identity/session management, accessibility and device lifecycle MUST have explicit subsystem ownership and interfaces. | Must | Architecture/interface review |
| WUN-ARCH-011 | Windows application/API/driver compatibility MUST remain a separately scoped optional project and MUST NOT be implied by a Windows-inspired desktop workflow. | Must | Compatibility review |
| WUN-ARCH-012 | Cross-subsystem feature changes MUST update the capability matrix and all affected specifications in the same change or coordinated reviewed changes. | Must | PR traceability check |

The platform's goal is a comprehensive alternative at the user-workflow level. It does not promise Windows source, Win32/COM/WinRT native API equivalence, Windows kernel-driver compatibility, or identical internal implementation. The initial supported hardware and software matrix must be published and maintained by release.

## 12. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial architecture baseline | Proposed |
| 0.1.1 | 2026-12-30 | Project maintainer | Added product capability traceability and compatibility boundary | Proposed |
| 0.1.2 | 2026-12-31 | Project maintainer | Added explicit full-laptop and selected-browser AI adapter boundaries | Proposed |
| 0.1.3 | 2026-12-31 | Project maintainer | Added the two-language Fenestra interaction and FCL execution boundary | Proposed |
