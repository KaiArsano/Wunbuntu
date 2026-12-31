# Fenestra Platform Capability and Compatibility Matrix

| Field | Value |
|---|---|
| Document ID | WUN-MATRIX-001 |
| Version | 0.1.0 |
| Status | Proposed baseline |
| Owner | Project maintainer |
| Scope | User-visible and platform capabilities used to evaluate Fenestra as an alternative to Windows 11 and Ubuntu/Kubuntu |
| Updated | 2026-12-30 |

## 1. Purpose

This matrix is the authoritative product-scope inventory for deciding which capabilities Fenestra must provide, which it inherits from Ubuntu/Kubuntu and upstream projects, which require Fenestra integration, and which are conditional or explicitly outside the initial product.

It connects high-level subsystem specifications to concrete workflows expected of a daily-use desktop operating system. A listed capability is a requirement target, not evidence that it has been implemented, tested, or released.

## 2. Meaning of "alternative"

Fenestra aims to be a comprehensive, independently usable desktop operating-system alternative for its declared target audience. "Alternative" means users can complete the supported classes of everyday desktop, administration, application, connectivity, accessibility, security, development, and recovery tasks using Fenestra.

It does **not** mean:
- copying Windows source code, proprietary implementation details, protected assets, trademarks, or undocumented interfaces;
- reproducing every Windows API, driver ABI, application binary format, enterprise service, or product SKU;
- replacing the Linux kernel or rebuilding the Ubuntu/Kubuntu ecosystem;
- guaranteeing every Windows application, game, peripheral, firmware component, or enterprise workflow will work;
- claiming feature parity solely because an upstream component has a similar name.

Feature equivalence is assessed at the documented user-workflow and platform-contract level. Where a Windows-specific mechanism has no appropriate Linux equivalent, the matrix identifies an alternative, a compatibility boundary, or an explicit non-goal.

This baseline covers a desktop distribution based on Ubuntu/Kubuntu. It does not claim to replace every Ubuntu product family, including Ubuntu Server, Ubuntu Core, cloud images or specialized IoT platforms. Those require separate product requirements and support commitments.

## 3. Status and ownership vocabulary

| Classification | Meaning | Release interpretation |
|---|---|---|
| WUN | Fenestra-owned specification, integration, policy, UI, or service is required | Must be implemented and tested by Fenestra |
| UPSTREAM | Capability is supplied by Ubuntu/Kubuntu, Linux, KDE, or another maintained upstream component | Must be selected, configured, integrated, updated, and verified by Fenestra |
| OPTIONAL | Useful capability not required for the first supported desktop release | May be deferred; do not advertise as supported until tested |
| CONDITIONAL | Depends on hardware, external provider, licensing, edition, or user configuration | Publish precise conditions and a tested support matrix |
| OUT | Explicitly outside the product promise | No parity claim; may be reconsidered by approved decision |

Implementation state is tracked separately: Not started, In progress, Implemented, Verified, or Released. At this baseline the repository is specification-first and implementation has not started. No capability may be marked Implemented, Verified, or Released without new evidence.

Priority:
- MUST: required for the initial supported desktop product, or a documented equivalent workflow.
- SHOULD: strongly expected, but may be deferred with an approved, user-visible limitation.
- MAY: optional or later capability.

## 4. Platform baseline and compatibility boundary

The current proposed baseline is Kubuntu 26.04 LTS (Ubuntu 26.04 LTS base and KDE Plasma desktop), x86-64 UEFI first. The precise package snapshot, kernel flavour, installer tool, firmware policy, and support commitments remain subject to the corresponding ADR and build manifest. Do not copy transient package versions into this matrix; pin exact versions in the build manifest.

