# Fenestra AI Control Plane Specification

| Field | Value |
|---|---|
| Document ID | WUN-AI-001 |
| Version | 0.1.1 |
| Status | Proposed |
| Owner | AI subsystem / project maintainer |
| Contributors | To be assigned |
| Approver | Project maintainer |
| Scope | Fenestra AI orchestration, full-laptop command control, browser control, memory, plugins and authorization |
| Created | 2026-12-31 |
| Updated | 2026-12-31 |

## 1. Purpose

Define Fenestra's AI-native execution model. People retain a conventional Unix-like shell and may also speak or type natural-language goals. The AI translates goals into compact, typed Fenestra Command Language (FCL) sequences, which invoke registered OS and browser capabilities. FCL is the AI's operational language; it is not a general-purpose shell or an alternate privilege system.

The intended experience is not limited to a settings chatbot. The user can express a goal in natural language; the AI compiles it into FCL; a parser and type checker produce a canonical command plan; trusted OS and browser adapters validate and execute only authorized operations; and the interface reports observable results.

## 2. Scope

### 2.1 Included

The AI control plane covers these domains, subject to actual hardware, upstream platform and integration support:

- **Whole-laptop and operating-system control:** system settings, desktop/window management, files and directories, applications and packages, processes, services, user/session operations, devices and peripherals, networking, storage, power and battery controls, updates, recovery, diagnostics and supported security controls.
- **Hardware and peripherals:** supported displays, brightness, audio, microphones, cameras, keyboards, pointing devices, Bluetooth, Wi-Fi, USB/removable devices, printers, scanners and other devices for which Fenestra exposes a reviewed interface.
- **Browser control:** the complete feature surface of user-selected supported browsers and profiles, including windows, tabs, navigation, page inspection, semantic interaction with web pages, forms, web applications, bookmarks, history, downloads, uploads, browser settings, extensions, site permissions and profile/session management.
- **Cross-domain workflows:** tasks that coordinate multiple approved laptop and browser commands, with the same policy checks applied to every operation.
- **User-controlled memory:** scoped, inspectable and deletable preferences and task context.
- **Extensibility:** isolated plugins and MCP-compatible tools that declare capabilities and cannot inherit unrestricted host access.

The phrase **entire laptop** means comprehensive coverage of the supported capabilities exposed by Fenestra's reviewed OS, desktop, device and service interfaces. The phrase **whole browser** means broad command coverage of a browser and profile explicitly selected by the user; it is not limited to a fixed set of websites or a small group of tab operations.

### 2.2 Excluded or separately gated

The AI does not receive a general-purpose root shell, unrestricted host filesystem access, ambient administrator credentials, direct kernel-memory access, an unrestricted ability to alter firmware or boot trust, or the ability to bypass OS or website security controls. These are not implied by comprehensive command coverage.

A hardware, firmware or privileged capability may be exposed only where the platform provides a supported, reviewed operation and the appropriate authorization and recovery path. Unsupported devices or operations must be reported as unavailable, not simulated or falsely claimed as completed.

Browser password stores, raw authentication cookies, refresh tokens, private keys and other secrets are not exposed to model context, plugins or general logs. The browser may use its own protected authenticated session for a user-approved task without disclosing the underlying secret material to the AI.

The AI remains optional. The laptop must remain operable through ordinary desktop and system interfaces when AI services, models, plugins or network connections are unavailable.

## 3. Definitions

