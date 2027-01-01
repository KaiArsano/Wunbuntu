# Third-party components

Fenestra-authored code in this repository is licensed under Apache-2.0 (see
`LICENSE`). Everything listed below keeps its own licence and notices; nothing
here re-licences upstream work.

## Inside the core image

The disk image is assembled from unmodified binary packages of **Ubuntu 26.04
LTS (resolute)**, including the Linux kernel, systemd, glibc, GNU coreutils,
bash, NetworkManager, PAM, sudo, kmod, e2fsprogs, dpkg/apt, GRUB, the Ubuntu
shim and OpenSSL. Each package keeps the licence its upstream project and
Ubuntu publish. Exact names, versions and SHA-256 digests are recorded in the
image's CycloneDX SBOM (`build/out/*-sbom.cdx.json`) and the build's package
manifest (`image/manifest.toml` is resolved by `image/resolve_packages.py`).

The kernel, shim and GRUB binaries are the Ubuntu-signed builds; their
signatures are preserved. The kernel image package is also vendored in
`vendor/kernel/` and the complete package set is published as a release asset;
both are unmodified Ubuntu binaries under their upstream licences (the Linux
kernel is GPL-2.0, sources at the versions recorded in
`vendor/ubuntu-package-manifest.json`). No Microsoft Windows code, assets or documentation
are included.

## Build-time and development tools

| Tool | Licence | Used for |
|---|---|---|
| Rust toolchain (1.101) | MIT / Apache-2.0 | control plane |
| crates: serde, serde_json, tokio, uuid, libc, sha2, axum, tower, portable-pty, async-trait | MIT / Apache-2.0 (per crate) | control plane |
| Node.js, React 18, Vite 5, Tailwind CSS 3, xterm 5, lucide-react | MIT | web desktop |
| Dafny 4.10, Z3 4.12 | MIT | formal verification |
| QEMU, OVMF (Debian), mtools, e2fsprogs, dpkg-deb, gcc | GPL-2.0 / LGPL / BSD (per project) | image build and tests, not shipped in the image beyond Ubuntu's own copies |

`Cargo.lock` and `desktop/package-lock.json` pin the exact versions used.

## Trademarks

"Fenestra" is the project's own name. Ubuntu, Kubuntu, KDE, Plasma, Flatpak,
Flathub, Microsoft Windows and all other product names are trademarks of their
respective owners and are used only to describe compatibility and provenance.
