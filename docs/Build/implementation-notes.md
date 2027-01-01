# Fenestra build — implementation notes (WUN-BUILD-001..014)

**Reproducibility level achieved: 1** (clean checkout and pinned inputs produce
a bootable image). Level 2/3 are not claimed.

## Pipeline

| Stage | Script | Output |
|---|---|---|
| 1–2 validate inputs, resolve packages | `image/resolve_packages.py` | `build/pkg/package-manifest.json` (name, version, SHA-256, source suite for every package) |
| 3 assemble root filesystem | `image/build_image.py` | `build/rootfs` (214 Ubuntu 26.04 packages) |
| 4 Fenestra overlay, services, accounts | `image/overlay/`, `image/build_image.py` | systemd units, PAM, grants defaults, first-run user |
| 5 bootable media | `image/build_image.py` | initramfs, EFI System Partition (Ubuntu shim + signed GRUB), GPT disk image with ext4 root |
| 6 checksums, SBOM, provenance | `image/build_image.py` | `SHA256SUMS`, `fenestra-<v>-sbom.cdx.json` (CycloneDX), `fenestra-<v>-provenance.json` |
| 7–8 QEMU/UEFI boot and acceptance tests | `tests/qemu/vm.py`, `tests/qemu/suite.py` | `docs/qa/qemu-test-report.md` |
| formal verification | `formal/*.dfy` | see `formal/README.md` |

One command: `image/build.sh` (resolves, builds the Rust workspace, assembles
the image). The scripts run **without root**: packages are extracted with
`dpkg-deb -x`, the ext4 image with `mke2fs -d`, the ESP with `mkfs.fat`/`mtools`,
the partition table with `sfdisk`, and ownership/setuid bits are applied to the
finished image with `debugfs` (WUN-BUILD-008/009: no host contamination, no
privileges, disposable work directories).

## Toolchain pins

| Tool | Version | Source |
|---|---|---|
| Rust | see `rust-toolchain.toml` (1.101.0) | rustup |
| QEMU | 10.0.13 | Debian 13 package, user-space |
| OVMF (UEFI) | 2025.02 | Debian 13 `ovmf` |
| GRUB | 2.14 (Ubuntu `grub-efi-amd64-signed`) | from the image's own packages |
| shim | 15.8 (Ubuntu `shim-signed`) | from the image's own packages |
| Linux | 7.0.0-56-generic (Ubuntu 26.04) | signed Ubuntu archive |
| Dafny / Z3 / .NET | 4.10.0 / 4.12.1 / 8.0 | `formal/README.md` |
| Node (web desktop build) | 24 | host |

## Package inputs (WUN-BUILD-001/004/005)

`image/manifest.toml` declares the base release (Ubuntu 26.04 LTS `resolute`,
suites `resolute`, `resolute-updates`, `resolute-security`; components `main`,
`universe`), architecture, mirror, the Ubuntu archive signing key fingerprint
(`F6ECB3762474EDA9D21B7022871920D1991BC93C`) and the SHA-256 of the keyring
package. Every `InRelease` is signature-verified with `gpgv`; every
`Packages.gz` is checked against the `InRelease` hash list; every `.deb` is
checked against the `SHA256` in `Packages`. Any mismatch, missing input or
unresolved dependency aborts the build.

The core profile explicitly excludes `linux-firmware-*` (≈650 MB the kernel
image package depends on) because a QEMU virtio machine needs no firmware; the
exclusion is recorded in the package manifest. The desktop profile keeps them.

Ubuntu *Essential* packages (`libc-bin`, `debianutils`, `perl-base`, …) are
listed explicitly: they are not a dependency of anything, so a dependency
resolver that does not implement the Essential field would otherwise omit them.

## What the maintainer scripts would have done

No package maintainer script runs during a rootless extraction. The build
replicates the ones that matter for a bootable, login-capable system:

- `libpam-runtime` → writes the expanded `common-*` PAM stacks (the shipped
  files are templates with `$auth_primary` placeholders).
- setuid/setgid bits on `login`, `sudo`, `su`, `passwd`, … (applied by postinsts,
  stripped by non-root tar extraction) — restored with `debugfs`.
- `update-ca-certificates` → `ca-certificates` bundle (112 certificates).
- `ldconfig` cache, `depmod` for the kernel modules, `/etc/localtime`,
  `systemd-firstboot` masked (Fenestra owns first-run setup, WUN-COMP-003).
- NetworkManager's `10-globally-managed-devices.conf` removed so Ethernet is
  managed without a netplan-rendered profile.
- Merged-usr layout is normalised after extraction (`ensure_merged_usr()`):
  `linux-firmware` ships `./lib/firmware`, and when it is extracted before
  `base-files` it turns `/lib` into a real directory, so `/lib/modules` stops
  resolving and **no kernel module can load** (the FAT driver then fails to
  mount the EFI partition with "IO charset iso8859-1 not found").
- `update-alternatives` registrations are replayed from every package's
  postinst (`replay_alternatives()`), because on Ubuntu 26.04 even
  `/usr/bin/sudo` is an alternatives link to `sudo.ws`; `awk`, `pager`,
  `editor`, `which` and `visudo` are registered the same way and recorded in
  dpkg's own admin-file format so later upgrades stay consistent.
- The setuid helper must be `root:fenestra-privileged` mode `4750`: everything
  else in the image is `root:root`, which would make the helper unexecutable by
  the unprivileged broker and every privileged operation would report itself
  unsupported.
- The broker's systemd unit orders after `dbus.service` and
  `NetworkManager.service`; without D-Bus in its context `nmcli` fails and
  `network status` would fall back to a kernel-only view.
- Privileged adapters pass the broker's consumed approval nonce to the helper
  (`ExecCtx::approval_for_helper`), so both audit trails name the same
  approval; without a nonce the adapter denies before touching the helper.
- Image assembly copies zero blocks as holes so a 4 GiB image needs about
  0.5 GiB on the build host.

## Where the binaries live

Source lives in git; the 214 Ubuntu packages the image is assembled from are
normally re-fetched at build time and verified by SHA-256
(`vendor/ubuntu-package-manifest.json`). On the maintainer's instruction the
kernel image package is also committed under `vendor/kernel/`; the kernel
modules package (161.8 MB), the complete package set (266 MB) and the built
disk image are published as GitHub release assets because git on GitHub
rejects files over 100 MB.

## Secure Boot and encryption status (WUN-BOOT-002/006, WUN-SEC-012)

The boot chain is Ubuntu's shim + Canonical-signed GRUB, loaded by OVMF.
Testing was performed **without Secure Boot enabled**. The Fenestra first-party
binaries and the kernel are loaded by GRUB without signature enforcement; a
Secure Boot-enabled matrix (shim verification of GRUB, GRUB lockdown of the
unsigned initramfs) is not yet tested and must not be claimed. LUKS2 full-disk
encryption is not part of the core image (WUN-COMP-087 is upstream-provided in
the desktop profile and untested here).

## Known limitations

- No live/installer ISO: the deliverable is a preinstalled disk image
  (WUN-COMP-001 is deferred; see the release readiness report).
- Boot under pure software emulation takes several minutes; KVM or hardware is
  required for interactive use.
- Plasma 6 desktop profile is declared in the manifest but not built or tested
  in this environment.
