# Desktop UI/UX and Session Specification

| Field | Value |
|---|---|
| Document ID | WUN-UI-001 |
| Version | 0.1.2 |
| Status | Proposed |
| Owner | Desktop experience |
| Approver | Project maintainer |
| Scope | Login, Wayland session, shell, windows, settings, accessibility and desktop interaction |
| Updated | 2026-12-30 |

## 1. Purpose

Create a coherent desktop that feels familiar to Windows users while remaining an original, configurable Linux desktop with strong KDE integration.

## 2. Scope

The initial desktop is based on KDE Plasma 6 on Wayland, distributed through the selected Kubuntu LTS package baseline. Wunbuntu's work is configuration, original theme/assets, shell layout, selected first-party utilities and integration. It is not a replacement compositor or a wholesale fork of Plasma.

## 3. Definitions

| Term | Definition |
|---|---|
| Shell | Desktop panel, launcher, system tray, overview and session surfaces |
| Compositor | Component that manages windows and display composition |
| Wayland | Display protocol used by the desktop session |
| Portal | User-mediated interface for selected host resources |
| AI command | A typed, schema-validated request to an explicitly registered Wunbuntu OS capability |
| Command catalogue | The versioned set of OS capability commands that the AI is permitted to request |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-UI-001 | The default desktop MUST provide a discoverable application launcher and taskbar/panel. | Must | UX acceptance tests |
| WUN-UI-002 | The desktop MUST support movable/resizable windows, keyboard navigation and common window snapping workflows. | Must | Interaction tests |
| WUN-UI-003 | Settings MUST expose network, display, audio, devices, accessibility, accounts, applications, updates and privacy controls. | Must | Settings coverage review |
| WUN-UI-004 | Wunbuntu branding, icons, artwork and visual assets MUST be original or appropriately licensed. | Must | Asset provenance audit |
| WUN-UI-005 | Core workflows MUST be usable without the AI assistant or network access. | Must | Offline usability test |
| WUN-UI-006 | Accessibility MUST include keyboard operation, screen reader compatibility, scaling, contrast and reduced-motion support. | Must | Accessibility audit |
| WUN-UI-007 | Login and desktop startup MUST remain usable when optional AI components fail. | Must | Failure isolation test |

## 5. Design, process and implementation

Use Plasma/KWin/Wayland and the Qt/KDE ecosystem. Prefer Qt Quick and Kirigami for new KDE-integrated interfaces where suitable; use Qt Widgets for traditional desktop utilities where it is the better fit. QML may be used as declarative UI glue. Rust is used for business logic and services behind stable interfaces; C++ is used where direct KDE/Qt integration is necessary.

The visual direction may include a bottom panel, app launcher, pinned applications, notification area, quick settings, window snapping, desktop search, file manager and a unified settings application. These are functional inspirations, not permission to copy proprietary Windows assets or reproduce exact proprietary artwork.

The shell should expose an unobtrusive AI entry point, status and approval dialog. AI controls must be visually distinguishable from normal system prompts. Approval dialogs show exact requested action, target, scope and potential effect.

### AI command-control surface

Wunbuntu MUST provide a text-first AI command interface through which a user can request operations across the full set of supported operating-system capabilities. Users may express a request in ordinary language or use documented command syntax; the AI translates the request into typed, schema-validated commands from the versioned command catalogue.

The AI's control path into the operating system MUST be command-based and MUST use only registered capability interfaces. The AI MUST NOT control the desktop by simulating mouse or keyboard input, scraping the screen, automating arbitrary GUI interactions, or issuing unrestricted shell commands. The command interface may present previews, approval prompts, progress and results, but those visual elements do not grant the AI a separate GUI-control path.

"Control the entire OS" means that the command catalogue should cover every supported Wunbuntu subsystem for which a reviewed and authorized operation is exposed, including applicable settings, applications, files, users and sessions, devices, networking, storage, services, updates, recovery and diagnostics. It does NOT mean unrestricted access to every internal OS operation, a general-purpose root shell, bypass of OS permissions, or authority to change protected kernel/firmware components or perform unsupported operations. A capability that has no approved command interface is not controllable by the AI.

Commands must be validated and authorized by trusted Wunbuntu services independently of model output. The interface must show the exact operation, target resources, requested scope and material effects before a consequential action. Privileged, destructive, security-sensitive, persistent configuration, installation, and external-data-transfer operations require fresh, explicit approval through the OS authorization flow. Approval applies only to the exact command, arguments, target and bounded scope shown; it cannot be widened or reused by the AI.

The command surface must show command status and results, distinguish proposed, awaiting approval, running, completed, denied, cancelled and failed states, and explain failures without claiming that an operation succeeded when it did not. Where supported, it should provide a cancellation path and identify available recovery or rollback options.

## 6. Dependencies and interfaces

KDE Plasma, KWin, Wayland, Qt 6, KDE Frameworks, Kirigami, display manager, xdg-desktop-portal, PipeWire, NetworkManager, accessibility services and Wunbuntu service APIs.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-UI-OQ-001 | Which Plasma components are configured versus replaced by Wunbuntu components? | Maintenance | UI | Interactive prototype |
| WUN-UI-OQ-002 | Which first-party file manager and settings capabilities are custom? | Scope | UI/Apps | Product review |
| WUN-UI-OQ-003 | What low-end hardware performance targets are required? | Visual effects | QA | Hardware profile |

