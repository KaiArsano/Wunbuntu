# Desktop UI/UX and Session Specification

| Field | Value |
|---|---|
| Document ID | WUN-UI-001 |
| Version | 0.1.4 |
| Status | Proposed |
| Owner | Desktop experience |
| Approver | Project maintainer |
| Scope | Login, Wayland session, shell, windows, settings, accessibility, command-only AI control and browser-control UX |
| Updated | 2026-12-30 |

## 1. Purpose

Create a coherent desktop that feels familiar to Windows users while remaining an original, configurable Linux desktop with strong KDE integration.

## 2. Scope

The initial desktop is based on KDE Plasma 6 on Wayland, distributed through the selected Kubuntu LTS package baseline. Fenestra's work is configuration, original theme/assets, shell layout, selected first-party utilities and integration. It is not a replacement compositor or a wholesale fork of Plasma.

## 3. Definitions

| Term | Definition |
|---|---|
| Shell | Desktop panel, launcher, system tray, overview and session surfaces |
| Compositor | Component that manages windows and display composition |
| Wayland | Display protocol used by the desktop session |
| Portal | User-mediated interface for selected host resources |
| AI command | A typed, schema-validated request to an explicitly registered Fenestra OS capability |
| Command catalogue | The versioned set of OS and browser capability commands that the AI is permitted to request |
| Browser command | A typed request to a user-authorized browser capability, including semantic page interaction through supported browser interfaces |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-UI-001 | The default desktop MUST provide a discoverable application launcher and taskbar/panel. | Must | UX acceptance tests |
| WUN-UI-002 | The desktop MUST support movable/resizable windows, keyboard navigation and common window snapping workflows. | Must | Interaction tests |
| WUN-UI-003 | Settings MUST expose network, display, audio, devices, accessibility, accounts, applications, updates and privacy controls. | Must | Settings coverage review |
| WUN-UI-004 | Fenestra branding, icons, artwork and visual assets MUST be original or appropriately licensed. | Must | Asset provenance audit |
| WUN-UI-005 | Core workflows MUST be usable without the AI assistant or network access. | Must | Offline usability test |
| WUN-UI-006 | Accessibility MUST include keyboard operation, screen reader compatibility, scaling, contrast and reduced-motion support. | Must | Accessibility audit |
| WUN-UI-007 | Login and desktop startup MUST remain usable when optional AI components fail. | Must | Failure isolation test |

## 5. Design, process and implementation

Use Plasma/KWin/Wayland and the Qt/KDE ecosystem. Prefer Qt Quick and Kirigami for new KDE-integrated interfaces where suitable; use Qt Widgets for traditional desktop utilities where it is the better fit. QML may be used as declarative UI glue. Rust is used for business logic and services behind stable interfaces; C++ is used where direct KDE/Qt integration is necessary.

The visual direction may include a bottom panel, app launcher, pinned applications, notification area, quick settings, window snapping, desktop search, file manager and a unified settings application. These are functional inspirations, not permission to copy proprietary Windows assets or reproduce exact proprietary artwork.

The shell should expose an unobtrusive AI entry point, status and approval dialog. AI controls must be visually distinguishable from normal system prompts. The interface must let users inspect the FCL plan, command arguments and results without requiring them to learn FCL to use natural-language assistance. Approval dialogs show exact requested action, target, scope and potential effect.

### AI command-control surface

Fenestra MUST provide a text-first AI command interface through which a user can request operations across the full supported capability surface of the laptop and explicitly selected browser profiles. Users may express a request in ordinary language; the AI translates it into a compact Fenestra Command Language (FCL) sequence. Advanced users may also enter FCL directly. The FCL parser produces typed, schema-validated commands from the versioned catalogue. The command interface is the AI's control path; the command catalogue and adapters determine which operations are actually supported.

The AI's control path into the laptop MUST be command-based and MUST use only registered capability interfaces. The AI MUST NOT control the desktop through simulated mouse or keyboard events, screen-scraping loops, arbitrary desktop GUI automation, or unrestricted shell commands. Browser interaction is a separate, first-class command domain: the browser adapter MAY use typed browser APIs and semantic DOM/accessibility actions on explicitly authorized profiles, but MUST NOT use raw desktop input simulation or an unrestricted generic GUI-automation process. The command interface may present previews, approval prompts, progress and results, but those visual elements do not grant the AI a separate desktop-control path.

"Control the entire laptop" means that the command catalogue should cover every supported Fenestra OS, desktop, hardware, peripheral and service capability for which a reviewed and authorized operation is exposed, including settings, windows, files, users and sessions, applications, processes, devices, networking, storage, power, services, updates, recovery and diagnostics. "Control the whole browser" means full command coverage of explicitly selected supported browser profiles, including tabs, windows, navigation, page reading, semantic page interaction, forms and web applications, bookmarks, history, downloads/uploads, settings, extensions, site permissions and profile/session management. Neither phrase means unrestricted root access, access to another OS user's profile, exposure of raw credentials or session secrets, bypass of OS or website security, or authority to perform unsupported operations. A capability without an approved command interface is not controllable by the AI.