Primary ownership:
- Linux kernel, hardware drivers, libc, core utilities, systemd, PAM, NetworkManager, PipeWire, filesystem, package infrastructure and base security mechanisms: upstream Ubuntu/Linux ecosystem.
- KDE Plasma, KWin, Qt/KDE Frameworks, desktop settings, portals and desktop applications: upstream KDE and associated projects, configured and integrated by Fenestra.
- Fenestra shell configuration, original artwork, branded first-run flow, settings integration, update/recovery UX, product policies, AI platform, scoped service interfaces and verification: Fenestra-owned.
- Flatpak/Flathub, Snap, third-party repositories, external identity providers, proprietary drivers, cloud services and model providers: third-party or conditional dependencies subject to explicit policy and provenance.

## 4.1 Familiar Windows and Ubuntu workflow mapping

The following names are comparison shorthand only. The Linux component listed is the proposed implementation boundary, not a claim that the internal implementation is identical.

| Familiar workflow / product area | Fenestra direction | Boundary |
|---|---|---|
| Windows Start menu and taskbar | KDE Plasma launcher, panel, pinned apps and search | Configure and integrate Plasma; original Fenestra design |
| Windows File Explorer | KDE file manager and Linux filesystem tools | Linux permissions, mounts and formats; no NTFS-only assumptions |
| Windows Task Manager | KDE System Monitor and supported process/service tools | Linux process and service model |
| Snap Layouts and virtual desktops | KWin window management and Plasma workspaces | Supported Wayland/KWin workflows, not identical proprietary behaviour |
| Windows Settings / Control Panel | Coherent Fenestra settings entry points backed by KDE and Ubuntu settings | Avoid duplicate settings authorities |
| Microsoft Store | Discover/configured application catalogue with APT, Flatpak and any required Snap sources | Source and publisher provenance must remain visible |
| Windows Update | Supported Ubuntu package/update mechanisms and Fenestra update UX | No replacement package resolver |
| BitLocker | Linux disk encryption using supported LUKS mechanisms; TPM-backed unlock only when validated | Encryption and TPM support are hardware/installer dependent |
| Windows Hello | Supported Linux biometric integration where available | Conditional hardware and fallback authentication |
| Remote Desktop | Supported Linux remote-desktop stack and protocols | Must be authenticated and disabled or secured by default |
| WSL / Hyper-V developer workflows | Native Linux user space; optional KVM/libvirt virtualization | No claim to reproduce WSL or Hyper-V APIs |
| Win32, COM, WinRT and Windows kernel drivers | No native compatibility promise | Separate optional application compatibility work; Windows kernel drivers are out of scope |
| Windows Defender and Windows Security | Layered Linux security: updates, permissions, AppArmor, firewall, sandboxing, encryption and audit | No claim of identical detection engine or Windows security policy |
| OneDrive and Microsoft account services | Optional provider integrations and local-first accounts | Third-party providers and enterprise identity are not first-release requirements |
| Copilot-style assistant workflows | Fenestra-owned scoped AI assistant and policy broker | AI actions require user approval; core OS works without AI |

## 5. Capability matrix

The matrix uses stable capability IDs. Linked subsystem specifications contain detailed requirements and verification rules. This matrix is normative for product scope: adding, deferring, or removing a MUST capability requires a reviewed change to this document and all affected subsystem specifications.

### 5.1 Installation, boot, lifecycle and recovery

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-001 | Install from bootable media | MUST | WUN + UPSTREAM | Supported Ubuntu-derived installer flow with original Fenestra branding and clear choices | Installation spec; clean-install matrix |
| WUN-COMP-002 | UEFI boot and supported Secure Boot path | MUST | UPSTREAM + WUN | Reuse and validate selected Ubuntu signed boot chain; state hardware/key conditions | Boot + Security; signature and hardware tests |
| WUN-COMP-003 | First boot, initial account and system setup | MUST | WUN | Guided, accessible first-run flow; network not mandatory for basic local setup | Installation + UI; first-boot tests |
| WUN-COMP-004 | Upgrade and security updates | MUST | UPSTREAM + WUN | Supported Ubuntu update mechanisms with Fenestra notices, staged UX and recovery instructions | Admin + Build; upgrade/failure tests |
| WUN-COMP-005 | Recovery environment and boot repair | MUST | UPSTREAM + WUN | Documented recovery entry, package repair and supported previous-kernel path | Boot + Admin; fault-injection tests |
| WUN-COMP-006 | Backup and restore user data | MUST | WUN + UPSTREAM | Supported backup integration, restore guidance and explicit retention rules | Admin + Storage; restore tests |
| WUN-COMP-007 | Rollback or snapshot recovery | SHOULD | UPSTREAM + WUN | Only where selected filesystem/image/update design supports a tested rollback; never imply universal atomic rollback | Storage + Admin; rollback prototype |
| WUN-COMP-008 | Language, region, keyboard and time-zone setup | MUST | UPSTREAM + WUN | Locale and input configuration available during install and later in Settings | Installation + UI; locale tests |
| WUN-COMP-009 | Installation beside another operating system | SHOULD | UPSTREAM + WUN | Only when installer safely supports the detected storage layout; explain partition changes and limitations | Installation; supported-layout tests |
| WUN-COMP-010 | Live session or try-before-install mode | SHOULD | UPSTREAM + WUN | Provide only if selected image technology supports a reliable live session | Installation + Build; live-session tests |