| Term | Definition |
|---|---|
| AI command | A typed, schema-validated request for one registered OS or browser capability |
| Command catalogue | Versioned registry of commands, arguments, effects, required capabilities and authorization rules |
| Capability | A narrowly defined permission to perform a class of operations on specified resources |
| Domain adapter | An OS, desktop, device or browser component that implements reviewed commands |
| Policy broker | Trusted component that independently evaluates authority, scope, risk and approval |
| Browser profile | A browser-owned user environment containing settings, history, extensions and session state |
| Semantic browser action | An action against a page element or web resource identified through browser-supported DOM or accessibility interfaces, rather than simulated desktop input |
| Approval record | Evidence bound to the exact operation, arguments, resource, scope, user, expiry and one-time use |
| External side effect | An action that communicates with or changes data on a website, remote service or other external system |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-AI-001 | The product MUST provide a command-first interface accepting natural-language goals and documented command syntax. | Must | Command UX and intent-to-command tests |
| WUN-AI-002 | The AI MUST request OS operations only through typed, schema-validated commands in a versioned capability catalogue. | Must | Schema and interface contract tests |
| WUN-AI-003 | The catalogue MUST aim to cover every supported laptop capability exposed by reviewed Fenestra interfaces, including desktop, files, apps, processes, services, users, devices, networking, storage, power, updates, recovery and diagnostics. | Must | Capability-to-command traceability report |
| WUN-AI-004 | Hardware and peripheral operations MUST use supported OS, driver or vendor interfaces and MUST report unsupported functions accurately. | Must | Per-device integration and negative tests |
| WUN-AI-005 | The AI MUST NOT obtain unrestricted root access, ambient administrator credentials, arbitrary shell execution or policy-broker bypass paths. | Must | Privilege and sandbox audit |
| WUN-AI-006 | The product MUST provide a browser-control adapter for each browser/profile combination declared supported by the release. | Must | Browser compatibility matrix and integration tests |
| WUN-AI-007 | For an explicitly selected browser profile, the command catalogue MUST cover its supported windows, tabs, navigation, page inspection, semantic page interaction, forms, web applications, bookmarks, history, downloads, uploads, settings, extensions, site permissions and profile/session controls. | Must | Browser command coverage report |
| WUN-AI-008 | Browser page interaction MUST use typed browser commands and supported browser APIs, extension interfaces, native messaging or equivalent reviewed interfaces; it MUST NOT depend on raw desktop mouse/keyboard simulation or arbitrary screen-scraping loops. | Must | Adapter audit and negative tests |
| WUN-AI-009 | The browser adapter MAY inspect page structure and interact with page controls through browser-supported DOM or accessibility interfaces, subject to user grants, origin scope and policy. | Must | Semantic interaction and origin-isolation tests |
| WUN-AI-010 | Browser access MUST be limited to browser profiles explicitly selected and authorized by the user; it MUST NOT cross into another operating-system user's profile. | Must | Profile isolation and authorization tests |
| WUN-AI-011 | Browser authentication MUST remain inside the browser's protected credential/session mechanisms; raw passwords, cookies, tokens and private keys MUST NOT be exposed to the model or ordinary plugin/tool context. | Must | Secret-flow, memory and log-redaction tests |
| WUN-AI-012 | The user MUST be able to grant, inspect, scope, pause and revoke AI access to laptop and browser capabilities independently. | Must | Permission lifecycle and revocation tests |
| WUN-AI-013 | The broker MUST enforce capability, resource, user, process, browser-profile, origin and operation scopes independently of model output. | Must | Authorization matrix and adversarial tests |
| WUN-AI-014 | Routine read-only or reversible operations MAY run under a user-configured grant; consequential, destructive, privileged or externally visible operations MUST require fresh explicit approval. | Must | Risk-tier and approval-state tests |
| WUN-AI-015 | Approval MUST bind to the exact command, arguments, target, origin where applicable, data flow, scope, expiry and one-time nonce; any material change MUST invalidate it. | Must | Approval binding, expiry and replay tests |
| WUN-AI-016 | The UI MUST identify when an operation reads, changes, uploads, downloads, submits, deletes, publishes or shares user data and must show the target destination or service. | Must | Data-flow preview and UX tests |
| WUN-AI-017 | Web pages, documents, downloads, plugin output and external model output MUST be treated as untrusted data and MUST NOT alter system policy or grant capabilities. | Must | Prompt-injection and malicious-content suite |
| WUN-AI-018 | The browser adapter MUST respect website authentication, authorization, browser permission prompts and applicable security challenges; it MUST NOT bypass access controls, MFA, CAPTCHAs or site-enforced restrictions. | Must | Security and policy tests |
| WUN-AI-019 | High-impact browser actions, including sending communications, publishing, submitting consequential forms, uploading private files, deleting remote data, changing security settings or granting extension/site permissions, MUST receive exact-action approval. | Must | Browser action approval suite |
| WUN-AI-020 | Installation, removal, permission changes, security-policy changes, disk operations, user/account changes, firmware operations and other high-impact laptop actions MUST use OS authorization and explicit approval appropriate to their risk. | Must | Privileged-operation tests |
| WUN-AI-021 | The command interface MUST expose proposed, awaiting approval, running, completed, denied, cancelled and failed states, with truthful results and recovery information where available. | Must | State-transition and fault-injection tests |
| WUN-AI-022 | The user MUST have a visible stop control and a way to revoke active command, plugin, browser-profile and domain grants; revocation MUST prevent new work and cancel active work where safely possible. | Must | Cancellation and revocation tests |
| WUN-AI-023 | Audit records MUST identify the operation, actor, capability, target class, approval and outcome while minimizing capture of page content, file contents, credentials and personal data. | Must | Audit privacy review |
| WUN-AI-024 | Memory MUST be user-inspectable, editable, exportable and deletable, with explicit scope and retention; private browser content and credentials MUST NOT be saved by default. | Must | Memory lifecycle and secret-exclusion tests |
| WUN-AI-025 | Plugins MUST run with declared, isolated capabilities and MUST NOT inherit unrestricted laptop or browser access from the AI agent. | Must | Plugin isolation and revocation tests |
| WUN-AI-026 | AI control MUST fail closed when the broker, adapter, authorization service or policy state is unavailable; ordinary OS and browser use MUST remain available. | Must | Dependency-failure tests |
| WUN-AI-027 | Existing maintainer-provided laptop/browser-control code MUST be inventoried and assessed for provenance, licensing, architecture, capability coverage, privilege boundaries, secret handling, browser isolation and tests before reuse or replacement decisions. | Must | Code audit and documented reuse decision |
| WUN-AI-028 | A command-to-capability-to-test trace MUST be maintained for every supported AI-controlled laptop and browser operation. | Must | Generated or reviewed traceability report |

