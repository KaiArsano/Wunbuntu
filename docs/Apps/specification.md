# Applications, SDK and Packaging Specification

| Field | Value |
|---|---|
| Document ID | WUN-APPS-001 |
| Version | 0.1.1 |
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


## 11. Application and developer capability requirements

WUN-COMP-066 through WUN-COMP-082 in the [capability matrix](../Compatibility/feature-coverage-matrix.md) define the supported application and developer workflows.

| ID | Requirement | Priority | Verification evidence |
|---|---|---|---|
| WUN-APP-007 | The product MUST distinguish Ubuntu system packages, Flatpak applications, Snap packages and third-party repositories in both documentation and user-facing source information. | Must | Source/provenance UI tests |
| WUN-APP-008 | APT MUST remain authoritative for supported base-system packages; Flatpak MUST be the preferred desktop-app format where a maintained, suitable package exists. | Must | Package ownership and upgrade tests |
| WUN-APP-009 | Snap MUST NOT be removed or disabled where the selected Ubuntu/Kubuntu base or required supported applications depend on it without a tested replacement and ADR. | Must | Clean-install/update tests and ADR review |
| WUN-APP-010 | Third-party sources MUST be opt-in, signed or otherwise validated through supported package mechanisms, attributable to a publisher and removable through a documented process. | Must | Repository trust tests |
| WUN-APP-011 | Application catalogue entries MUST show publisher, source, version/channel and requested permissions when the source exposes that information. | Must | Catalogue metadata tests |
| WUN-APP-012 | Flatpak permissions MUST follow least privilege; broad filesystem, device, IPC and network access MUST be justified and surfaced. | Must | Permission/SBOM review and sandbox tests |
| WUN-APP-013 | File associations, URI handlers, notifications, screenshot, file chooser and printing workflows MUST use supported desktop/portal integration where available. | Must | Portal and integration tests |
| WUN-APP-014 | The release MUST provide a maintained browser path and document supported document/PDF workflows without promising perfect Microsoft Office format fidelity. | Must/Should | App and document compatibility tests |
| WUN-APP-015 | The Linux terminal, supported shells and package-managed developer toolchains MUST remain available without requiring elevated privileges for ordinary user tasks. | Must | Developer environment tests |
| WUN-APP-016 | Container and VM tooling MUST be opt-in, have documented privilege requirements and pass isolation tests before being promoted as supported. | Should | Container/VM security tests |
| WUN-APP-017 | Windows application compatibility MUST be treated as an optional, separately tested compatibility layer; it MUST NOT be presented as native Win32, COM or WinRT support. | Must | Curated application compatibility matrix |
| WUN-APP-018 | Native Windows kernel drivers, Windows-only system components and arbitrary anti-cheat/DRM mechanisms MUST NOT be promised to work. | Must | Release limitation review |
| WUN-APP-019 | Application updates MUST preserve publisher/source provenance and MUST not silently switch package formats or repositories. | Must | Upgrade provenance tests |
| WUN-APP-020 | First-party apps MUST support the declared accessibility, localization, offline and session-failure expectations. | Must | First-party app acceptance suite |

### Package-source decision rule

Wunbuntu retains the supported package mechanisms of its selected Kubuntu/Ubuntu base. The product may prefer Flatpak for end-user desktop applications, but it must not treat that preference as permission to remove or break Snap or APT dependencies supplied by the base release. The final source policy must be validated against the actual package manifest and installer image.

### Compatibility boundary

The supported application target is Linux-native applications built for the selected Ubuntu/KDE/Flatpak environments. Applications requiring Windows kernel drivers or undocumented Windows internals are outside the compatibility promise. A compatibility layer can be evaluated and tested independently, with per-application results and a visible limitations policy.

## 12. Change history addendum

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Clarified APT, Flatpak, Snap, third-party and Windows compatibility policy | Proposed |