### 5.2 Desktop shell, interaction and productivity

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-011 | Application launcher and application discovery | MUST | UPSTREAM + WUN | Configured Plasma launcher with searchable, categorized applications | UI + Apps; launcher tests |
| WUN-COMP-012 | Persistent panel/taskbar and pinned applications | MUST | UPSTREAM + WUN | Original Fenestra layout and documented panel behaviour | UI; interaction tests |
| WUN-COMP-013 | Window move, resize, maximize, minimize and close | MUST | UPSTREAM | KWin/Wayland window-management behaviour | UI; window tests |
| WUN-COMP-014 | Window snapping and tiling workflows | MUST | UPSTREAM + WUN | Configure and test useful snapping zones and keyboard workflows; no claim of identical Windows implementation | UI; snap workflow tests |
| WUN-COMP-015 | Task switching and window previews | MUST | UPSTREAM + WUN | Keyboard and pointer task switching with clear previews | UI; task-switch tests |
| WUN-COMP-016 | Multiple virtual desktops/workspaces | MUST | UPSTREAM + WUN | Workspace creation, naming, switching and window placement | UI; workspace tests |
| WUN-COMP-017 | Overview or workspace overview | SHOULD | UPSTREAM + WUN | Discoverable overview workflow using supported Plasma/KWin facilities | UI; usability tests |
| WUN-COMP-018 | File manager and common file operations | MUST | UPSTREAM + WUN | KDE file-management integration for browse, copy, move, rename, delete, metadata and removable media | Apps + Storage; file-operation tests |
| WUN-COMP-019 | File search and desktop search | MUST | UPSTREAM + WUN | Search applications, files and settings with scope and privacy controls | UI + Storage; indexed/unindexed search tests |
| WUN-COMP-020 | Notifications and notification history | MUST | UPSTREAM + WUN | Desktop notifications with user control, quiet mode and accessible history where supported | UI; notification tests |
| WUN-COMP-021 | System tray/status area and quick controls | MUST | UPSTREAM + WUN | Network, audio, battery, Bluetooth and other relevant status controls | UI; device-state tests |
| WUN-COMP-022 | Lock screen, unlock and session logout | MUST | UPSTREAM + WUN | Authenticated lock, timeout policy, logout and session-ending workflows | Runtime + Security + UI; auth tests |
| WUN-COMP-023 | Desktop appearance, themes, wallpaper and icons | MUST | WUN + UPSTREAM | Original, licensed Fenestra assets and supported user customization | UI; asset provenance and theme tests |
| WUN-COMP-024 | Multi-monitor and display configuration | MUST | UPSTREAM + WUN | Resolution, orientation, scaling, refresh rate and display arrangement where supported | Drivers + UI; monitor matrix |
| WUN-COMP-025 | Clipboard operations and history | SHOULD | UPSTREAM + WUN | Standard clipboard plus configurable history; sensitive-content handling and clear/disable controls | UI + Security; privacy tests |
| WUN-COMP-026 | Screenshot, screen recording and screen-capture permissions | MUST | UPSTREAM + WUN | Supported capture utility and Wayland portal/permission integration | Apps + Security; capture tests |
| WUN-COMP-027 | Archive creation and extraction | MUST | UPSTREAM | Common archive formats through maintained applications/libraries | Apps; format tests |
| WUN-COMP-028 | Terminal and command-line access | MUST | UPSTREAM + WUN | Supported Linux terminal and shell; no promise of Windows CMD/PowerShell compatibility | Apps + Runtime; terminal tests |
| WUN-COMP-029 | Task Manager-equivalent resource and process inspection | MUST | UPSTREAM + WUN | Discoverable resource/process monitoring with privilege-aware controls | Admin + UI; process visibility tests |
| WUN-COMP-030 | Desktop widgets and configurable panels | SHOULD | UPSTREAM + WUN | Supported Plasma widgets/panels with curated defaults and safe configuration | UI; configuration tests |