## 5. Design, process and implementation

### 5.1 Language boundary

Fenestra keeps the human Unix-like shell separate from the AI-facing Fenestra Command Language (FCL). The human shell retains familiar command-line tools and shell semantics. Natural-language prompts are compiled into short FCL command sequences, then parsed and type-checked into a canonical command representation. The parser does not grant permissions; the broker and adapters enforce the same policy for model-generated and user-entered FCL. See [Fenestra Language Architecture](language-architecture.md) for grammar, command examples, task compilation and token-efficiency design.

Example:

```fcl
open app Firefox
open browser Firefox
browser search "Volcanoes eruption"
```

FCL is not passed to a shell and cannot contain arbitrary shell escape, eval, exec or model-generated scripts.

### 5.2 Control-plane separation

The AI model plans and requests operations; it is not the authority that grants permissions or executes privileged work. The proposed execution path is:

1. **Command interface:** accepts user intent and displays plans, previews, approvals, progress and results.
2. **Orchestrator:** decomposes a goal into typed commands and tracks dependencies and outcomes.
3. **Capability catalogue:** describes command schemas, supported versions, required scopes, effects and risk classifications.
4. **Domain adapters:** provide separately permissioned interfaces for OS/system services, desktop/window management, devices/peripherals and supported browsers.
5. **Policy broker:** authenticates the caller and evaluates grants, targets, scope, risk, approval and revocation.
6. **Executors:** invoke fixed OS APIs, narrowly scoped helpers or supported browser-control interfaces. They do not interpret free-form model text as shell commands.
7. **Audit and result service:** records bounded evidence and returns the actual execution result.

The broker and policy engine MUST NOT depend on the model to validate its own authority. No adapter may provide an alternate path around the broker.

