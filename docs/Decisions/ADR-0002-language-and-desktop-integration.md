# ADR-0002: Rust-First Fenestra Services with C/C++ at System and Desktop Boundaries

| Field | Value |
|---|---|
| Decision ID | ADR-0002 |
| Status | Proposed |
| Date | 2026-12-30 |
| Decision owner | Project maintainer |

## Context

The project prefers Rust but must integrate with a Linux ecosystem in which the kernel and many mature desktop components use C and C++. The UI needs to reuse KDE/Qt capabilities rather than build text rendering, accessibility, input methods, compositing and window management from scratch.

## Decision

- Rust is the default for new Fenestra-owned daemons, policy logic, AI orchestration, system integration and CLI tools.
- C is used where required by Linux kernel code, low-level system interfaces and established libraries.
- C++ is used where direct KDE/Qt integration or upstream component extension makes it the practical choice.
- Architecture-specific assembly is limited to small, isolated low-level stubs when unavoidable.
- Qt Quick/Kirigami and QML are permitted for declarative KDE UI integration; this does not create a general additional core implementation language.
- Avoid replacing upstream subsystems merely to achieve language uniformity.
- The human-facing command line remains a Unix-like shell; the AI-facing Fenestra Command Language (FCL) is a domain-specific command DSL/IR, not a general-purpose implementation language or a replacement for Rust, C or C++.
- FCL command plans are parsed into typed operations and dispatched through capability interfaces; they are never evaluated by a shell.
- The human-facing command line remains a Unix-like shell; the AI-facing Fenestra Command Language (FCL) is a domain-specific command DSL/IR, not a general-purpose implementation language or a replacement for Rust, C or C++.
- FCL command plans are parsed into typed operations and dispatched through capability interfaces; they are never evaluated by a shell.

## Consequences

The project has more than one implementation language, but each boundary has a clear reason. Rust services need stable IPC contracts to reduce FFI coupling. C/C++ modules require explicit ownership, memory-safety review and test coverage. Fenestra must keep custom patches small and upstreamable.

## Verification / revisit criteria

Every new language or runtime requires an ADR. New C/C++ must justify why Rust or an existing upstream component is unsuitable. Cross-language boundaries must have typed, documented interfaces and integration tests.

## References

- https://docs.kernel.org/process/programming-language.html
- https://develop.kde.org/hig/kde_app_design/
- https://www.kubuntu.org/news/kubuntu-26-04-release-notes/