### 5.3 Accessibility, input and localization

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-031 | Full keyboard navigation and shortcuts | MUST | UPSTREAM + WUN | Keyboard-operable shell, settings, installer and first-party applications | UI + Installation; keyboard-only audit |
| WUN-COMP-032 | Screen reader and speech accessibility | MUST | UPSTREAM + WUN | Supported Linux accessibility stack; publish supported toolkit/session combinations | UI + Drivers; screen-reader audit |
| WUN-COMP-033 | Magnification, contrast and visual accommodations | MUST | UPSTREAM + WUN | Magnifier, high contrast, text scaling and colour options supported by the desktop stack | UI; accessibility tests |
| WUN-COMP-034 | On-screen keyboard and touch input | MUST | UPSTREAM + WUN | Supported virtual keyboard and touch workflows on detected compatible devices | UI + Drivers; touchscreen tests |
| WUN-COMP-035 | Reduced motion and sound/notification accommodations | SHOULD | UPSTREAM + WUN | Respect user preference across Fenestra-owned surfaces and selected desktop components | UI; preference tests |
| WUN-COMP-036 | Multiple keyboard layouts, input methods and languages | MUST | UPSTREAM + WUN | Locale, layout switching and common input-method framework support | Runtime + UI; locale/input tests |
| WUN-COMP-037 | Braille and alternative input devices | SHOULD | UPSTREAM + WUN | Support where upstream accessibility stack and hardware permit; publish tested combinations | Drivers + UI; device tests |

