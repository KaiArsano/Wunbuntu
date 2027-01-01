# Fenestra

**Fenestra is an AI-native Linux operating system.** It has two language surfaces: a familiar Unix-like shell for people and a compact, typed Fenestra Command Language (FCL) through which the AI operates the supported laptop and authorized browser environment.

The project combines mature Linux infrastructure with Fenestra-owned integration, user experience, services, and verification. It is not a plan to reproduce the Windows source code or to write a new general-purpose kernel.

## Project status

**Status:** Implementation in progress — a first bootable core image and the AI control plane exist. This is a pre-alpha engineering milestone, not a release; most MUST capabilities in the [capability matrix](docs/Compatibility/feature-coverage-matrix.md) are not implemented yet. The per-capability state, evidence and limitations are tracked honestly in the [release readiness report](docs/qa/release-readiness.md).

What exists today (all runtime evidence is QEMU/TCG emulator evidence, see [docs/qa](docs/qa)):

- **A rootless, reproducible x86-64 UEFI disk image build** (`image/`) from verified Ubuntu 26.04 LTS packages: OVMF → Ubuntu-signed shim → signed GRUB → hand-built initramfs → systemd → PAM console login, booting to a login prompt in under a minute under software emulation, with NetworkManager DHCP, working `sudo` and no failed units.
- **The Fenestra control plane in Rust** (`crates/`): the FCL lexer, parser and type checker; a versioned catalogue of 111 typed commands in 16 domains; the policy broker (per-capability grants, risk tiers R0–R3, single-use digest-bound approvals, scoped `@ref` handles, a stop control, argument-free audit); typed adapters; a rule-based planner; and user-controlled memory that refuses credentials. 68 unit tests, `clippy -D warnings` clean.
- **A narrow privileged boundary** (`helper/`): a setuid C helper with a fixed operation set — the only root path — reachable solely through a grant plus a consumed approval and group-gated to the broker's user.
- **A web desktop** (`desktop/`, React + Vite) served by `fenestra-desktop` with a per-boot token. Every fact it shows is read from the system through FCL and every action is policy-checked; it has no simulated boot, lock screen or invented apps.
- **Formal models** (`formal/`): Dafny proofs for the approval state machine, capability policy and memory lifecycle (37 verified obligations), with a documented mapping to the implementation.
- **Acceptance suites** (`tests/qemu/`): a serial-console QEMU suite and a headless-browser desktop suite, both publishing reports under `docs/qa/`.

Not yet available: an installer, the KDE Plasma desktop session, Secure Boot and disk-encryption testing, browser control, a model-backed planner, and hardware evidence. Nothing here should be installed on or relied upon for a daily-use machine yet.

### Build and test

```sh
cargo build --release --workspace && cargo test --workspace          # control plane
(cd desktop && npm ci && npm run build)                              # web desktop
python3 image/resolve_packages.py && python3 image/build_image.py     # disk image (rootless, no KVM needed)
python3 tests/qemu/suite.py                                          # QEMU/UEFI acceptance
python3 tests/qemu/desktop_gui.py                                    # browser-driven desktop test
```

See [docs/Build/implementation-notes.md](docs/Build/implementation-notes.md) for toolchain pins and the package/build details.

## Product direction

- A familiar desktop workflow: application launcher, taskbar/panel, window management, file management, settings, notifications, accessibility, keyboard navigation, and desktop search.
- Ubuntu and Linux foundations for hardware support, networking, device management, updates, and application compatibility.
- A configurable desktop with original Fenestra visual assets and interaction design.
- An AI control plane that translates natural-language goals into compact FCL command sequences for laptop and browser operations, with scoped permissions, user-controlled memory, sandboxed tools and approval for consequential actions.
- Flatpak and Flathub as an application distribution channel, alongside Ubuntu package management for system components.
- Formal specifications and Dafny verification for suitable state machines, policies, invariants, and service contracts.

## Two-language interaction model

- **Human interface:** a familiar Unix-like terminal, standard command-line utilities, scripts, pipes and normal desktop controls. Fenestra does not replace the user's shell with an AI-only interface.
- **AI control language:** Fenestra Command Language (FCL), a small, typed, line-oriented language for application, system, file, device and browser operations. Natural-language prompts are translated into FCL; the AI does not turn user text into unrestricted shell commands.

See [Fenestra's language architecture](docs/AI/language-architecture.md) for syntax, examples, execution boundaries and token-efficiency design.

## Important architectural boundary

The initial product is a Linux distribution / desktop platform built on an upstream Linux kernel and Ubuntu ecosystem. Fenestra will not replace the Linux kernel, reimplement every Windows subsystem, or write a complete driver and graphics stack from scratch. Upstream components will be reused under their respective licences, with Fenestra-owned code concentrated at the integration and product layers.

## Specifications

See [docs/README.md](docs/README.md) for the specification catalogue, architecture, subsystem boundaries, build plan, verification strategy, and roadmap. The [AI control-plane specification](docs/AI/specification.md) defines the full supported laptop and authorized-browser command domains. The [platform capability and compatibility matrix](docs/Compatibility/feature-coverage-matrix.md) defines what Fenestra intends to provide, inherit, defer, or exclude when evaluated as an alternative to Windows 11 and Ubuntu/Kubuntu. The [installation specification](docs/Installation/specification.md) defines the installer and first-run requirements.

## Development policy

- Work on feature branches and merge through pull requests.
- Keep main protected.
- No direct pushes to main for routine development.
- Every subsystem change must identify the affected specification and verification evidence.
- Preserve upstream licence notices and record third-party components.
- Do not claim a feature is complete without its acceptance evidence.

## License

The repository contains an Apache-2.0 license. This license applies to Fenestra-authored repository content only where legally applicable. Third-party components retain their own licences and notices; see [THIRD_PARTY.md](THIRD_PARTY.md) and the image SBOM.
