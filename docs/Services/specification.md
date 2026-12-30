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


## 11. Desktop service and capability requirements

Services contribute to WUN-COMP-020 through WUN-COMP-022, WUN-COMP-026, WUN-COMP-040 through WUN-COMP-047, WUN-COMP-062 through WUN-COMP-065 and WUN-COMP-097 through WUN-COMP-104 in the [capability matrix](../Compatibility/feature-coverage-matrix.md).

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-SVC-007 | Wunbuntu-owned integrations for notifications, settings, application launch, file chooser, screenshots and printing MUST use documented desktop/portal APIs where supported. | Must | Portal/IPC integration tests |
| WUN-SVC-008 | Optional AI, cloud, telemetry, update-notifier and network-dependent services MUST NOT be hard dependencies for local login or core desktop use. | Must | Dependency graph and offline boot tests |
| WUN-SVC-009 | Service discovery and health reporting MUST distinguish required base services from optional integrations and identify actionable failures. | Should | Service fault-injection tests |
| WUN-SVC-010 | A service exposing remote access, file sharing, device access or scheduled execution MUST document its default enablement, identity, listening interfaces, authorization and revocation path. | Must | Exposure and authorization audit |
| WUN-SVC-011 | Wunbuntu-owned services MUST declare supported API versioning, error semantics, timeouts and restart/recovery behaviour. | Must | Contract test suite |
| WUN-SVC-012 | Session-facing services MUST respect user/session boundaries and MUST NOT leak one user's private state or AI memory to another session. | Must | Multi-user isolation tests |

The service catalogue must explicitly identify which components are inherited from Ubuntu/Kubuntu and which are Wunbuntu-owned. A desktop feature that is implemented by a KDE or Ubuntu component should be integrated through its supported interface rather than duplicated by a new daemon.

## 12. Change history addendum

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Added desktop integration, offline service and lifecycle requirements | Proposed |
