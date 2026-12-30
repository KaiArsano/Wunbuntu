# User-Space Runtime Specification

| Field | Value |
|---|---|
| Document ID | WUN-RUNTIME-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Platform engineering |
| Approver | Project maintainer |
| Scope | Base user-space libraries, process startup and session runtime |
| Updated | 2026-12-30 |

## 1. Purpose

Define the user-space foundation on which system services, desktop sessions and applications execute.

## 2. Scope

Use the user-space runtime supplied and maintained by the chosen Ubuntu base: glibc or the release-supported libc choice, core utilities, systemd, PAM, user-session infrastructure and distribution package management. Wunbuntu does not develop a replacement C library, dynamic linker, shell or process runtime in the initial product.

## 3. Definitions

| Term | Definition |
|---|---|
| User space | Processes and libraries executing outside kernel mode |
| Session | A user's authenticated desktop and associated processes |
| Runtime dependency | A shared library, service or ABI required by a program |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-RUNTIME-001 | The base runtime MUST remain compatible with the selected Ubuntu release package ABI. | Must | Package and ABI checks |
| WUN-RUNTIME-002 | Wunbuntu services MUST declare runtime dependencies and service identities. | Must | Package/unit review |
| WUN-RUNTIME-003 | User applications MUST NOT require root for ordinary session operation. | Must | Integration tests |
| WUN-RUNTIME-004 | Session startup failures MUST be isolated and logged without exposing secrets. | Must | Fault injection |
| WUN-RUNTIME-005 | Custom runtime replacements MUST require an architecture decision and compatibility test plan. | Must | ADR review |

## 5. Design, process and implementation

Use the distribution's runtime and process model. Wunbuntu-owned system daemons and core policy services are implemented primarily in Rust. C/C++ is used where required by Linux, Qt/KDE or mature libraries. Existing user tools remain available; Wunbuntu may provide a user-friendly terminal, settings UI and shell integration without replacing POSIX interfaces.

Processes are started by systemd or the user-session service manager. Service units declare dependencies, restart policies, filesystem access and hardening options. Desktop applications are not started as privileged services. User session startup must not block on optional AI or network services.

## 6. Dependencies and interfaces

Ubuntu base packages, systemd, PAM, D-Bus, libc, display manager, Wayland session, KDE Plasma, Qt/KDE libraries and Flatpak runtime.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-RUNTIME-OQ-001 | Which base package set is the minimum supported install? | Image size and memory | Runtime/Build | First rootfs build |
| WUN-RUNTIME-OQ-002 | Which login/display manager is retained from the selected base? | Login and session integration | UI | UX prototype |

## 8. Verification and acceptance

Verify clean boot to login, user session creation, process isolation, service restart behaviour, dependency closure and application launch without root. Base runtime updates must pass the regression suite.

## 9. Related documents

- [Kernel](../Kernel/specification.md)
- [Services](../Services/specification.md)
- [UI](../UI/specification.md)
- [Apps](../Apps/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial runtime specification | Proposed |
