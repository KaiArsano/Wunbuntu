# Wunbuntu

Wunbuntu is a planned Ubuntu-based desktop operating system with an original, Windows-inspired desktop experience and an integrated, user-controlled AI assistant.

The project combines mature Linux infrastructure with Wunbuntu-owned integration, user experience, services, and verification. It is not a plan to reproduce the Windows source code or to write a new general-purpose kernel.

## Project status

**Status:** Specification-first; implementation has not started.

The current work establishes the system boundaries, technical baseline, subsystem specifications, build approach, and verification gates. A specification being present does not mean its subsystem is implemented, tested, or released.

## Product direction

- A familiar desktop workflow: application launcher, taskbar/panel, window management, file management, settings, notifications, accessibility, keyboard navigation, and desktop search.
- Ubuntu and Linux foundations for hardware support, networking, device management, updates, and application compatibility.
- A configurable desktop with original Wunbuntu visual assets and interaction design.
- An integrated, command-based AI control plane for the full supported laptop and explicitly selected browser profiles, with scoped permissions, user-controlled memory, sandboxed tools, explicit approval for consequential actions, and an extensible plugin/MCP interface.
- Flatpak and Flathub as an application distribution channel, alongside Ubuntu package management for system components.
- Formal specifications and Dafny verification for suitable state machines, policies, invariants, and service contracts.

## Important architectural boundary

The initial product is a Linux distribution / desktop platform built on an upstream Linux kernel and Ubuntu ecosystem. Wunbuntu will not replace the Linux kernel, reimplement every Windows subsystem, or write a complete driver and graphics stack from scratch. Upstream components will be reused under their respective licences, with Wunbuntu-owned code concentrated at the integration and product layers.

## Specifications

See [docs/README.md](docs/README.md) for the specification catalogue, architecture, subsystem boundaries, build plan, verification strategy, and roadmap. The [AI control-plane specification](docs/AI/specification.md) defines command-based control of the supported laptop and authorized browser profiles. The [platform capability and compatibility matrix](docs/Compatibility/feature-coverage-matrix.md) defines what Wunbuntu intends to provide, inherit, defer, or exclude when evaluated as an alternative to Windows 11 and Ubuntu/Kubuntu. The [installation specification](docs/Installation/specification.md) defines the installer and first-run requirements.

## Development policy

- Work on feature branches and merge through pull requests.
- Keep main protected.
- No direct pushes to main for routine development.
- Every subsystem change must identify the affected specification and verification evidence.
- Preserve upstream licence notices and record third-party components.
- Do not claim a feature is complete without its acceptance evidence.

## License

The repository currently contains an Apache-2.0 license. This license applies to Wunbuntu-authored repository content only where legally applicable. Third-party components retain their own licences and notices.