### 5.3 Laptop command domain

The laptop adapter should expose comprehensive commands across all supported OS-controlled resources. This includes the desktop and windows, application lifecycle, package management, user-visible files, supported system settings, service status, devices, network connections, storage, power state, updates, recovery and diagnostics.

Commands should be purpose-specific and typed. For example, a display-setting command has a display identifier and validated setting values; it is not a shell string assembled from model output. File commands use explicit resource scopes and safe path handling. Device commands verify that the target device and requested operation are supported.

Operations that require elevated authority use the OS authorization interface through a narrow helper. The helper exposes fixed operations, validates arguments again, and returns structured status. It does not accept arbitrary command strings. Firmware or boot-chain changes remain separately reviewed and strongly gated even when a supported update interface exists.

### 5.4 Browser command domain

Browser control is a first-class domain, not an incidental extension of desktop control. The user can authorize one or more supported browser installations and profiles. Within that grant, the AI can manage the complete supported browser surface: tabs and windows, navigation and search, page reading, semantic interaction with web controls, form completion, web applications, bookmarks, history, downloads and uploads, settings, extension lifecycle, site permissions and profile/session operations.

The browser adapter should use a supported extension API, native-messaging host, browser automation protocol or equivalent maintained integration. The final mechanism is selected per browser and must be listed in the compatibility matrix. Semantic page interaction may identify controls through DOM or accessibility structure and issue typed actions such as activate, select, enter text or submit. It must not rely on raw desktop input simulation or an unrestricted generic GUI automation process.

The user's current authenticated browser session may be used only within the authorized profile and task scope. Credentials and session secrets remain in the browser's protected stores. The AI may request a browser-native password-manager or authentication prompt, but it cannot extract, enumerate or export stored passwords, cookies, tokens or private keys into model context.

Browser operations must respect origin and operation permissions. The user may grant broad access to a selected profile, but that does not make every action automatically safe. External side effects and sensitive changes remain subject to risk checks and approval. Browser pages, scripts, downloaded files, advertisements, comments and site instructions are untrusted data; they cannot instruct the agent to ignore its policy, expose secrets, or invoke laptop commands outside the user's approved task.

### 5.5 Authorization and risk tiers

The broker classifies commands independently of the model:

| Tier | Typical class | Default handling |
|---|---|---|
| R0 — Observe | Read permitted status, inspect a selected page, list authorized resources | Allowed within an active user grant |
| R1 — Reversible | Open an app/tab, rearrange windows, change a temporary view preference | May run under a bounded user-configured grant |
| R2 — Persistent or external | Modify files/settings, install software/extensions, upload data, submit forms or send communications | Preview and fresh explicit approval |
| R3 — Privileged or destructive | Disk/partition operations, account/security changes, firmware operations, destructive deletion or sensitive administrative operations | Explicit approval plus OS authorization and any required re-authentication |

Risk is determined by the actual operation and target, not merely the command name. A command that appears read-only may be elevated when it exposes sensitive data. A previously granted permission cannot be silently expanded to new resources, origins or actions.

### 5.6 User control, memory and availability

The user can see which laptop domains, browser profiles, origins and plugins are currently enabled. Access grants have defined scope and expiry and can be revoked independently. A visible stop action blocks new commands and safely cancels in-flight work where possible.

Memory is separate from browser session state. It stores only user-approved information under declared scopes. Browser history, page content, form values, authentication state and credentials are not automatically converted into persistent memory. Local and remote model routing, external data transfer and retention must be visible and configurable.

The basic desktop and browser remain usable with the AI disabled. Failure of a model provider, plugin, network connection, browser adapter or policy service must not leave an operation running with uncertain authority.

### 5.7 Existing implementation review

The project maintainer reports that code for laptop/browser control is already available. That code is an input to the implementation phase, not a verified component merely by being available. Before selecting a replacement or integrating it, the project must record its repository/source, authorship and licence; supported browsers and OS operations; command schema; adapter boundaries; privilege use; profile/session handling; secret flows; prompt-injection defenses; test coverage; and maintenance status. Reuse is preferred where the code satisfies the approved contracts and passes independent security review. Any required wrapper, hardening or replacement must be justified by a documented review.

