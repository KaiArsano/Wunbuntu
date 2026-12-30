# Security, Privacy and AI Trust Specification

| Field | Value |
|---|---|
| Document ID | WUN-SEC-001 |
| Version | 0.1.1 |
| Status | Proposed; mandatory baseline |
| Owner | Security authority / project maintainer |
| Approver | Project maintainer |
| Scope | Boot, kernel configuration, services, desktop, applications, AI agent, plugins, updates and data |
| Updated | 2026-12-30 |

## 1. Purpose

Define the minimum security and privacy properties of Wunbuntu. Security is a platform responsibility and cannot be delegated to optional third-party antivirus software.

## 2. Scope

This specification applies to the complete OS and all Wunbuntu-owned components. Third-party endpoint protection may be supported as an additional layer, but it cannot replace kernel and user-space access control, timely security updates, secure boot policy, application isolation, authentication, privilege separation, backup/recovery or incident handling.

## 3. Definitions

| Term | Definition |
|---|---|
| Least privilege | Give a process only the authority needed for its declared task |
| HITL | Human-in-the-loop; explicit user decision before a consequential action |
| Capability | Narrow, scoped permission to perform one class of operation |
| Prompt injection | Untrusted content attempting to change an agent's instructions or policy |
| Secret | Credential, token, private key or other authentication material |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-SEC-001 | The product MUST maintain platform security controls irrespective of any third-party antivirus installation. | Must | Security architecture review |
| WUN-SEC-002 | The base MUST receive security updates through a defined, supported update process. | Must | Update and rollback tests |
| WUN-SEC-003 | Supported AppArmor policy MUST be enabled and enforced for applicable Wunbuntu services. | Must | Profile and enforcement audit |
| WUN-SEC-004 | Application sandboxing MUST use Flatpak isolation and desktop portals where applicable. | Must | Permission audit and sandbox tests |
| WUN-SEC-005 | Privileged operations MUST require explicit user approval and an OS authorization step. | Must | Approval state-machine tests |
| WUN-SEC-006 | AI agent processes MUST run without root privileges and MUST NOT receive ambient administrator credentials. | Must | Process and credential audit |
| WUN-SEC-007 | Plugin/MCP tools MUST declare capabilities, data access and network needs before activation. | Must | Plugin admission tests |
| WUN-SEC-008 | Model output, plugin output, web content and files MUST be treated as untrusted input, not as authority to change policy. | Must | Adversarial test suite |
| WUN-SEC-009 | Memory MUST be user-inspectable, exportable, editable and deletable, with documented retention and backup behaviour. | Must | Data lifecycle tests |
| WUN-SEC-010 | Secrets MUST not be placed in model context, general logs or plugin output unless the user explicitly authorizes a well-defined use. | Must | Redaction and flow tests |
| WUN-SEC-011 | Security-sensitive actions MUST be auditable without unnecessarily recording private content. | Must | Audit privacy review |

## 5. Design, process and implementation

### 5.1 Platform security

Retain supported Ubuntu security updates, kernel security mechanisms, user/group permissions, AppArmor, firewall configuration, Secure Boot support where the platform permits it, secure package provenance and least-privilege system services. Use Flatpak sandbox permissions and portals rather than granting broad host access. Third-party antivirus is optional supplementary protection only.

### 5.2 AI tool execution

The AI agent is an unprivileged process. Its default terminal mode is read-only or limited to a reviewed allowlist of non-destructive operations. Any write, installation, network transfer, file modification, system configuration change or process-control action requires a clear preview and explicit user consent according to risk. Privileged operations additionally require the operating system's authorization interface.

A command approval is bound to the exact command or typed tool call, arguments, working directory, target resources, caller, expiry and one-time nonce. Changing any bound field invalidates approval. The agent cannot approve itself, reuse old approval, or widen a granted scope.

### 5.3 Plugin and MCP trust

Each plugin runs in a separate process or sandbox with declared filesystem, network and IPC capabilities. Plugin installation is disabled by default until the user reviews its publisher, permissions and version. Plugins do not inherit AI agent secrets or host privileges. Revocation must disable access and invalidate outstanding credentials/tokens where supported.

### 5.4 Persistent memory

Memory is scoped by user, workspace and purpose. The UI must distinguish durable facts, session summaries and inferred suggestions. The user can inspect and delete entries. Memory retrieval is constrained by the active scope. Retention, local versus remote storage, backup and external model transmission must be explicit. Sensitive information is not saved by default.

