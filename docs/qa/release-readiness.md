# Fenestra Release Readiness Report

| Field | Value |
|---|---|
| Document ID | WUN-QA-READY-001 |
| Version | 0.1.0 |
| Status | Engineering milestone report — **not a release sign-off** |
| Date | 2027-01-01 |
| Scope | Core image 0.1.0 (`fenestra-core-0.1.0-amd64.img`): console profile, FCL control plane, web desktop |
| Governing requirement | WUN-QA-015 (release readiness report), WUN-QA-013 (emulator evidence reported separately) |

## 1. Verdict

**Fenestra 0.1.0 is a pre-alpha engineering milestone, not a release candidate.**
Maintainer release sign-off is **not** requested and **not** granted by this document.

- 72 MUST capabilities are defined in the capability matrix. 5 carry emulator-verified evidence, 17 are in progress, and **50 have not been started**. A product with unstarted MUST capabilities cannot be released (WUN-QA-008).
- All hardware-dependent MUST items remain unverified on physical hardware. Everything marked "Verified (emulated)" below passed under QEMU/TCG only (WUN-QA-013).
- No installer exists (WUN-COMP-001, WUN-QA-012); the image is a pre-built disk image.

## 2. Evidence inventory

| Evidence | Result | Artefact |
|---|---|---|
| QEMU/UEFI acceptance suite | **57 passed, 0 failed** of 57 checks; boot to login 58 s (OVMF, TCG, 2 vCPU, 2048 MB) | [qemu-test-report.md](qemu-test-report.md), `build/out/qemu-test-report.json` |
| Web desktop browser suite | **23 passed, 0 failed** of 23 checks (headless Chromium against the image) | [desktop-gui-report.md](desktop-gui-report.md), `build/out/gui/*.png` |
| Rust unit tests | 68 passed across 7 crates (`cargo test --workspace`) | CI log |
| Static checks | `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean | CI log |
| Dafny proofs | 37 verification obligations verified (ApprovalStateMachine 16, CapabilityPolicy 6, MemoryLifecycle 15) with Dafny 4.10.0 / Z3 4.12.1 | [formal/README.md](../formal/README.md) |
| Web desktop build | `npm run build` type-checks and bundles to `desktop/dist` | CI log |
| Image provenance | SHA-256 package verification against the Ubuntu `resolute` InRelease; SBOM (CycloneDX) and provenance record emitted | `build/out/SHA256SUMS`, `fenestra-0.1.0-sbom.cdx.json`, `fenestra-0.1.0-provenance.json` |

## 3. What this milestone demonstrates

1. **Boot chain.** A rootless-built x86-64 UEFI disk image boots through OVMF, the Ubuntu-signed shim and GRUB, a hand-built initramfs and systemd to a PAM console login, with no failed units, in 58 s under software emulation.
2. **A working AI control plane.** 111 typed FCL commands across 16 domains are parsed, canonicalised, policy-checked and dispatched by an unprivileged per-user broker. Risk tiers R0–R3, scope grants, single-use digest-bound approvals, `@ref` handles, home-scoped file access, a stop control, argument-free audit and user-controlled memory are implemented in Rust and exercised end-to-end inside the VM.
3. **A narrow privileged boundary.** The only root path is a 300-line setuid C helper with a fixed operation set, group-gated (`fenestra-privileged`), reached only after grant and exact-action approval. Destructive capabilities (`storage:format`, `power:control`, `browser:read`) are opt-in and denied by default.
4. **Formal models.** The approval state machine, capability policy and memory lifecycle are modelled in Dafny and verified; the models' relation to the implementation is documented and bounded in [formal/README.md](../formal/README.md) and ADR-0003.
5. **A web desktop prototype** (React/Vite) served by `fenestra-desktop` with per-boot token authentication, FCL plan/execute panels and a human terminal, kept strictly separate from the AI plane.

## 4. Capability reconciliation (WUN-QA-008, WUN-QA-015)

States: **Not started** – no implementation; **In progress** – some implementation, incomplete or unverified; **Implemented** – code complete, no acceptance evidence; **Verified (emulated)** – passed the named checks under QEMU. No capability is marked *Verified* on hardware or *Released*.

| ID | Capability | Priority | State | Evidence | Limitation / note |
|---|---|---|---|---|---|
| WUN-COMP-001 | Install from bootable media | MUST | Not started | none | — |
| WUN-COMP-002 | UEFI boot and supported Secure Boot path | MUST | Verified (emulated UEFI only) | `boot.uefi_to_login` (QEMU suite) | OVMF -> Ubuntu shim -> signed GRUB -> initramfs -> systemd. Secure Boot was not enabled in the firmware and no physical hardware was tested. |
| WUN-COMP-003 | First boot, initial account and system setup | MUST | In progress | `identity.user` | The core image ships one pre-created first user (`fenestra`). There is no guided first-run flow yet. |
| WUN-COMP-004 | Upgrade and security updates | MUST | In progress | `fcl.update_check` | Ubuntu archive sources, keyring and dpkg status are seeded; `apt-install`/`apt-upgrade` exist in the privileged helper. No upgrade or security-update test has run. |
| WUN-COMP-005 | Recovery environment and boot repair | MUST | In progress | `fcl.recovery_list` | The initramfs offers a recovery shell and honours `init=`; the boot menu lists installed kernels. No boot-repair test has run. |
| WUN-COMP-006 | Backup and restore user data | MUST | Not started | none | — |
| WUN-COMP-007 | Rollback or snapshot recovery | SHOULD | Not started | none | — |
| WUN-COMP-008 | Language, region, keyboard and time-zone setup | MUST | Not started | none | — |
| WUN-COMP-009 | Installation beside another operating system | SHOULD | Not started | none | — |
| WUN-COMP-010 | Live session or try-before-install mode | SHOULD | Not started | none | — |
| WUN-COMP-011 | Application launcher and application discovery | MUST | Not started | none | — |
| WUN-COMP-012 | Persistent panel/taskbar and pinned applications | MUST | Not started | none | — |
| WUN-COMP-013 | Window move, resize, maximize, minimize and close | MUST | Not started | none | — |
| WUN-COMP-014 | Window snapping and tiling workflows | MUST | Not started | none | — |
| WUN-COMP-015 | Task switching and window previews | MUST | Not started | none | — |
| WUN-COMP-016 | Multiple virtual desktops/workspaces | MUST | Not started | none | — |
| WUN-COMP-017 | Overview or workspace overview | SHOULD | Not started | none | — |
| WUN-COMP-018 | File manager and common file operations | MUST | In progress | `file.create`, `file.read`, `file.mkdir_list`, `file.copy`, `file.move`, `file.search`, `file.info` (QEMU suite) | Create, read, copy, move, search and metadata are verified through the FCL file adapter with home-scoped path checks. The web desktop's explorer component is a prototype and no KDE file manager is in the core image. |
| WUN-COMP-019 | File search and desktop search | MUST | In progress | `file.search` | Content search under the user's home through FCL is verified; there is no indexed desktop search. |
| WUN-COMP-020 | Notifications and notification history | MUST | Not started | none | — |
| WUN-COMP-021 | System tray/status area and quick controls | MUST | Not started | none | — |
| WUN-COMP-022 | Lock screen, unlock and session logout | MUST | Not started | none | — |
| WUN-COMP-023 | Desktop appearance, themes, wallpaper and icons | MUST | Not started | none | — |
| WUN-COMP-024 | Multi-monitor and display configuration | MUST | Not started | none | — |
| WUN-COMP-025 | Clipboard operations and history | SHOULD | Not started | none | — |
| WUN-COMP-026 | Screenshot, screen recording and screen-capture permissions | MUST | Not started | none | — |
| WUN-COMP-027 | Archive creation and extraction | MUST | Not started | none | — |
| WUN-COMP-028 | Terminal and command-line access | MUST | In progress | `boot.uefi_to_login`, `shell.human_sudo_works` | Console login to bash with working sudo is verified. The web desktop ships a browser terminal that has not been acceptance-tested. |
| WUN-COMP-029 | Task Manager-equivalent resource and process inspection | MUST | In progress | none | A task-manager component exists in the web desktop prototype; it is not tested. |
| WUN-COMP-030 | Desktop widgets and configurable panels | SHOULD | Not started | none | — |
| WUN-COMP-031 | Full keyboard navigation and shortcuts | MUST | Not started | none | — |
| WUN-COMP-032 | Screen reader and speech accessibility | MUST | Not started | none | — |
| WUN-COMP-033 | Magnification, contrast and visual accommodations | MUST | Not started | none | — |
| WUN-COMP-034 | On-screen keyboard and touch input | MUST | Not started | none | — |
| WUN-COMP-035 | Reduced motion and sound/notification accommodations | SHOULD | Not started | none | — |
| WUN-COMP-036 | Multiple keyboard layouts, input methods and languages | MUST | Not started | none | — |
| WUN-COMP-037 | Braille and alternative input devices | SHOULD | Not started | none | — |
| WUN-COMP-038 | CPU, memory and chipset support | MUST | Not started | none | — |
| WUN-COMP-039 | Graphics acceleration and display drivers | MUST | Not started | none | — |
| WUN-COMP-040 | Audio input/output and device selection | MUST | Not started | none | — |
| WUN-COMP-041 | Microphone permissions and audio privacy | MUST | Not started | none | — |
| WUN-COMP-042 | Wi-Fi and Ethernet | MUST | In progress | `network.dhcp_lease`, `fcl.network_status`, `fcl.network_list` | Ethernet DHCP through NetworkManager is verified on the emulated virtio NIC. Wi-Fi is untested. |
| WUN-COMP-043 | Bluetooth pairing and peripheral support | MUST | Not started | none | — |
| WUN-COMP-044 | USB device discovery and safe removal | MUST | Not started | none | — |
| WUN-COMP-045 | Camera and webcam access | MUST | Not started | none | — |
| WUN-COMP-046 | Printers and print queues | MUST | Not started | none | — |
| WUN-COMP-047 | Scanners and document capture | SHOULD | Not started | none | — |
| WUN-COMP-048 | Touchpad, keyboard, mouse and pointing devices | MUST | Not started | none | — |
| WUN-COMP-049 | Battery, charging and power profiles | MUST | Not started | none | — |
| WUN-COMP-050 | Suspend, resume, hibernate and lid actions | MUST | Not started | none | — |
| WUN-COMP-051 | External/removable storage | MUST | Not started | none | — |
| WUN-COMP-052 | Sensors, biometrics and special device functions | CONDITIONAL | Not started | none | — |
| WUN-COMP-053 | Media playback, codecs and media libraries | MUST | Not started | none | — |
| WUN-COMP-054 | Display casting and wireless display | OPTIONAL | Not started | none | — |
| WUN-COMP-055 | Game controllers and specialized peripherals | SHOULD | Not started | none | — |
| WUN-COMP-056 | IPv4/IPv6, routing and DNS | MUST | In progress | `network.dhcp_lease` | IPv4 addressing and resolver configuration are verified; IPv6 is untested. |
| WUN-COMP-057 | DHCP, static addressing and connection profiles | MUST | In progress | `fcl.network_list` | DHCP connection profiles are listed; static addressing was not exercised. |
| WUN-COMP-058 | VPN and proxy configuration | MUST | Not started | none | — |
| WUN-COMP-059 | Captive portal and public Wi-Fi workflow | SHOULD | Not started | none | — |
| WUN-COMP-060 | Hotspot and connection sharing | SHOULD | Not started | none | — |
| WUN-COMP-061 | Network file sharing and discovery | SHOULD | Not started | none | — |
| WUN-COMP-062 | Remote desktop and remote assistance | SHOULD | Not started | none | — |
| WUN-COMP-063 | OpenSSH and remote administration | SHOULD | Not started | none | — |
| WUN-COMP-064 | Offline desktop operation | MUST | Not started | none | — |
| WUN-COMP-065 | Time synchronization and regional services | MUST | Not started | none | — |
| WUN-COMP-066 | Ubuntu system package management | MUST | In progress | `fcl.update_check` | APT sources and package status are seeded and read-only update checks work. Installing or removing packages through the helper is implemented but untested. |
| WUN-COMP-067 | Sandboxed desktop application distribution | MUST | Not started | none | — |
| WUN-COMP-068 | Snap package compatibility | CONDITIONAL | Not started | none | — |
| WUN-COMP-069 | Third-party repository and installer policy | MUST | Not started | none | — |
| WUN-COMP-070 | Application catalogue and updates | MUST | Not started | none | — |
| WUN-COMP-071 | Linux application ABI and desktop integration | MUST | Not started | none | — |
| WUN-COMP-072 | File associations, URI handlers and notifications | MUST | Not started | none | — |
| WUN-COMP-073 | Browser and web application support | MUST | Not started | `fcl.browser_unsupported_truthful` | The browser adapter exists but reports itself unsupported until an authorized browser profile backend is installed. |
| WUN-COMP-074 | Office, PDF and document workflows | SHOULD | Not started | none | — |
| WUN-COMP-075 | Developer terminal, shells and common build tools | MUST | Not started | none | — |
| WUN-COMP-076 | Programming language and SDK support | SHOULD | Not started | none | — |
| WUN-COMP-077 | Containers and local virtualization | SHOULD | Not started | none | — |
| WUN-COMP-078 | Windows application compatibility | OPTIONAL | Not started | none | — |
| WUN-COMP-079 | Windows kernel drivers and native Windows system components | OUT | Not started | none | — |
| WUN-COMP-080 | POSIX/Linux command-line interfaces | MUST | In progress | `identity.os_release`, `shell.human_sudo_works` | bash and core POSIX utilities are present and the human shell is verified; a full utility audit has not run. |
| WUN-COMP-081 | Win32, COM and WinRT API compatibility | OUT | Not started | none | — |
| WUN-COMP-082 | Developer environments and SDK documentation | SHOULD | Not started | none | — |
| WUN-COMP-083 | Local user accounts, groups and permissions | MUST | In progress | `identity.user`, `security.helper_mode` | First user, sudo group and the `fenestra-privileged` helper group are verified. User creation/deletion through FCL is implemented but untested. |
| WUN-COMP-084 | Login, authentication, lock and session policies | MUST | In progress | `boot.uefi_to_login` | PAM console login is verified. Lock screen, session logout and policy configuration are untested. |
| WUN-COMP-085 | Biometric authentication | CONDITIONAL | Not started | none | — |
| WUN-COMP-086 | Credential store, keyring and secret handling | MUST | Not started | none | — |
| WUN-COMP-087 | System-disk encryption and encrypted removable-media handling | MUST | Not started | none | — |
| WUN-COMP-088 | Firewall and network access controls | MUST | Not started | none | — |
| WUN-COMP-089 | Application sandboxing and permissions | MUST | Not started | none | — |
| WUN-COMP-090 | System integrity and boot trust | MUST | In progress | `boot.uefi_to_login` | The Ubuntu-signed shim and GRUB are used, but Secure Boot enforcement was not tested and the root filesystem is not encrypted. |
| WUN-COMP-091 | Vulnerability remediation and security response | MUST | Not started | none | — |
| WUN-COMP-092 | Logs, diagnostics and privacy-conscious audit | MUST | Verified (emulated) | `audit.structured_without_arguments`, `fcl.diagnostics_run` (QEMU suite) | The broker writes structured, argument-free audit records; diagnostics report health through FCL. |
| WUN-COMP-093 | System configuration and device administration | MUST | In progress | `settings.set_persists`, `settings.schema_rejects_bad_value` | Schema-validated settings through FCL are verified; there is no administration UI. |
| WUN-COMP-094 | Resource and storage health monitoring | SHOULD | Not started | none | — |
| WUN-COMP-095 | Parental, kiosk and restricted-user modes | OPTIONAL | Not started | none | — |
| WUN-COMP-096 | Device policy and fleet enrollment | OPTIONAL | Not started | none | — |
| WUN-COMP-097 | Integrated assistant entry point | MUST | In progress | `planner.nl_to_fcl` | A rule-based planner turns a narrow set of natural-language requests into FCL. No language model is integrated. |
| WUN-COMP-098 | Scoped tool execution and action preview | MUST | Verified (emulated) | `approval.*`, `security.*`, `grants.*`, `os_auth.*` (QEMU suite); `ApprovalStateMachine.dfy`, `CapabilityPolicy.dfy`; 68 unit tests | Grants, risk tiers, exact-action approvals (single use, 120 s, digest-bound), path scoping, parser rejection and opt-in destructive capabilities are verified in the emulator. Formal proofs cover the abstract models only. |
| WUN-COMP-099 | User-inspectable persistent memory | MUST | Verified (emulated) | `memory.remember_list`, `memory.refuses_credentials`, `memory.forget` (QEMU suite); `MemoryLifecycle.dfy` | Memory is user-inspectable, scoped, expiring and refuses credential-like content. |
| WUN-COMP-100 | Plugin/MCP extension model | SHOULD | Not started | none | — |
| WUN-COMP-101 | Offline assistant capability | SHOULD | Not started | none | — |
| WUN-COMP-102 | External model and cloud-provider integration | OPTIONAL | Not started | none | — |
| WUN-COMP-103 | Automation and scheduled tasks | SHOULD | Not started | none | — |
| WUN-COMP-104 | Agent failure isolation and graceful fallback | MUST | Verified (emulated) | `control.stop_blocks_resume_restores`, `fcl.browser_unsupported_truthful`, `fcl.backlight_unsupported_truthful` (QEMU suite) | The stop control blocks the AI plane, unsupported functions report themselves honestly, and the broker fails closed. |
| WUN-COMP-105 | Directory services and enterprise identity | OPTIONAL | Not started | none | — |
| WUN-COMP-106 | Centralized policy and device management | OPTIONAL | Not started | none | — |
| WUN-COMP-107 | Cloud file sync and online accounts | OPTIONAL | Not started | none | — |
| WUN-COMP-108 | Enterprise remote management and inventory | OPTIONAL | Not started | none | — |
| WUN-COMP-109 | High-performance computing, GPU compute and creator workloads | OPTIONAL | Not started | none | — |
| WUN-COMP-110 | Gaming and game compatibility | OPTIONAL | Not started | none | — |
| WUN-COMP-111 | Education/lab/kiosk deployment profiles | OPTIONAL | Not started | none | — |
| WUN-COMP-112 | Accessibility and low-resource device profiles | MUST | Not started | none | — |

## 5. Known limitations (WUN-QA-007)

- **Emulator-only evidence.** No physical hardware was used. Boot time, device support, suspend/resume, graphics, audio, Wi-Fi, Bluetooth and battery behaviour are unknown on real machines.
- **No desktop session.** The core image boots to a console. KDE Plasma 6 (the declared desktop profile) is not included and has never been started. The web desktop is a prototype served on `127.0.0.1:8080` inside the VM.
- **No installer.** WUN-COMP-001 and the whole WUN-QA-012 installer test set are open.
- **No Secure Boot or encryption testing.** Signed binaries are used, but firmware enforcement was not exercised; there is no LUKS, no TPM and no recovery-key flow (WUN-COMP-087, WUN-COMP-090).
- **No browser control.** The authorized-browser half of the AI specification has an adapter interface and scripted tests only; on the image it reports itself unsupported.
- **Rule-based planner only.** Natural-language planning covers a small template set; no model integration, plugin/MCP model (WUN-COMP-100) or offline assistant (WUN-COMP-101) exists.
- **First user is baked in.** Account name and password are fixed at build time (`fenestra` / `fenestra`); there is no first-run account creation.
- **Default grants are permissive for reversible actions.** `file:write` and `settings:write` are pre-granted with `auto_r2`; this is a product decision that needs maintainer confirmation before any wider distribution.
- **Package management is seeded, not exercised.** APT sources and dpkg status are written by the build; no install, upgrade or removal has been tested on the image.

## 6. Open defects

| ID | Description | Impact | Status |
|---|---|---|---|
| RD-001 | NetworkManager must be reachable from the broker's service context; the unit now orders after `dbus.service`. | `network status` previously fell back to a kernel view | Fixed; verify `fcl.network_status` |
| RD-002 | Rootless extraction skips maintainer scripts, so `sudo`, `awk`, `pager`, `editor` and other `update-alternatives` links were missing. | No human sudo on earlier images | Fixed; `replay_alternatives()` in `image/build_image.py` |
| RD-003 | The setuid helper was `root:root` `4750`, so the unprivileged broker could not execute it and every privileged operation failed as "unsupported". | No power or storage operation could run | Fixed; ownership `root:fenestra-privileged`; see `security.helper_mode` |
| RD-006 | `/lib` was a real directory instead of the merged-usr symlink, so kernel modules could not load and the EFI partition never mounted. | Module loading, EFI System Partition mount | Fixed; `ensure_merged_usr()`; see `kernel.modules_loadable_esp_mounted` |
| RD-007 | `/api/catalogue` panicked (serde cannot serialize `ArgType::Enum`), and the desktop read `/api/proxy` responses without unwrapping `{ok, result}`, so grants, memory and the stopped state were never shown. | Desktop permissions/memory views, command search, stop/resume | Fixed; see `desktop-gui-report.md` |
| RD-004 | The desktop's original mock-up (simulated boot/lock/PIN, invented apps and data) was replaced by broker-backed views; visual polish and accessibility audits (WUN-COMP-031/032) are still open. | Accessibility, polish | Open |
| RD-005 | Suite runs under TCG; a full run takes 15–25 minutes and reboot/shutdown checks depend on `power:control` being granted in the test. | CI duration | Accepted |

## 7. Deferred SHOULD items (WUN-QA-011)

23 SHOULD-priority capabilities are not started (for example WUN-COMP-007 rollback, WUN-COMP-009 side-by-side installation, WUN-COMP-010 live session, WUN-COMP-025 clipboard history, WUN-COMP-058-adjacent VPN/proxy flows where marked SHOULD, WUN-COMP-063 OpenSSH, WUN-COMP-100 plugin model, WUN-COMP-101 offline assistant). **Rationale:** the milestone concentrates on the AI control plane, boot chain and verification foundation; each deferral is a visible limitation because none of them is advertised as supported. These deferrals still require maintainer approval under WUN-QA-011 before any release.

## 8. Exceptions and claims deliberately not made (WUN-QA-016)

- No Windows API, driver, application or enterprise compatibility is claimed (WUN-COMP-078 to 081, 105, 106, 108).
- No Flatpak, Snap or third-party repository support is claimed (WUN-COMP-067 to 069).
- No accessibility support is claimed (WUN-COMP-031 to 037, 112).
- Dafny results are not presented as proof of the running OS.

## 9. Sign-off

| Role | Name | Decision | Date |
|---|---|---|---|
| Maintainer release sign-off | _pending_ | Not requested | — |
