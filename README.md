# Fenestra

**Fenestra is an AI-native Linux operating system.** It has two language surfaces: a familiar Unix-like shell for people and a compact, typed Fenestra Command Language (FCL) through which the AI operates the supported laptop and authorized browser environment.

The project combines mature Linux infrastructure with Fenestra-owned integration, user experience, services, and verification. It is not a plan to reproduce the Windows source code or to write a new general-purpose kernel.

## Project status

**Status:** Specification-first; the Fenestra OS implementation has not started. The maintainer reports that laptop/browser-control code already exists; it is awaiting inventory, security review and an integration decision.

The current work establishes the system boundaries, technical baseline, subsystem specifications, build approach, and verification gates. A specification being present does not mean its subsystem is implemented, tested, or released.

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

The repository currently contains an Apache-2.0 license. This license applies to Fenestra-authored repository content only where legally applicable. Third-party components retain their own licences and notices.
