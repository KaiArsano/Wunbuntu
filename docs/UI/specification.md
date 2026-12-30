# Desktop UI/UX and Session Specification

| Field | Value |
|---|---|
| Document ID | WUN-UI-001 |
| Version | 0.1.0 |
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

## 9. Related documents

- [Architecture](../Architecture/specification.md)
- [Runtime](../Runtime/specification.md)
- [Services](../Services/specification.md)
- [Security](../Security/specification.md)
- [Apps](../Apps/specification.md)
- [QA](../QA/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial desktop UI specification | Proposed |