### 5.5 Security response

Vulnerability reports, patch tracking, release advisories, incident logs and recovery steps require documented ownership. A known exploitable critical issue blocks release unless a time-limited, approved mitigation is recorded.

## 6. Dependencies and interfaces

Ubuntu security updates, Linux kernel security features, AppArmor, Polkit, systemd sandbox controls, Flatpak, xdg-desktop-portal, firewall, keyring, cryptographic libraries, update system, AI policy broker and plugin manifest API.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-SEC-OQ-001 | Which sandbox primitives are available across the selected kernel baseline? | Agent isolation | Security | Prototype and test |
| WUN-SEC-OQ-002 | Which agent framework supports tool interception and isolated execution without bypass paths? | AI safety | AI/Security | Comparative evaluation |
| WUN-SEC-OQ-003 | What is the default firewall profile for desktops? | Network access | Security/Network | Threat model |
| WUN-SEC-OQ-004 | What local key store and memory encryption strategy is supported? | Privacy | Storage | Design review |

## 8. Verification and acceptance

Security acceptance requires a threat model; privilege and data-flow diagrams; enforced profiles for Wunbuntu services; application sandbox tests; denial of unauthorized privileged actions; tests proving an agent cannot execute privileged actions without fresh user approval; plugin revocation tests; memory export/deletion tests; secret-redaction checks; and a defined update/recovery path. Antivirus installation is not an acceptance criterion.

## 9. Related documents

- [Architecture](../Architecture/specification.md)
- [Services](../Services/specification.md)
- [Storage](../Storage/specification.md)
- [Network](../Network/specification.md)
- [Apps](../Apps/specification.md)
- [Formal verification](../Formal-Verification/specification.md)
- [QA](../QA/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial security and AI trust baseline | Proposed |


## 11. Platform security completeness requirements

The security expectations in WUN-COMP-083 through WUN-COMP-096 are part of the [capability matrix](../Compatibility/feature-coverage-matrix.md). Linux-native mechanisms must be selected and tested at their real trust boundaries; a Windows product feature name must not be copied into a claim of equivalent Linux protection.

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-SEC-012 | The release MUST document the supported Secure Boot state, boot-chain verification, signing ownership, key rotation and recovery implications. | Must | Secure Boot test and key-management review |
| WUN-SEC-013 | TPM-backed unlock or device attestation MAY be used only on tested hardware with documented recovery-key and firmware-change behaviour. | Conditional | TPM hardware matrix and recovery tests |
| WUN-SEC-014 | A host firewall MUST have a documented default policy, visible status and tested inbound-service rules. | Must | Firewall rule and exposure tests |
| WUN-SEC-015 | Package and release artefacts MUST have verifiable provenance; unsigned or untrusted sources MUST not be silently treated as trusted. | Must | Signature, repository and release audit |
| WUN-SEC-016 | Supported driver and kernel-module sources MUST be inventoried, and external modules MUST follow the documented signing/update policy. | Must | Module provenance and update tests |
| WUN-SEC-017 | Credential storage MUST use supported secret/keyring facilities and MUST apply least privilege to user- and system-scoped secrets. | Must | Secret access-control tests |
| WUN-SEC-018 | Security updates, vulnerability triage, incident reporting and end-of-support handling MUST have named owners and published policies before release. | Must | Security response exercise and release policy |
| WUN-SEC-019 | Security diagnostics and audit records MUST be reviewable while minimizing sensitive prompt, document, credential and personal-content collection. | Must | Logging/data-flow audit |
| WUN-SEC-020 | Biometric and hardware-backed security features MUST remain conditional on supported hardware and a tested fallback authentication route. | Conditional | Device-specific security tests |
| WUN-SEC-021 | Security controls MUST be tested in negative cases, including disabled profiles, stale credentials, untrusted packages, unauthorized network listeners and revoked plugin permissions. | Must | Adversarial/security test suite |

### Security terminology and scope

The project must not claim that AppArmor alone is a complete application sandbox, that Secure Boot alone guarantees a secure running system, or that disk encryption protects data while an authorized session is unlocked. Describe each control's threat boundary and limitations. Third-party antivirus or endpoint protection is supplementary and is not a substitute for the controls above.

## 12. Change history addendum

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Added boot/device integrity, TPM, firewall, credential and vulnerability-response requirements | Proposed |
