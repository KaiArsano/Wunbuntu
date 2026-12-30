# System Services and IPC Specification

| Field | Value |
|---|---|
| Document ID | WUN-SVC-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Platform services engineering |
| Approver | Project maintainer |
| Scope | System daemons, user-session services and service-to-service communication |
| Updated | 2026-12-30 |

## 1. Purpose

Define the system services that connect the Linux base, desktop session, policy controls and Wunbuntu-specific features.

## 2. Scope

Services include Wunbuntu settings integration, update status, health reporting, optional AI orchestration, approval brokering and desktop integration. Mature base services such as systemd, D-Bus, NetworkManager, PipeWire, Polkit and portal services are reused rather than reimplemented.

## 3. Definitions

| Term | Definition |
|---|---|
| Daemon | Long-running background process |
| D-Bus | Message bus for local process communication |
| Polkit | Authorization framework for privileged system actions |
| Broker | Service that validates and mediates constrained requests |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-SVC-001 | Every Wunbuntu daemon MUST have a documented purpose, identity, API and restart policy. | Must | Service inventory |
| WUN-SVC-002 | IPC endpoints MUST authenticate callers and validate message schemas. | Must | Contract and negative tests |
| WUN-SVC-003 | No service may expose an unauthenticated arbitrary-command endpoint. | Must | IPC security tests |
| WUN-SVC-004 | Privileged actions MUST use a narrow broker and operating-system authorization flow. | Must | Approval tests and model |
| WUN-SVC-005 | Optional services MUST NOT block basic login or offline desktop use. | Should | Boot performance tests |
| WUN-SVC-006 | Logs MUST be structured and redact credentials, tokens and sensitive prompt content by default. | Must | Logging tests |

## 5. Design, process and implementation

Use systemd for service lifecycle and D-Bus or another documented local IPC mechanism where appropriate. Prefer typed, versioned interfaces. Rust is the default for Wunbuntu-owned daemons. A privileged service must be deliberately small, avoid parsing arbitrary shell text, validate every argument, and expose only specific operations.

The AI service runs with a normal user identity. Its tools are implemented as isolated capabilities. A separate approval broker verifies an approval token bound to user, exact action, exact target, argument digest, expiry and single-use status. The broker invokes a fixed system operation through Polkit or a narrow helper; it never interprets free-form model output as an executable command.

## 6. Dependencies and interfaces

systemd, D-Bus, Polkit, AppArmor, user/session identity, logging, key storage, desktop portals, AI service and package/update services.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-SVC-OQ-001 | Which service contracts need D-Bus versus local Unix sockets? | API design | Services | Interface design |
| WUN-SVC-OQ-002 | Which AI framework can operate behind this interface without receiving ambient host access? | AI integration | AI | Security evaluation |

## 8. Verification and acceptance

Test service identity and permissions, D-Bus/IPC access control, malformed messages, service crash/restart, unavailable dependencies, offline operation, log redaction and every approval state transition. No privileged endpoint may execute arbitrary caller-supplied shell text.

## 9. Related documents

- [Architecture](../Architecture/specification.md)
- [Security](../Security/specification.md)
- [Formal verification](../Formal-Verification/specification.md)
- [Admin](../Admin/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial services and IPC specification | Proposed |