### 5.4 Hardware, devices, power and multimedia

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-038 | CPU, memory and chipset support | MUST | UPSTREAM | Supported kernel and firmware packages; publish x86-64 hardware baseline | Kernel + Drivers; hardware matrix |
| WUN-COMP-039 | Graphics acceleration and display drivers | MUST | UPSTREAM + WUN | Distribution-supported Mesa and supported proprietary-driver options; no universal GPU guarantee | Drivers + QA; GPU matrix |
| WUN-COMP-040 | Audio input/output and device selection | MUST | UPSTREAM + WUN | PipeWire-based supported audio workflows, profile and volume controls | Drivers + UI; audio tests |
| WUN-COMP-041 | Microphone permissions and audio privacy | MUST | UPSTREAM + WUN | Visible device state and application permission boundaries where supported | Security + Drivers; privacy tests |
| WUN-COMP-042 | Wi-Fi and Ethernet | MUST | UPSTREAM + WUN | NetworkManager and supported driver/firmware integration | Network + Drivers; adapter matrix |
| WUN-COMP-043 | Bluetooth pairing and peripheral support | MUST | UPSTREAM + WUN | Supported adapter, input, audio and common peripheral workflows | Drivers + Network; device tests |
| WUN-COMP-044 | USB device discovery and safe removal | MUST | UPSTREAM + WUN | Mount, permissions, notifications and orderly removal for supported devices | Drivers + Storage; USB tests |
| WUN-COMP-045 | Camera and webcam access | MUST | UPSTREAM + WUN | Supported media pipeline and application access controls | Drivers + Security; camera tests |
| WUN-COMP-046 | Printers and print queues | MUST | UPSTREAM + WUN | Common network/USB printing through supported Linux printing stack | Drivers + Apps; printer matrix |
| WUN-COMP-047 | Scanners and document capture | SHOULD | UPSTREAM + WUN | Supported SANE-compatible device workflows and application integration | Drivers + Apps; scanner matrix |
| WUN-COMP-048 | Touchpad, keyboard, mouse and pointing devices | MUST | UPSTREAM | Standard input stack with configurable gestures and accessibility alternatives | Drivers + UI; input matrix |
| WUN-COMP-049 | Battery, charging and power profiles | MUST | UPSTREAM + WUN | Battery status, profiles, power notifications and supported device controls | Drivers + UI; laptop tests |
| WUN-COMP-050 | Suspend, resume, hibernate and lid actions | MUST | UPSTREAM + WUN | Only modes supported by hardware, firmware, encryption and distribution configuration | Drivers + Boot + Storage; power-cycle tests |
| WUN-COMP-051 | External/removable storage | MUST | UPSTREAM + WUN | Common USB storage filesystems subject to kernel support and safe mount policy | Storage + Drivers; filesystem matrix |
| WUN-COMP-052 | Sensors, biometrics and special device functions | CONDITIONAL | UPSTREAM + WUN | Enable only for supported hardware with clear security and privacy properties | Drivers + Security; per-device evidence |
| WUN-COMP-053 | Media playback, codecs and media libraries | MUST | UPSTREAM + WUN | Supported open codecs by default; optional codecs subject to licensing and distribution policy | Apps + Drivers; codec matrix |
| WUN-COMP-054 | Display casting and wireless display | OPTIONAL | UPSTREAM + WUN | Evaluate protocol, hardware and interoperability constraints before support claim | Network + Drivers; interoperability tests |
| WUN-COMP-055 | Game controllers and specialized peripherals | SHOULD | UPSTREAM + WUN | Support through upstream input stacks where available; publish device limitations | Drivers + QA; controller matrix |

### 5.5 Networking, sharing and remote access

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-056 | IPv4/IPv6, routing and DNS | MUST | UPSTREAM | Linux networking and selected Ubuntu resolver integration | Network; protocol tests |
| WUN-COMP-057 | DHCP, static addressing and connection profiles | MUST | UPSTREAM + WUN | NetworkManager-supported configuration and Settings integration | Network + UI; configuration tests |
| WUN-COMP-058 | VPN and proxy configuration | MUST | UPSTREAM + WUN | Supported VPN plugins, proxy settings and clear status indicators | Network + UI; VPN/proxy tests |
| WUN-COMP-059 | Captive portal and public Wi-Fi workflow | SHOULD | UPSTREAM + WUN | Detect and expose login workflow without silently weakening network security | Network + Security; portal tests |
| WUN-COMP-060 | Hotspot and connection sharing | SHOULD | UPSTREAM + WUN | Enable only when driver and regulatory support permit | Network + Drivers; hotspot tests |
| WUN-COMP-061 | Network file sharing and discovery | SHOULD | UPSTREAM + WUN | Document SMB/NFS and discovery support, firewall posture and credential storage | Network + Storage + Security; share tests |
| WUN-COMP-062 | Remote desktop and remote assistance | SHOULD | UPSTREAM + WUN | Supported Linux remote-desktop protocols with explicit enablement, authentication and firewall controls | Services + Security; remote-access tests |
| WUN-COMP-063 | OpenSSH and remote administration | SHOULD | UPSTREAM + WUN | Optional, disabled or secured by default, with documented access policy | Services + Security; authentication tests |
| WUN-COMP-064 | Offline desktop operation | MUST | WUN + UPSTREAM | Login, local files, settings and core utilities remain usable without network or AI providers | Runtime + Network + QA; offline test |
| WUN-COMP-065 | Time synchronization and regional services | MUST | UPSTREAM | Supported time service and timezone integration | Runtime + Admin; time-change tests |

