# Applications, SDK and Packaging Specification

| Field | Value |
|---|---|
| Document ID | WUN-APPS-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Applications and developer platform |
| Approver | Project maintainer |
| Scope | First-party applications, application APIs, SDKs and package distribution |
| Updated | 2026-12-30 |

## 1. Purpose

Provide a safe, discoverable and maintainable application ecosystem.

## 2. Scope

The initial app ecosystem combines Ubuntu packages for system components and Flatpak/Flathub for desktop applications. Wunbuntu may provide first-party settings, welcome, software discovery, file-management integration, AI workspace and administration applications. Compatibility with Windows applications is an optional future layer, not a core OS guarantee.

## 3. Definitions

| Term | Definition |
|---|---|
| Flatpak | Desktop application packaging and sandbox technology |
| Flathub | Community-hosted Flatpak application distribution service |
| Portal | Mediated access to host resources such as files, notifications and printing |
| SDK | Development tools, libraries and contracts for third-party applications |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-APP-001 | Desktop applications SHOULD use Flatpak where a maintained and suitable package exists. | Should | Packaging policy |
| WUN-APP-002 | System-critical packages MUST remain managed by the Ubuntu package/update system. | Must | Package ownership review |
| WUN-APP-003 | Flatpak permissions MUST be least-privilege and documented. | Must | Permission review |
| WUN-APP-004 | First-party applications MUST use versioned service/API contracts. | Must | API tests |
| WUN-APP-005 | The software catalogue MUST show publisher, source, permissions and update channel where available. | Must | UI review |
| WUN-APP-006 | Third-party applications MUST retain their licence and attribution notices. | Must | SBOM and licence scan |

## 5. Design, process and implementation

Use Flatpak and Flathub as the primary graphical app-store channel, with native Ubuntu packages for operating-system components and libraries. The first-party app store or welcome centre should not obscure whether an application comes from Flathub, Ubuntu repositories or a separate source.

Flatpak sandboxes should remain restrictive by default. Use desktop portals for file selection, opening links, printing, notifications and other supported host integrations. Permissions that request broad filesystem, device or network access must be surfaced to the user.

Rust is the default for new Wunbuntu-owned app logic. Qt/Kirigami and C++ are used when KDE-native UI integration is required. The public SDK should initially be documented integration points, not a promise of a new app ABI.

## 6. Dependencies and interfaces

Flatpak, Flathub, Ubuntu archives, KDE/Qt libraries, desktop portals, D-Bus APIs, package metadata, update service and licence/SBOM tooling.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-APP-OQ-001 | Is a Wunbuntu-branded app catalogue needed, or is KDE Discover configured sufficiently? | Scope and maintenance | Apps/UI | UX prototype |
| WUN-APP-OQ-002 | What is the policy for third-party repositories and non-Flatpak installers? | Support and security | Apps/Security | Product policy |

## 8. Verification and acceptance

Test install, update, uninstall, rollback behaviour where supported, app permissions, portal flows, offline launch, catalogue provenance display and application compatibility. Verify that apps do not silently gain broader permissions after updates.

## 9. Related documents

- [Security](../Security/specification.md)
- [UI](../UI/specification.md)
- [Admin](../Admin/specification.md)
- [QA](../QA/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial applications specification | Proposed |