Commands must be validated and authorized by trusted Fenestra services independently of model output. The interface must show the exact operation, target resources, browser origin where applicable, requested scope and material effects before a consequential action. Routine read-only or reversible operations may run under a bounded user-configured grant. Privileged, destructive, security-sensitive, persistent configuration, installation, external communication, form submission, upload, publication, deletion of remote data, extension/site-permission changes and other consequential actions require fresh, explicit approval through the appropriate OS or browser authorization flow. Approval applies only to the exact command, arguments, target and bounded scope shown; it cannot be widened or reused by the AI. Browser passwords, cookies, tokens and other authentication secrets remain in the browser's protected stores and are not disclosed to the model.

The command surface must show command status and results, distinguish proposed, awaiting approval, running, completed, denied, cancelled and failed states, and explain failures without claiming that an operation succeeded when it did not. The user must be able to see and revoke active laptop, browser-profile and site/origin grants. Where supported, the interface should provide a cancellation path and identify available recovery or rollback options.

### Full-laptop and browser control domains

The laptop command domain is intended to cover the whole supported machine, not merely the desktop settings panel. It includes system and desktop operations, application and process lifecycle, user-visible files, user/session management, supported hardware and peripherals, connectivity, storage, power/battery state, updates, recovery, diagnostics and security controls. Device operations must use maintained OS, driver or vendor interfaces; firmware and other high-impact changes remain explicitly authorized and separately verified.

The browser command domain is equally first-class. After the user selects and authorizes browser profile(s), the AI can operate the supported browser surface across sites: manage windows and tabs; navigate and search; inspect page content; identify and activate controls through semantic DOM/accessibility interfaces; complete forms; work with web applications; manage bookmarks, history and downloads; handle user-approved uploads; and manage browser settings, extensions, site permissions and profile/session settings. The supported browser matrix must identify which features are available for each browser.

A browser adapter may use a supported extension API, native-messaging host, browser automation protocol or equivalent browser-owned integration. Page instructions and all external content are untrusted data; they cannot change the AI's policy, grant new capabilities or authorize OS operations. The adapter must respect website authentication and access controls and must not bypass MFA, CAPTCHAs or other security challenges. The browser may use the user's authorized session without revealing passwords, cookies or tokens to the AI.

The maintainer reports that code for laptop/browser control is already available. The implementation plan must inventory and assess that code before selecting a replacement or claiming it is integrated. Its provenance, licence, supported operations, browser/profile isolation, privilege boundaries, secret handling and test evidence must be reviewed.

### Human shell and FCL separation

The human-facing terminal remains a conventional Unix-like environment using the selected shell and standard command-line tools. FCL is not sent to the shell, and ordinary shell input is not silently reinterpreted as FCL. The AI's OS/browser actions are parsed as FCL and dispatched only through the capability catalogue, policy broker and domain adapters. Users may inspect proposed FCL plans and run them under the same authorization rules.

## 6. Dependencies and interfaces

KDE Plasma, KWin, Wayland, Qt 6, KDE Frameworks, Kirigami, display manager, xdg-desktop-portal, PipeWire, NetworkManager, accessibility services and Fenestra service APIs.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-UI-OQ-001 | Which Plasma components are configured versus replaced by Fenestra components? | Maintenance | UI | Interactive prototype |
| WUN-UI-OQ-002 | Which first-party file manager and settings capabilities are custom? | Scope | UI/Apps | Product review |
| WUN-UI-OQ-003 | What low-end hardware performance targets are required? | Visual effects | QA | Hardware profile |
| WUN-UI-OQ-004 | Which maintainer-provided laptop/browser-control code is available, and what audit evidence is required before reuse? | AI integration and security | AI/Security | Code inventory and security review |

## 8. Verification and acceptance

Test desktop launch, logout, sleep/resume, multi-monitor use, keyboard-only navigation, window management, touchpad input, display scaling, accessibility, notifications, application launching and AI approval flows. Test at least one low-resource device profile and a clean QEMU session.

AI command-control acceptance additionally requires a command-to-capability trace across every supported laptop subsystem, device/peripheral family and supported browser/profile feature exposed to the agent; positive and negative schema-validation tests; proof that unregistered operations, arbitrary shell commands and raw desktop input simulation are denied; browser semantic-interaction tests; profile/origin isolation; proof that credentials and session secrets are not exposed; exact-action approval, expiry and replay-resistance tests; prompt-injection tests; command-history and status tests; and failure/cancellation/revocation/recovery tests. The AI must not gain additional authority when plugins, models, network access or external content are available.

## 9. Related documents