### 5.6 Applications, packages, APIs and development

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-066 | Ubuntu system package management | MUST | UPSTREAM + WUN | APT and Ubuntu archive for base/system components; preserve package ownership | Apps + Admin; package tests |
| WUN-COMP-067 | Sandboxed desktop application distribution | MUST | UPSTREAM + WUN | Flatpak/Flathub preferred where maintained and suitable; least privilege and provenance visible | Apps + Security; sandbox tests |
| WUN-COMP-068 | Snap package compatibility | CONDITIONAL | UPSTREAM + WUN | Define which base apps or dependencies require Snap; do not silently mix package ownership | Apps + Build; package matrix |
| WUN-COMP-069 | Third-party repository and installer policy | MUST | WUN | Explain trust, signing, provenance, updates and removal before enabling external sources | Apps + Security; source-policy tests |
| WUN-COMP-070 | Application catalogue and updates | MUST | WUN + UPSTREAM | Discover, install, update and remove apps while showing publisher, source and permissions | Apps + Admin; catalogue tests |
| WUN-COMP-071 | Linux application ABI and desktop integration | MUST | UPSTREAM | Support selected Ubuntu/KDE/Flatpak runtimes; document supported interfaces | Apps + Runtime; app matrix |
| WUN-COMP-072 | File associations, URI handlers and notifications | MUST | UPSTREAM + WUN | Standard desktop integration and portal-aware behaviour | Apps + UI; association tests |
| WUN-COMP-073 | Browser and web application support | MUST | UPSTREAM + WUN | Include a maintained browser path and support standard web applications; browser choice configurable | Apps; browser tests |
| WUN-COMP-074 | Office, PDF and document workflows | SHOULD | UPSTREAM + WUN | Provide or document maintained document tools and format-compatibility limits | Apps + QA; representative document tests |
| WUN-COMP-075 | Developer terminal, shells and common build tools | MUST | UPSTREAM + WUN | Linux development environment with documented package/toolchain install process | Apps + Build; clean environment tests |
| WUN-COMP-076 | Programming language and SDK support | SHOULD | UPSTREAM + WUN | Rely on maintained upstream toolchains and package sources; define supported versions per release | Apps + Build; toolchain tests |
| WUN-COMP-077 | Containers and local virtualization | SHOULD | UPSTREAM + WUN | Evaluate Podman/Docker-compatible workflows, KVM and libvirt; isolate and document privileges | Apps + Security + Drivers; VM/container tests |
| WUN-COMP-078 | Windows application compatibility | OPTIONAL | THIRD-PARTY + WUN | Separately evaluate compatibility layers; no guarantee for all Win32, UWP, Store apps, kernel drivers or anti-cheat systems | Apps + QA; curated compatibility matrix |
| WUN-COMP-079 | Windows kernel drivers and native Windows system components | OUT | NONE | Not a Fenestra compatibility promise; Linux drivers are required | Architecture; scope review |
| WUN-COMP-080 | POSIX/Linux command-line interfaces | MUST | UPSTREAM | Preserve supported Linux/POSIX user-space interfaces supplied by the base | Runtime + Apps; CLI tests |
| WUN-COMP-081 | Win32, COM and WinRT API compatibility | OUT | NONE | Not implemented as native OS APIs; any application-layer translation belongs to an optional compatibility project | Architecture + Apps; explicit non-goal |
| WUN-COMP-082 | Developer environments and SDK documentation | SHOULD | WUN + UPSTREAM | Publish supported developer setup and stable integration contracts | Apps + Build; developer quickstart |

