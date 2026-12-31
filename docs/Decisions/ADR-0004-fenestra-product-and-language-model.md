# ADR-0004: Fenestra Product Identity and Dual-Language Interaction Model

| Field | Value |
|---|---|
| Decision ID | ADR-0004 |
| Status | Proposed |
| Date | 2026-12-31 |
| Decision owner | Project maintainer |

## Context

The former working product name, Wunbuntu, is discontinued because it is too close to an existing product name. The project needs an identity that describes its own direction. The product is also shifting from a conventional desktop with an AI assistant to an AI-native operating system with two deliberately separate language surfaces.

## Decision

1. The operating-system product name is **Fenestra**.
2. The human-facing terminal remains a familiar Unix-like shell with standard tools and established shell semantics.
3. The AI control plane uses **Fenestra Command Language (FCL)**: a compact, typed, line-oriented command DSL for supported laptop and browser operations.
4. Natural-language prompts are translated into FCL command plans. Natural language is not executed as shell text.
5. FCL is parsed to a typed command representation and executed only through registered capability adapters and the independent policy broker.
6. FCL is not a general-purpose shell or unrestricted scripting language. It cannot grant authority or bypass OS/browser security.
7. Existing stable requirement identifiers using the `WUN-` prefix are retained as historical trace identifiers for compatibility; new product-facing text uses Fenestra.

## Consequences

The human shell remains useful to developers and users who prefer direct control. FCL gives the AI a small, predictable command vocabulary and enables typed validation, compact task plans and minimal result references. Token savings are a measurable engineering objective, not an assumed property of short syntax. Existing laptop/browser-control code must be reviewed for reuse before replacement decisions.

The repository and repository URL are technical hosting identifiers; product branding in documentation and the eventual OS image must use Fenestra. Repository renaming is a separate hosting operation.

## Verification / revisit criteria

- FCL grammar, parser and canonical AST are specified and tested.
- Shell commands cannot be confused with FCL commands or silently escalated.
- All FCL operations are traceable to a typed capability, adapter, policy and test.
- Token-efficiency and task-reliability claims are supported by benchmarks.
- Existing code receives architecture, licensing, security and test review before reuse.

## References

- [Fenestra language architecture](../AI/language-architecture.md)
- [AI control plane](../AI/specification.md)
- [Architecture](../Architecture/specification.md)
- [Security](../Security/specification.md)