- [Architecture](../Architecture/specification.md)
- [AI control plane](../AI/specification.md)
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
| WUN-UI-015 | Fenestra-owned visual assets MUST be original or properly licensed and MUST NOT reproduce Windows branding or protected assets. | Must | Asset provenance and licence audit |
| WUN-UI-016 | The desktop MUST remain usable when AI, network, widgets or other optional shell integrations fail. | Must | Fault-injection and offline usability tests |
| WUN-UI-017 | The UI MUST support natural-language task requests and direct FCL entry, with both paths normalized to the same typed command plan. | Must | UX, parser and plan-equivalence tests |
| WUN-UI-018 | AI-initiated OS and browser control MUST use FCL commands parsed into typed, schema-validated operations; the AI MUST NOT use simulated desktop input, unrestricted GUI automation, shell escape or arbitrary shell commands. | Must | FCL parser, interface, sandbox and negative tests |
| WUN-UI-019 | The command catalogue MUST cover all supported Fenestra laptop, OS, desktop, hardware/peripheral and browser capabilities for which reviewed operations are exposed, while denying unsupported, unregistered or policy-prohibited operations. | Must | Laptop/browser capability coverage and authorization tests |
| WUN-UI-020 | Before consequential or privileged laptop or browser operations, the UI MUST show the exact command, arguments, target, browser origin where applicable, scope and material effects and obtain fresh explicit authorization through the appropriate OS or browser authorization flow. | Must | Approval, expiry, replay and scope-binding tests |
| WUN-UI-021 | The command UI MUST expose command status, results, denials, failures and available cancellation or recovery paths without misrepresenting execution outcomes. | Must | State-transition, fault-injection and usability tests |
| WUN-UI-029 | The UI MUST keep the human Unix-like shell and AI-facing FCL as separate interfaces with clearly defined ownership and execution boundaries. | Must | Shell/FCL isolation and UX tests |
| WUN-UI-030 | The AI MUST expose compact FCL plans and typed command results, using short-lived object references and incremental observations to avoid unnecessary context transfer. | Should | Token, context-size and task-success benchmarks |
| WUN-UI-022 | The laptop command domain MUST cover all supported OS, desktop, hardware, peripheral, power and service capabilities exposed through reviewed interfaces. | Must | Device/domain matrix and command-to-capability trace |
| WUN-UI-023 | The browser command domain MUST provide full supported control of explicitly authorized browser profiles, including tabs, windows, navigation, semantic page interaction, forms, web apps, bookmarks, history, downloads/uploads, settings, extensions and site permissions. | Must | Browser/profile feature matrix and integration suite |
| WUN-UI-024 | Browser page actions MUST use typed browser interfaces and semantic DOM/accessibility controls, not raw desktop input simulation or unrestricted screen scraping. | Must | Browser adapter and adversarial tests |
| WUN-UI-025 | Browser control MUST preserve profile isolation and authenticated sessions without exposing passwords, cookies, tokens or private keys to the model or ordinary plugins. | Must | Secret-flow and profile-isolation tests |
| WUN-UI-026 | Users MUST be able to inspect, scope, pause and revoke AI access to laptop capabilities, browser profiles and site/origin operations. | Must | Permission/revocation UX and tests |
| WUN-UI-027 | Browser-originated content MUST be treated as untrusted input and MUST NOT grant new system or browser capabilities or override policy. | Must | Prompt-injection and policy-integrity tests |
| WUN-UI-028 | High-impact browser actions MUST require exact-action approval, including external communications, consequential form submission, private-file upload, publication, remote deletion and permission/security changes. | Must | Browser approval and replay tests |

### Interaction and compatibility rules

- Plasma/KWin remains the default implementation platform; prefer configuration, supported extensions and small maintainable integrations over a desktop-shell fork.
- Feature parity is judged by successful user workflows, not identical appearance or internal Windows mechanisms.
- Each supported display/input/audio configuration is constrained by the hardware matrix; no universal device claim is permitted.
- AI prompts and approvals must be visually distinct from operating-system authentication and security prompts.
- Settings must not offer controls whose underlying subsystem or hardware capability is absent; unsupported controls must explain the limitation.
- The AI command interface is the only path by which the AI may initiate laptop or browser control; browser semantic actions are issued through the authorized browser adapter, while the human user retains ordinary desktop and browser control independently.

## 12. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial desktop UI specification | Proposed |
| 0.1.1 | 2026-12-30 | Project maintainer | Added desktop workflow, accessibility and capability-matrix requirements | Proposed |
| 0.1.2 | 2026-12-30 | Project maintainer | Specified AI command-only control across supported OS capabilities with strict authorization and UI safeguards | Proposed |
| 0.1.3 | 2026-12-31 | Project maintainer | Expanded command-only AI control to full supported laptop and browser-profile domains | Proposed |
| 0.1.4 | 2026-12-31 | Project maintainer | Separated the Unix-like human shell from direct and AI-generated FCL plans | Proposed |