### 5.7 Identity, security, privacy and administration

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-083 | Local user accounts, groups and permissions | MUST | UPSTREAM + WUN | Linux account model with accessible account administration | Runtime + Admin; account tests |
| WUN-COMP-084 | Login, authentication, lock and session policies | MUST | UPSTREAM + WUN | PAM and supported display/session stack; clear local-first account policy | Runtime + Security; authentication tests |
| WUN-COMP-085 | Biometric authentication | CONDITIONAL | UPSTREAM + WUN | Enable only where supported hardware and maintained Linux authentication integration exist | Drivers + Security; device tests |
| WUN-COMP-086 | Credential store, keyring and secret handling | MUST | UPSTREAM + WUN | Supported Linux secret-storage mechanisms; no secrets in model prompts or logs by default | Security + Storage; secret tests |
| WUN-COMP-087 | System-disk encryption and encrypted removable-media handling | MUST | UPSTREAM + WUN | LUKS2-backed installation target and support for upstream-supported encrypted removable volumes; creating encrypted removable media is an explicit user action; hardware-backed unlock is conditional | Storage + Installation + Security; encryption tests |
| WUN-COMP-088 | Firewall and network access controls | MUST | UPSTREAM + WUN | Supported host firewall defaults, discoverable configuration and safe status | Security + Network; rule tests |
| WUN-COMP-089 | Application sandboxing and permissions | MUST | UPSTREAM + WUN | Flatpak sandbox and portals; review permissions and warn about broad access | Apps + Security; negative tests |
| WUN-COMP-090 | System integrity and boot trust | MUST | UPSTREAM + WUN | Secure Boot support where hardware/keys permit; verified package/release provenance | Boot + Security + Build; signature tests |
| WUN-COMP-091 | Vulnerability remediation and security response | MUST | WUN + UPSTREAM | Defined advisory intake, patch triage, supported update cadence and release blockers | Security + Admin + QA; response exercise |
| WUN-COMP-092 | Logs, diagnostics and privacy-conscious audit | MUST | UPSTREAM + WUN | Journal/log tools plus redaction and user review before external sharing | Admin + Security; privacy tests |
| WUN-COMP-093 | System configuration and device administration | MUST | UPSTREAM + WUN | Discoverable settings for supported devices, services and system preferences; no unsafe direct editing required for common tasks | Admin + UI; settings coverage audit |
| WUN-COMP-094 | Resource and storage health monitoring | SHOULD | UPSTREAM + WUN | CPU, memory, disk, battery and service health information without false health guarantees | Admin + QA; diagnostics tests |
| WUN-COMP-095 | Parental, kiosk and restricted-user modes | OPTIONAL | UPSTREAM + WUN | Evaluate supported account/session restrictions and document limits; not a first-release blocker | Admin + Security; policy tests |
| WUN-COMP-096 | Device policy and fleet enrollment | OPTIONAL | WUN + THIRD-PARTY | Enterprise scope requires a separate management architecture and privacy review | Admin + Security; enrollment prototype |

### 5.8 AI platform and user-controlled automation

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-097 | Integrated assistant entry point | MUST | WUN | Optional desktop assistant integrated without blocking normal desktop use | Architecture + UI + Services; availability tests |
| WUN-COMP-098 | Scoped tool execution and action preview | MUST | WUN | Unprivileged agent, typed tools, policy broker and exact-action approvals | Security + Services + Formal Verification; adversarial tests |
| WUN-COMP-099 | User-inspectable persistent memory | MUST | WUN | Local-first, scoped, inspectable, editable, exportable and deletable memory | Security + Storage; lifecycle tests |
| WUN-COMP-100 | Plugin/MCP extension model | SHOULD | WUN | Isolated plugin processes, declared capabilities, permission review, revocation and versioning | Security + Services + Apps; plugin tests |
| WUN-COMP-101 | Offline assistant capability | SHOULD | WUN | Optional local model/runtime only after resource, quality and privacy evaluation | AI roadmap; offline evaluation |
| WUN-COMP-102 | External model and cloud-provider integration | OPTIONAL | WUN + THIRD-PARTY | Explicit user choice, data disclosure, provider policy and disable control | Security + Network; data-flow tests |
| WUN-COMP-103 | Automation and scheduled tasks | SHOULD | WUN + UPSTREAM | User-visible task scope, execution history and cancellation; no implicit elevated authority | Services + Admin; task tests |
| WUN-COMP-104 | Agent failure isolation and graceful fallback | MUST | WUN | Core OS remains functional if model, network, plugin or AI service fails | Architecture + QA; fault-injection tests |