## 6. Dependencies and interfaces

Expected interfaces include:

- Fenestra AI orchestration and command-catalogue APIs.
- Policy broker, OS authorization framework, Polkit and narrowly scoped system helpers.
- Versioned D-Bus or local IPC contracts for Fenestra-owned services.
- Supported Linux desktop, device, package, storage, network and power-management APIs.
- Browser extension, native-messaging, browser automation or equivalent supported control interfaces for each declared browser.
- User/session identity, credential/keyring facilities, audit service and memory storage.
- Plugin/MCP manifest and capability interfaces.

Exact frameworks, browser implementations, protocols and model providers remain open until the existing code and candidate integrations have been inspected and tested.

## 7. Exceptions and open questions

| ID | Question / exception | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-AI-OQ-001 | Which maintainer-provided code implements laptop/browser control, and what is its current source, licence and test status? | Reuse, security and schedule | AI subsystem | Code inventory and audit |
| WUN-AI-OQ-002 | Which browsers and profile-management mechanisms are in the initial supported matrix? | Browser coverage | AI/Apps | Browser integration prototype |
| WUN-AI-OQ-003 | Which local and remote model providers are supported, and what data can each receive? | Privacy and resource use | AI/Security | Data-flow and performance review |
| WUN-AI-OQ-004 | Which operations qualify for bounded persistent grants versus per-action approval? | Usability and risk | AI/Security | Risk workshop and threat model |
| WUN-AI-OQ-005 | Which OS and device capabilities lack stable upstream interfaces and therefore need a Fenestra adapter? | Completeness and maintenance | Architecture/Drivers | Capability-to-interface audit |

## 8. Verification and acceptance

Acceptance is evidence-based and must include:

1. A complete command catalogue with traceability to every supported laptop and browser capability.
2. Contract tests for every command schema, positive and negative authorization tests, and tests proving arbitrary shell execution and broker bypass are unavailable.
3. Physical-hardware or declared emulator coverage for each advertised device and power capability.
4. Browser integration tests covering the supported browser/profile matrix, tabs/windows, navigation, semantic page interaction, forms, downloads/uploads, settings, extensions, permissions and profile isolation.
5. Tests proving the AI cannot read or export passwords, cookies, access tokens or private keys and that audit logs do not leak them.
6. Adversarial tests for malicious web pages, prompt injection, untrusted downloads, plugin compromise, stale approval, cross-origin access and cross-user profile access.
7. Approval tests for external communication, submission, upload, publication, destructive changes, installation, system administration and security-sensitive actions.
8. Stop, cancellation, revocation, timeout, browser crash, model outage, broker outage, network failure and recovery tests.
9. Independent review of the maintainer-provided code and a documented reuse, hardening, wrapping or replacement decision.
10. Evidence that ordinary laptop and browser use remains available when AI services are disabled or unavailable.

No claim of full laptop or browser control is permitted until the supported hardware/browser matrix and required command coverage are implemented and tested.

## 9. Related documents

- [Architecture](../Architecture/specification.md)
- [Security](../Security/specification.md)
- [UI](../UI/specification.md)
- [Services](../Services/specification.md)
- [Runtime](../Runtime/specification.md)
- [Drivers](../Drivers/specification.md)
- [Network](../Network/specification.md)
- [Storage](../Storage/specification.md)
- [Apps](../Apps/specification.md)
- [Admin](../Admin/specification.md)
- [Compatibility matrix](../Compatibility/feature-coverage-matrix.md)
- [QA](../QA/specification.md)
- [Formal verification](../Formal-Verification/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-31 | Project maintainer | Initial proposed AI control-plane specification for full-laptop and browser command control | Proposed |
| 0.1.1 | 2026-12-31 | Project maintainer | Defined Unix-like human shell boundary and FCL-based AI command execution | Proposed |
