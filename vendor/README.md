# Vendored binaries

Everything in Fenestra is built from source in this repository except the
Ubuntu packages the image is assembled from. Those are normally fetched at
build time by `image/resolve_packages.py` from the signed Ubuntu archive and
verified against the signed package indexes (every name, version and SHA-256
is listed in `ubuntu-package-manifest.json` here).

At the maintainer's request the Linux kernel binary itself is also kept in
git so a clone contains the kernel without network access:

| File | What it is | Licence |
|---|---|---|
| `kernel/linux-image-7.0.0-56-generic_7.0.0-56.56_amd64.deb` | Ubuntu's signed x86-64 kernel image package for 7.0.0-56-generic (the `vmlinuz` that boots the core image) | GPL-2.0 (Linux); Ubuntu build 7.0.0-56.56 |
| `ubuntu-package-manifest.json` | Every Ubuntu package in the core image with version, SHA-256 and archive URL | metadata |

The kernel modules package (`linux-modules-7.0.0-56-generic`, 161.8 MB), the
remaining 212 packages (266 MB in total) and the built disk image exceed
GitHub's 100 MB limit for files in git. They are published as release assets
attached to the matching release of this repository, together with
`SHA256SUMS`. The complete, redistributable set is therefore on GitHub even
though only the kernel image fits in the commit.

Sources for every Ubuntu binary are published by Canonical at the version
recorded in the manifest (https://archive.ubuntu.com/ubuntu and
https://launchpad.net/ubuntu); the kernel's source package is `linux`
7.0.0-56.56. See `THIRD_PARTY.md` for the full notice.