### 5.9 Enterprise, cloud and specialist workloads

| ID | Capability / user workflow | Priority | Owner | Fenestra target and boundary | Trace / acceptance evidence |
|---|---|---|---|---|---|
| WUN-COMP-105 | Directory services and enterprise identity | OPTIONAL | UPSTREAM + WUN | Evaluate LDAP/Active Directory-compatible integration; no claim of full Microsoft Entra parity | Admin + Security; lab integration |
| WUN-COMP-106 | Centralized policy and device management | OPTIONAL | WUN + THIRD-PARTY | Separate enterprise feature set; define management server, identity, policy and offline semantics | Admin; architecture review |
| WUN-COMP-107 | Cloud file sync and online accounts | OPTIONAL | THIRD-PARTY + WUN | Provider-specific integration only with explicit consent and documented data ownership | Apps + Security; provider tests |
| WUN-COMP-108 | Enterprise remote management and inventory | OPTIONAL | WUN + THIRD-PARTY | Separate opt-in management service with auditable access | Admin + Security; management tests |
| WUN-COMP-109 | High-performance computing, GPU compute and creator workloads | OPTIONAL | UPSTREAM + WUN | Validate selected toolchains, drivers and hardware; publish supported profiles | Drivers + Apps + QA; workload matrix |
| WUN-COMP-110 | Gaming and game compatibility | OPTIONAL | UPSTREAM + THIRD-PARTY | Evaluate open drivers, gaming runtimes and curated titles; no universal compatibility claim | Drivers + Apps + QA; game matrix |
| WUN-COMP-111 | Education/lab/kiosk deployment profiles | OPTIONAL | WUN + UPSTREAM | Provide reproducible profiles only after identity, policy, reset and privacy design | Admin + Build; deployment tests |
| WUN-COMP-112 | Accessibility and low-resource device profiles | MUST | WUN + UPSTREAM | Establish minimum supported hardware and measurable resource/accessibility targets | UI + Drivers + QA; physical-device tests |

## 6. Release acceptance rules

A release candidate may not claim to be a comprehensive Windows 11/Ubuntu alternative merely because the matrix exists.

Before the first general desktop release:
1. Every MUST capability must be classified as implemented by Fenestra or supplied by a named, version-pinned upstream component.
2. Every MUST capability must have at least one acceptance test, inspection, interoperability test, or documented hardware condition.
3. Every upstream dependency must have a package/source owner, licence/provenance record, update path and known limitation.
4. Every CONDITIONAL capability must state the supported hardware, provider, edition, locale or configuration conditions.
5. Every SHOULD capability not delivered must be listed in release limitations with an approved deferral.
6. OUT capabilities must not appear in marketing or release claims as supported.
7. No implementation state may be upgraded without evidence in QA/release records.
8. Any change to the target Ubuntu/Kubuntu release requires a compatibility review of package, kernel, desktop, driver, security, installer and update assumptions.

## 7. Traceability rules

The traceability chain is:

Capability ID → subsystem requirement/specification → architecture component or upstream package → implementation commit/package version → test/proof/inspection → release evidence.

The matrix is a product inventory, not a substitute for detailed API, kernel, driver, protocol or service specifications. Large upstream subsystems are referenced and verified at their supported interface and package boundary; Fenestra does not duplicate their upstream internal documentation.

## 8. Required companion documents

- [Specification catalogue](../README.md)
- [Architecture](../Architecture/specification.md)
- [Installation](../Installation/specification.md)
- [UI/UX](../UI/specification.md)
- [Drivers](../Drivers/specification.md)
- [Runtime](../Runtime/specification.md)
- [Network](../Network/specification.md)
- [Apps and packaging](../Apps/specification.md)
- [Security](../Security/specification.md)
- [Storage](../Storage/specification.md)
- [Administration](../Admin/specification.md)
- [QA and release](../QA/specification.md)
- [Formal verification](../Formal-Verification/specification.md)
- [Roadmap](../Roadmap/phase-plan.md)
