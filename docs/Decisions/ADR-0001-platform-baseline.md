# ADR-0001: Ubuntu/Kubuntu LTS as the Initial Platform Baseline

| Field | Value |
|---|---|
| Decision ID | ADR-0001 |
| Status | Proposed |
| Date | 2026-12-30 |
| Decision owner | Project maintainer |

## Context

Wunbuntu needs a maintainable Linux foundation with mature hardware enablement, desktop components, security updates, packaging and installation support. Building a new kernel and graphics/device ecosystem would consume project effort without directly delivering the intended desktop and AI product.

## Decision

Use Kubuntu 26.04 LTS as the initial candidate distribution baseline: Ubuntu 26.04 LTS underneath, KDE Plasma 6 desktop stack and the supported Ubuntu package/update ecosystem. The first target is x86-64 UEFI. Exact package versions and repository snapshots must be pinned in the build manifest after a clean image prototype.

The current Kubuntu release information identifies Plasma 6.6, Qt 6.10.2 and KDE Frameworks 6.24.0 for the 26.04 LTS release, with support through April 2029. These are upstream release facts, not a guarantee that every package remains at that exact version after updates.

## Alternatives considered

- Ubuntu GNOME base with a separately developed shell: rejected for the initial baseline because it adds more desktop-shell work before proving the product.
- Kubuntu 26.10 interim base: rejected as the first stable base because the project prioritizes LTS support and a longer maintenance window over latest interim packages.
- A new kernel: rejected because driver, graphics, storage and networking work would dominate the project and duplicate upstream engineering.

## Consequences

Positive: mature Linux kernel and package ecosystem; Qt/KDE support; familiar desktop customization; lower maintenance burden.

Negative: product depends on upstream release cadence and package compatibility; Ubuntu/Kubuntu updates must be tested before adoption; some proprietary hardware/firmware may have licence or distribution constraints.

## Verification / revisit criteria

Build a clean image, boot it under QEMU/UEFI, test installation and updates, validate hardware support and confirm that the chosen package baseline meets project maintenance requirements. Revisit if support cadence or required desktop customizations cannot be maintained.

## References

- https://documentation.ubuntu.com/release-notes/26.04/
- https://www.kubuntu.org/news/kubuntu-26-04-release-notes/
- https://www.kubuntu.com/download/