## 8. Verification and acceptance

Test desktop launch, logout, sleep/resume, multi-monitor use, keyboard-only navigation, window management, touchpad input, display scaling, accessibility, notifications, application launching and AI approval flows. Test at least one low-resource device profile and a clean QEMU session.

AI command-control acceptance additionally requires a command-to-capability trace across every supported subsystem exposed to the agent; positive and negative schema-validation tests; proof that unregistered operations and arbitrary shell commands are denied; proof that AI-originated GUI automation paths are absent; exact-action approval, expiry and replay-resistance tests; command-history and status tests; and failure/cancellation/recovery tests. The AI must not gain additional authority when plugins, models, network access or external content are available.

## 9. Related documents

- [Architecture](../Architecture/specification.md)
- [Runtime](../Runtime/specification.md)
- [Services](../Services/specification.md)
- [Security](../Security/specification.md)
- [Apps](../Apps/specification.md)
- [QA](../QA/specification.md)

## 11. Feature-completeness requirements

The UI must implement the user workflows identified by WUN-COMP-011 through WUN-COMP-037 in the [capability matrix](../Compatibility/feature-coverage-matrix.md). These requirements describe outcomes and must be realized through supported Plasma/KWin/Wayland capabilities wherever possible.

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-UI-008 | The default shell MUST provide a discoverable launcher, persistent panel, pinned apps, status area and quick controls. | Must | First-login UX and interaction tests |
| WUN-UI-009 | Window management MUST cover snapping/tiling, keyboard task switching, previews, workspace creation/switching and multi-monitor placement. | Must | Scripted interaction suite on supported displays |
| WUN-UI-010 | Common file workflows MUST be reachable through the file manager, including removable media, common file operations, file properties and supported archive operations. | Must | File workflow usability tests |
| WUN-UI-011 | Desktop search MUST distinguish application, file and settings results and expose indexing/privacy controls. | Must | Search scope, permission and index tests |
| WUN-UI-012 | Notifications, quiet mode, history and clipboard history MUST expose controls for clearing, disabling and limiting sensitive content where supported. | Must/Should | Notification and clipboard privacy tests |
| WUN-UI-013 | Settings MUST provide a coherent entry point for display, audio, input, network, Bluetooth, power, accounts, applications, updates, privacy and accessibility. | Must | Settings-to-capability trace audit |
| WUN-UI-014 | Accessibility MUST be tested across installer, login, shell, settings and first-party apps for keyboard-only use, screen reader, scaling, contrast, reduced motion and touch/on-screen keyboard where applicable. | Must | Accessibility audit with supported stack matrix |
| WUN-UI-015 | Wunbuntu-owned visual assets MUST be original or properly licensed and MUST NOT reproduce Windows branding or protected assets. | Must | Asset provenance and licence audit |
| WUN-UI-016 | The desktop MUST remain usable when AI, network, widgets or other optional shell integrations fail. | Must | Fault-injection and offline usability tests |
| WUN-UI-017 | The UI MUST provide a text-first command interface through which users can request AI operations across every supported OS capability that has an approved command interface. | Must | UX tests and command-to-capability trace |
| WUN-UI-018 | AI-initiated OS control MUST occur only through typed, schema-validated commands in the versioned capability catalogue; the AI MUST NOT use simulated input, GUI automation, screen scraping or unrestricted shell commands. | Must | Interface audit, sandbox tests and negative tests |
| WUN-UI-019 | The command catalogue MUST cover all supported Wunbuntu subsystems for which reviewed operations are exposed, while denying unsupported, unregistered or policy-prohibited operations. | Must | Subsystem coverage and authorization tests |
| WUN-UI-020 | Before consequential or privileged operations, the UI MUST show the exact command, arguments, target, scope and material effects and obtain fresh explicit OS-mediated approval. | Must | Approval, expiry, replay and scope-binding tests |
| WUN-UI-021 | The command UI MUST expose command status, results, denials, failures and available cancellation or recovery paths without misrepresenting execution outcomes. | Must | State-transition, fault-injection and usability tests |

### Interaction and compatibility rules

- Plasma/KWin remains the default implementation platform; prefer configuration, supported extensions and small maintainable integrations over a desktop-shell fork.
- Feature parity is judged by successful user workflows, not identical appearance or internal Windows mechanisms.
- Each supported display/input/audio configuration is constrained by the hardware matrix; no universal device claim is permitted.
- AI prompts and approvals must be visually distinct from operating-system authentication and security prompts.
- Settings must not offer controls whose underlying subsystem or hardware capability is absent; unsupported controls must explain the limitation.
- The AI command interface is the only path by which the AI may initiate OS control; the human user retains ordinary desktop, keyboard and pointer control independently.

## 12. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial desktop UI specification | Proposed |
| 0.1.1 | 2026-12-30 | Project maintainer | Added desktop workflow, accessibility and capability-matrix requirements | Proposed |
| 0.1.2 | 2026-12-30 | Project maintainer | Specified AI command-only control across supported OS capabilities with strict authorization and UI safeguards | Proposed |
