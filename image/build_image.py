#!/usr/bin/env python3
"""Fenestra image pipeline, stages 3-8 (WUN-BUILD-006, -010).

Run under fakeroot (see build.sh) so that file ownership inside the image is
recorded as root without the build host needing root (WUN-BUILD-008).

Assembles a bootable x86-64 UEFI disk image from the verified package closure
produced by resolve_packages.py, without root:

  3. extract every .deb into build/rootfs (dpkg-deb -x)
  4. apply the Fenestra overlay, first-party binaries and accounts
  5. build the initramfs (busybox + recovery shell), the EFI System Partition
     (Ubuntu shim + signed GRUB) and a GPT disk image with an ext4 root
  6. emit SHA256SUMS, a CycloneDX SBOM and a provenance record

Reproducibility level: 1 (clean checkout + pinned inputs produce a bootable
image). Timestamps and the ext4 UUID are fixed to the release version so
repeat builds are comparable.
"""
import argparse
import gzip
import itertools
import shlex
import tempfile
import hashlib
import io
import json
import os
import shutil
import stat
import subprocess
import sys
import tomllib
import uuid as uuidlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run(cmd, **kw):
    r = subprocess.run(cmd, text=True, capture_output=True, **kw)
    if r.returncode != 0:
        sys.exit(f"command failed ({r.returncode}): {' '.join(map(str, cmd))}\n{r.stdout}\n{r.stderr}")
    return r.stdout


def sha256_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def cpio_newc(entries):
    """Minimal cpio 'newc' archive writer. entries: (name, mode, data, nlink, ino)."""
    out = io.BytesIO()
    ino = 100
    for name, mode, data, nlink in entries:
        nb = name.encode()
        fields = [ino, mode, 0, 0, nlink, 0, len(data), 0, 0, 0, 0, len(nb) + 1, 0]  # namesize includes the NUL
        header = ("070701" + "".join(f"{f:08x}" for f in fields)).encode()
        out.write(header)
        out.write(nb + b"\0")
        while out.tell() % 4:
            out.write(b"\0")
        out.write(data)
        while out.tell() % 4:
            out.write(b"\0")
        ino += 1
    trailer = b"TRAILER!!!\0"
    fields = [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, len(trailer), 0]  # trailer already carries its NUL
    out.write(("070701" + "".join(f"{f:08x}" for f in fields)).encode())
    out.write(trailer)
    while out.tell() % 512:
        out.write(b"\0")
    return out.getvalue()


INIT_SCRIPT = r"""#!/bin/busybox sh
# Fenestra initramfs: locate and mount the root filesystem, then hand over to
# systemd. On failure it drops to a diagnostic recovery shell instead of
# silently continuing (WUN-BOOT-003, WUN-BOOT-008). Every applet is invoked
# through the busybox binary itself so nothing depends on symlink installation.
B=/bin/busybox
$B mkdir -p /proc /sys /dev /newroot
$B mount -t proc proc /proc
$B mount -t sysfs sysfs /sys
$B mount -t devtmpfs devtmpfs /dev 2>/dev/null
ROOT=""
INIT=/sbin/init
for kv in $($B cat /proc/cmdline); do
  case "$kv" in
    root=*) ROOT="${kv#root=}" ;;
    init=*) INIT="${kv#init=}" ;;
  esac
done
$B echo "Fenestra initramfs: waiting for root device ${ROOT:-<none>}"
ok=0
i=0
while [ $i -lt 30 ]; do
  if [ -n "$ROOT" ] && [ -b "$ROOT" ] && $B mount -t ext4 -o ro "$ROOT" /newroot 2>/dev/null; then ok=1; break; fi
  i=$(($i+1))
  $B sleep 1
done
if [ $ok -eq 1 ]; then
  $B echo "Fenestra initramfs: mounted ${ROOT}; starting systemd"
  $B umount /proc
  $B umount /sys
  $B rm -f /newroot/etc/fenestra/initramfs-ok 2>/dev/null
  exec $B switch_root /newroot "$INIT"
fi
$B echo
$B echo "FENESTRA BOOT RECOVERY"
$B echo "stage: root filesystem mount"
$B echo "root device requested: ${ROOT:-none}"
$B echo "block devices present: $($B ls /dev | $B grep -E '^(vd|sd|nvme)' | $B tr '\n' ' ')"
$B echo "Nothing has been modified. Type 'reboot -f' to restart or investigate"
$B echo "with the busybox tools. User data is not touched by this shell."
$B echo
exec $B sh
"""

GRUB_CFG = """set timeout=3
set default=0
menuentry "Fenestra {version} (Linux {kernel})" --class fenestra {{
    search --no-floppy --fs-uuid --set=root {root_uuid}
    echo "Loading Fenestra {version}..."
    linux /boot/vmlinuz-{kernel} root=/dev/vda2 ro console=tty1 console=ttyS0,115200n8
    initrd /boot/initrd.img-fenestra
}}
menuentry "Fenestra {version} (recovery mode — previous kernels)" --class fenestra {{
    search --no-floppy --fs-uuid --set=root {root_uuid}
    linux /boot/vmlinuz-{kernel} root=/dev/vda2 ro single console=tty1 console=ttyS0,115200n8
    initrd /boot/initrd.img-fenestra
}}
"""


HELPER_REL = "/usr/libexec/fenestra-privileged-helper"


def verify_symlinks(img, rootfs):
    """Every symlink in the source tree must still be a symlink in the image.

    debugfs `sif <path> mode` silently turns a symlink into a regular file whose
    block-pointer field holds the target text; the kernel then aborts the
    journal the first time that path is used. Walk all symlinks and refuse to
    package the image if any of them changed type."""
    import re
    links = ["/" + p.relative_to(rootfs).as_posix() for p in rootfs.rglob("*")
             if p.is_symlink() and not any(ch in str(p) for ch in ' "\t\n')]
    script = Path(img).with_suffix(".links")
    script.write_text("\n".join(f"stat {l}" for l in links) + "\n")
    r = subprocess.run(["debugfs", "-f", str(script), str(img)], capture_output=True, text=True)
    script.unlink()
    types = re.findall(r"Inode:\s+\d+\s+Type:\s+(\w+)", r.stdout)
    if len(types) != len(links):
        sys.exit(f"symlink check could not read every symlink ({len(types)}/{len(links)}):\n{r.stderr[-800:]}")
    bad = [l for l, t in zip(links, types) if t != "symlink"]
    if bad:
        sys.exit(f"symlinks damaged in the filesystem image: {bad[:10]}")
    print(f"symlinks intact: {len(links)} checked")


def ensure_merged_usr(rootfs):
    """Ubuntu is merged-usr: /lib, /bin, /sbin and /lib64 are symlinks into
    /usr. A package extracted before base-files that ships a path under one of
    them (linux-firmware carries ./lib/firmware) turns the symlink into a real
    directory, after which /lib/modules does not resolve and no kernel module
    can be loaded. Merge the stray content back under /usr and restore the
    symlinks. Idempotent, so it runs on every build."""
    fixed = []
    for name in ("lib", "bin", "sbin", "lib64"):
        path = rootfs / name
        if path.is_symlink():
            continue
        target = rootfs / "usr" / name
        target.mkdir(parents=True, exist_ok=True)
        if path.is_dir():
            for child in sorted(path.iterdir()):
                dst = target / child.name
                if dst.exists() or dst.is_symlink():
                    if child.is_dir() and not child.is_symlink() and dst.is_dir():
                        shutil.copytree(child, dst, dirs_exist_ok=True)
                        shutil.rmtree(child)
                        continue
                    (shutil.rmtree if child.is_dir() and not child.is_symlink() else Path.unlink)(child)
                    continue
                shutil.move(str(child), str(dst))
        if path.exists():
            path.rmdir()
        path.symlink_to(f"usr/{name}")
        fixed.append(name)
    if fixed:
        print(f"merged-usr: restored {' -> '.join(f'/{n} -> usr/{n}' for n in fixed)}")


def fix_ownership(img, rootfs):
    """Record ownership on the finished image without root (WUN-STOR-001).

    Everything is root-owned except /home/fenestra (uid/gid 1000), which is how a
    Ubuntu system is laid out. Paths containing characters debugfs cannot parse
    as a bare argument are skipped and reported (they stay owned by the builder
    uid, which no guest account maps to).
    """
    home = rootfs / "home/fenestra"
    lines, skipped = [], 0
    for p in [rootfs] + sorted(rootfs.rglob("*")):
        rel = "/" + p.relative_to(rootfs).as_posix()
        if rel == "/":
            continue
        if any(ch in rel for ch in ' "\t\n'):
            skipped += 1
            continue
        owner = ("1000", "1000") if (p == home or p.is_relative_to(home)) else ("0", "0")
        if rel == HELPER_REL:
            owner = ("0", "1001")  # mode 4750: executable only by group fenestra-privileged
        lines.append(f"sif {rel} uid {owner[0]}")
        lines.append(f"sif {rel} gid {owner[1]}")
    # Directories the rootfs tree does not contain but the image must have.
    for d in ["/root", "/srv", "/opt", "/media", "/mnt"]:
        lines.append(f"sif {d} uid 0")
        lines.append(f"sif {d} gid 0")
    script = Path(img).with_suffix(".sif")
    script.write_text("\n".join(lines) + "\n")
    run(["debugfs", "-w", "-f", str(script), str(img)])
    script.unlink()
    print(f"ownership fixed for {len(lines)//2} inodes ({skipped} skipped)")
    restore_privileged_modes(img, rootfs.parent)


def restore_privileged_modes(img, work):
    """Re-apply setuid/setgid bits the packages declare (tar strips them when
    extracting without root). Modes come straight from the .deb file lists."""
    lines = []
    for p in json.load(open(work / "pkg/package-manifest.json"))["packages"]:
        listing = subprocess.run(["dpkg-deb", "-c", p["local"]], capture_output=True, text=True).stdout
        for line in listing.splitlines():
            parts = line.split(None, 7)
            if len(parts) < 8:
                continue
            perms, path = parts[0], parts[7]
            if path.startswith("./") and ("s" in perms[1:9]) and " " not in path and '"' not in path:
                mode = 0o100000 | ((0o4000 if perms[2] == "s" else 0) | (0o2000 if perms[5] == "s" else 0) |
                                   (0o400 if perms[1] == "r" else 0) | (0o200 if perms[2] in "ws" else 0) | (0o100 if perms[3] == "x" else 0) |
                                   (0o040 if perms[4] == "r" else 0) | (0o020 if perms[5] in "ws" else 0) | (0o010 if perms[6] == "x" else 0) |
                                   (0o004 if perms[7] == "r" else 0) | (0o002 if perms[8] in "ws" else 0) | (0o001 if perms[9] == "x" else 0))
                lines.append(f"sif {path[1:]} mode 0{mode:o}")
    # Privileged modes that Ubuntu's maintainer scripts set (not recorded in the
    # package file lists): the standard setuid/setgid system tools.
    for path, mode in [("/usr/bin/login", 0o4755), ("/usr/bin/su", 0o4755), ("/usr/bin/sudo", 0o4755), ("/usr/bin/passwd", 0o4755),
                       ("/usr/bin/chsh", 0o4755), ("/usr/bin/chfn", 0o4755), ("/usr/bin/gpasswd", 0o4755), ("/usr/bin/newgrp", 0o4755),
                       ("/usr/bin/chage", 0o2755), ("/usr/bin/expiry", 0o2755), ("/usr/bin/wall", 0o2755), ("/usr/bin/write", 0o2755),
                       ("/usr/bin/mount", 0o4755), ("/usr/bin/umount", 0o4755), ("/usr/sbin/unix_chkpwd", 0o4755)]:
        # Never touch a symlink: debugfs `sif <path> mode` would turn it into a
        # regular file whose block pointer holds the target text, and the kernel
        # then aborts the journal on first use. Use lexists/islink rather than
        # Path.exists(), which follows absolute link targets on the BUILD host
        # (/usr/bin/sudo -> /etc/alternatives/sudo exists on an Ubuntu host but
        # not on a Debian one, which is why this only broke in CI). The real
        # target (sudo.ws) already carries its setuid bit from the package list.
        target = work / "rootfs" / path.lstrip("/")
        if os.path.lexists(target) and not os.path.islink(target):
            lines.append(f"sif {path} mode 0{0o100000 | mode:o}")
    # Fenestra's own helper is setuid root, executable only through its group.
    lines.append("sif /usr/libexec/fenestra-privileged-helper mode 0104750")
    script = Path(img).with_suffix(".mode")
    script.write_text("\n".join(lines) + "\n")
    run(["debugfs", "-w", "-f", str(script), str(img)])
    script.unlink()
    print(f"restored {len(lines)} privileged mode(s)")


def replay_alternatives(rootfs, packages):
    """Replay `update-alternatives --install` registrations from the packages'
    maintainer scripts.

    A rootless dpkg-deb extraction never runs postinsts, so Debian-style
    alternative links would be missing from the image: on Ubuntu 26.04 that
    includes /usr/bin/sudo (the package ships sudo.ws and the link is created
    by update-alternatives), plus awk, pager, editor and which. Each group is
    recorded in dpkg's own admin-file format (auto mode, highest priority
    among installed targets wins) so `update-alternatives --display` and later
    package upgrades inside the guest see a consistent state."""
    groups = {}
    for p in packages:
        with tempfile.TemporaryDirectory(prefix="alt.") as d:
            run(["dpkg-deb", "-e", p["local"], d])
            script = Path(d) / "postinst"
            if not script.exists():
                continue
            text = script.read_text(errors="replace").replace("\\\n", " ")
        for line in text.splitlines():
            if "update-alternatives" not in line or "--install" not in line or "$" in line or "`" in line:
                continue
            try:
                toks = shlex.split(line.split("update-alternatives", 1)[1])
            except ValueError:
                continue
            args = list(itertools.takewhile(lambda t: not t.startswith((">", "|", "&", ";")) and t != "||", toks))
            if "--install" not in args:
                continue
            args = args[args.index("--install") + 1:]
            if len(args) < 4 or not args[3].isdigit():
                continue
            link, name, path, prio = args[0], args[1], args[2], int(args[3])
            slaves = []
            rest = args[4:]
            while len(rest) >= 4 and rest[0] == "--slave":
                slaves.append((rest[2], rest[1], rest[3]))  # (name, link, path)
                rest = rest[4:]
            groups.setdefault(name, {"link": link, "slaves": slaves, "cands": []})
            if (rootfs / path.lstrip("/")).exists():
                groups[name]["cands"].append((prio, path, [s[2] for s in slaves]))
    made = []
    for name, g in sorted(groups.items()):
        if not g["cands"]:
            continue
        prio, path, spaths = max(g["cands"], key=lambda c: c[0])
        lines = ["auto", g["link"]]
        for sname, slink, _ in g["slaves"]:
            lines += [sname, slink]
        lines.append("")
        for cprio, cpath, cspaths in sorted(g["cands"], key=lambda c: -c[0]):
            lines += [cpath, str(cprio), *cspaths, ""]
        adm = rootfs / "var/lib/dpkg/alternatives" / name
        adm.parent.mkdir(parents=True, exist_ok=True)
        adm.write_text("\n".join(lines) + "\n")

        def relink(target_in_root, points_to):
            t = rootfs / target_in_root.lstrip("/")
            t.parent.mkdir(parents=True, exist_ok=True)
            if t.is_symlink() or not t.exists():
                t.unlink(missing_ok=True)
                t.symlink_to(points_to)
                return True
            return False  # a real file owns this path; leave it alone

        altdir = rootfs / "etc/alternatives"
        altdir.mkdir(parents=True, exist_ok=True)
        if not relink(g["link"], f"/etc/alternatives/{name}"):
            continue
        (altdir / name).unlink(missing_ok=True)
        (altdir / name).symlink_to(path)
        for sname, slink, spath in g["slaves"]:
            if spath and (rootfs / spath.lstrip("/")).exists():
                relink(slink, f"/etc/alternatives/{sname}")
                (altdir / sname).unlink(missing_ok=True)
                (altdir / sname).symlink_to(spath)
        made.append(name)
    print(f"alternatives: {', '.join(made)}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--manifest", default=str(ROOT / "image/manifest.toml"))
    ap.add_argument("--packages", default=str(ROOT / "build/pkg/package-manifest.json"))
    ap.add_argument("--work", default=str(ROOT / "build"))
    ap.add_argument("--out", default=str(ROOT / "build/out"))
    ap.add_argument("--skip-extract", action="store_true", help="reuse build/rootfs")
    ap.add_argument("--size-mb", type=int, default=4096)
    args = ap.parse_args()
    manifest = tomllib.load(open(args.manifest, "rb"))
    rel = manifest["release"]
    version, product = rel["version"], rel["product"]
    work, out = Path(args.work), Path(args.out)
    rootfs = work / "rootfs"
    out.mkdir(parents=True, exist_ok=True)
    pkg_manifest = json.load(open(args.packages))
    packages = pkg_manifest["packages"]

    # ---- stage 3: root filesystem --------------------------------------------------
    if not args.skip_extract:
        if rootfs.exists():
            shutil.rmtree(rootfs)
        rootfs.mkdir(parents=True)
        print(f"extracting {len(packages)} packages ...")
        for p in packages:
            run(["dpkg-deb", "-x", p["local"], str(rootfs)])
        # dpkg status so apt/dpkg inside the guest knows what is installed.
        status_dir = rootfs / "var/lib/dpkg"
        (status_dir / "info").mkdir(parents=True, exist_ok=True)
        (status_dir / "triggers").mkdir(parents=True, exist_ok=True)
        (status_dir / "updates").mkdir(parents=True, exist_ok=True)
        with open(status_dir / "status", "w") as fh:
            for p in packages:
                fh.write(f"Package: {p['name']}\nStatus: install ok installed\nPriority: optional\nSection: {p.get('section','misc')}\n"
                         f"Installed-Size: {p['size'] // 1024}\nMaintainer: {p.get('maintainer','')}\nArchitecture: {p.get('architecture')}\n"
                         f"Version: {p['version']}\nSource: {p.get('source', p['name'])}\nDescription: {p['name']} (Fenestra core image)\n\n")
    ensure_merged_usr(rootfs)
    replay_alternatives(rootfs, packages)
    modules_dir = next((d for d in [rootfs / "lib/modules", rootfs / "usr/lib/modules"] if d.is_dir()), None)
    if modules_dir is None:
        sys.exit("no kernel modules directory found in rootfs")
    kernels = sorted(d.name for d in modules_dir.iterdir() if d.is_dir())
    if not kernels:
        sys.exit("no kernel modules found in rootfs")
    kernel = kernels[-1]
    vmlinuz = next(rootfs.glob(f"boot/vmlinuz-{kernel}"))
    print(f"kernel: {kernel}")

    # ---- stage 4: overlay, binaries, accounts --------------------------------------
    for src in (ROOT / "image/overlay").rglob("*"):
        dst = rootfs / src.relative_to(ROOT / "image/overlay")
        dst.parent.mkdir(parents=True, exist_ok=True)
        if src.is_symlink():
            if dst.exists() or dst.is_symlink():
                dst.unlink()
            dst.symlink_to(os.readlink(src))
        elif src.is_dir():
            dst.mkdir(parents=True, exist_ok=True)
        else:
            shutil.copy2(src, dst)
    bins = {
        "target/release/fcl": "usr/bin/fcl",
        "target/release/fenestra-broker": "usr/bin/fenestra-broker",
        "target/release/fenestra-desktop": "usr/bin/fenestra-desktop",
        "target/release/fenestra-ai": "usr/bin/fenestra-ai",
    }
    for src, dst in bins.items():
        if (ROOT / src).exists():
            shutil.copy2(ROOT / src, rootfs / dst)
    # Ubuntu's NM drop-in leaves Ethernet unmanaged until netplan renders it.
    # The core image has no netplan-rendered profile, so remove the drop-in and
    # let NetworkManager manage and DHCP every device (WUN-NET-006).
    (rootfs / "usr/lib/NetworkManager/conf.d/10-globally-managed-devices.conf").unlink(missing_ok=True)
    dist = ROOT / "desktop/dist"
    if dist.is_dir():
        shutil.copytree(dist, rootfs / "usr/share/fenestra/desktop", dirs_exist_ok=True)
    else:
        print("warning: desktop/dist missing; run `npm run build` in desktop/ for the web desktop")
    helper = work / "fenestra-privileged-helper"
    run(["gcc", "-O2", "-Wall", "-Wextra", "-Werror", "-o", str(helper), str(ROOT / "helper/fenestra-privileged-helper.c")])
    (rootfs / "usr/libexec").mkdir(exist_ok=True)
    shutil.copy2(helper, rootfs / "usr/libexec/fenestra-privileged-helper")
    os.chmod(rootfs / "usr/libexec/fenestra-privileged-helper", 0o4750)

    for d in ["root", "srv", "opt", "media", "mnt", "var/lib/fenestra", "var/log/fenestra", "run/fenestra", "usr/share/fenestra", "boot/efi"]:
        (rootfs / d).mkdir(parents=True, exist_ok=True)
    etc = rootfs / "etc"
    etc.mkdir(exist_ok=True)
    shadow_hash = run(["openssl", "passwd", "-6", "-salt", "fenestra", "fenestra"]).strip() if shutil.which("openssl") else ""
    if not shadow_hash:
        import crypt  # noqa: deprecated but available on 3.12
        shadow_hash = crypt.crypt("fenestra", "$6$fenestra$")
    files = {
        "passwd": "root:x:0:0:root:/root:/bin/bash\nfenestra:x:1000:1000:Fenestra user,,,:/home/fenestra:/bin/bash\n",
        "shadow": f"root:*:{19700}:0:99999:7:::\nfenestra:{shadow_hash}:{19700}:0:99999:7:::\n",
        "group": "root:x:0:\nadm:x:4:syslog\nsudo:x:27:fenestra\nfenestra:x:1000:\nfenestra-privileged:x:1001:fenestra\nnetdev:x:109:\nplugdev:x:110:\nbluetooth:x:112:\nvideo:x:44:\naudio:x:29:\n",
        "gshadow": "root:*::\nadm:*::\nsudo:*::\nfenestra:!::\nfenestra-privileged:!::\n",
        "hostname": "fenestra\n",
        "hosts": "127.0.0.1\tlocalhost\n127.0.1.1\tfenestra\n::1\tlocalhost ip6-localhost ip6-loopback\n",
        "fstab": "UUID={ROOT_UUID}\t/\text4\terrors=remount-ro\t0\t1\nPARTUUID={ESP_UUID}\t/boot/efi\tvfat\tumask=0077,nofail,x-systemd.device-timeout=30\t0\t1\n",
        "resolv.conf": "nameserver 127.0.0.53\n# NetworkManager manages this file (dns=default)\n",
        "machine-id": "uninitialized\n",
        "sudoers.d/fenestra": "fenestra ALL=(ALL:ALL) ALL\n",  # 0440: sudo refuses writable policy files
        "apt/sources.list.d/ubuntu.sources": (
            "Types: deb\nURIs: http://archive.ubuntu.com/ubuntu\nSuites: resolute resolute-updates resolute-security\nComponents: main universe restricted\n"
            "Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n\n"
            "Types: deb\nURIs: http://security.ubuntu.com/ubuntu\nSuites: resolute-security\nComponents: main universe restricted\n"
            "Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n"),
        "issue": f"{product} {version} \\n \\l\n\nAuthorized uses only. All activity through the AI control plane is audited.\n",
        "default/keyboard": "XKBMODEL=\"pc105\"\nXKBLAYOUT=\"us\"\nXKBVARIANT=\"\"\nXKBOPTIONS=\"\"\n",
        "timezone": "Etc/UTC\n",
    }
    for name, content in files.items():
        p = etc / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.unlink(missing_ok=True)  # a previous build may have left it read-only (e.g. sudoers.d)
        p.write_text(content)
    os.chmod(etc / "shadow", 0o640)
    os.chmod(etc / "gshadow", 0o640)
    os.chmod(etc / "sudoers.d/fenestra", 0o440)
    (etc / "os-release").write_text(
        f'NAME="{product}"\nVERSION="{version} ({rel['suite_name']})"\nID=fenestra\nID_LIKE=ubuntu\nPRETTY_NAME="{product} {version}"\n'
        f'VERSION_ID="{version}"\nVERSION_CODENAME=bloom\nHOME_URL="https://github.com/KaiArsano/Wunbuntu"\nSUPPORT_URL="https://github.com/KaiArsano/Wunbuntu/issues"\n'
        f'BUG_REPORT_URL="https://github.com/KaiArsano/Wunbuntu/issues"\nPRIVACY_POLICY_URL="https://github.com/KaiArsano/Wunbuntu/blob/main/docs/Security/specification.md"\n'
        f'UBUNTU_CODENAME=resolute\n')
    (etc / "lsb-release").write_text(f"DISTRIB_ID={product}\nDISTRIB_RELEASE={version}\nDISTRIB_CODENAME=bloom\nDISTRIB_DESCRIPTION=\"{product} {version}\"\n")
    (etc / "systemd/system").mkdir(parents=True, exist_ok=True)
    (etc / "systemd/system/display-manager.service").unlink(missing_ok=True)
    # locale
    (etc / "default/locale").write_text("LANG=\"C.UTF-8\"\n")
    # skel + home (git cannot store an empty skeleton directory, so tolerate its absence)
    skel = ROOT / "image/overlay/etc/skel"
    if skel.is_dir():
        shutil.copytree(skel, rootfs / "home/fenestra", dirs_exist_ok=True)
    for d in ["Desktop", "Documents", "Downloads", "Music", "Pictures", "Public", "Templates", "Videos"]:
        (rootfs / "home/fenestra" / d).mkdir(parents=True, exist_ok=True)
    (rootfs / "home/fenestra/Desktop/Welcome to Fenestra.txt").write_text(
        f"Welcome to {product} {version}\n\nThis system is an Ubuntu 26.04 LTS based Linux desktop with the\nFenestra AI control plane. The AI operates only through typed FCL\ncommands that you approve. Log in as user 'fenestra' (password 'fenestra')\nand run 'fcl --help' to explore the command language.\n")
    # Ownership: everything extracted under fakeroot is recorded as root by
    # mke2fs -d. /home/fenestra must belong to uid 1000; that is set on the
    # finished image with debugfs (see fix_home_ownership).
    # depmod + ld cache
    # merged-usr: modules live under /usr/lib/modules; depmod resolves lib/modules below its basedir
    run(["depmod", "-b", str(rootfs / "usr"), kernel])
    run(["ldconfig", "-r", str(rootfs)])
    # PAM: the common-* stacks are installed by libpam-runtime's postinst from
    # /usr/share/pam; replicate that here because no maintainer scripts run.
    (etc / "pam.d").mkdir(exist_ok=True)
    # /usr/share/pam/common-* are templates ($auth_primary ...); pam-auth-update
    # expands them. Write the expanded unix stacks it would produce.
    pam_stacks = {
        "common-auth": "auth\t[success=1 default=ignore]\tpam_unix.so nullok\nauth\trequisite\t\tpam_deny.so\nauth\trequired\t\tpam_permit.so\n",
        "common-account": "account\t[success=1 new_authtok_reqd=done default=ignore]\tpam_unix.so\naccount\trequisite\t\tpam_deny.so\naccount\trequired\t\tpam_permit.so\n",
        "common-password": "password\t[success=1 default=ignore]\tpam_unix.so obscure yescrypt\npassword\trequisite\t\tpam_deny.so\npassword\trequired\t\tpam_permit.so\n",
        "common-session": "session\t[default=1]\t\tpam_permit.so\nsession\trequisite\t\tpam_deny.so\nsession\trequired\t\tpam_permit.so\nsession\toptional\t\tpam_umask.so\nsession\trequired\tpam_unix.so\nsession\toptional\tpam_systemd.so\n",
        "common-session-noninteractive": "session\t[default=1]\t\tpam_permit.so\nsession\trequisite\t\tpam_deny.so\nsession\trequired\t\tpam_permit.so\nsession\toptional\t\tpam_umask.so\nsession\trequired\tpam_unix.so\n",
    }
    for name, content in pam_stacks.items():
        (etc / "pam.d" / name).write_text(content)
    # CA bundle normally produced by update-ca-certificates (ca-certificates postinst).
    if not (etc / "ssl/certs/ca-certificates.crt").exists():
        certs = sorted((rootfs / "usr/share/ca-certificates/mozilla").glob("*.crt"))
        (etc / "ssl/certs").mkdir(parents=True, exist_ok=True)
        (etc / "ssl/certs/ca-certificates.crt").write_text("".join(c.read_text() for c in certs))
        print(f"CA bundle: {len(certs)} certificates")
    # Time zone, and no generic first-boot wizard: Fenestra owns first-run setup
    # (WUN-COMP-003), so systemd-firstboot must never grab the console.
    (etc / "localtime").unlink(missing_ok=True)
    (etc / "localtime").symlink_to("/usr/share/zoneinfo/Etc/UTC")
    (etc / "systemd/system/systemd-firstboot.service").unlink(missing_ok=True)
    (etc / "systemd/system/systemd-firstboot.service").symlink_to("/dev/null")
    # The linker cache is generated at image build time; the rebuild unit is redundant.
    (etc / "systemd/system/ldconfig.service").unlink(missing_ok=True)
    (etc / "systemd/system/ldconfig.service").symlink_to("/dev/null")

    # ---- stage 5a: initramfs ----------------------------------------------------------
    busybox = next((p for p in [rootfs / "usr/lib/initramfs-tools/bin/busybox", rootfs / "bin/busybox", rootfs / "usr/bin/busybox"] if p.exists()), None)
    if busybox is None:
        sys.exit("busybox missing from rootfs")
    entries = [
        (".", stat.S_IFDIR | 0o755, b"", 2), ("bin", stat.S_IFDIR | 0o755, b"", 2), ("sbin", stat.S_IFDIR | 0o755, b"", 2),
        ("proc", stat.S_IFDIR | 0o555, b"", 2), ("sys", stat.S_IFDIR | 0o555, b"", 2), ("dev", stat.S_IFDIR | 0o755, b"", 2),
        ("newroot", stat.S_IFDIR | 0o755, b"", 2), ("lib", stat.S_IFDIR | 0o755, b"", 2), ("lib/modules", stat.S_IFDIR | 0o755, b"", 2),
        ("init", stat.S_IFREG | 0o755, INIT_SCRIPT.encode(), 1), ("bin/busybox", stat.S_IFREG | 0o755, busybox.read_bytes(), 1),
    ]
    # busybox-initramfs is dynamically linked: ship the loader and libc with it.
    for src, dst in [(rootfs / "usr/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2", "lib64/ld-linux-x86-64.so.2"),
                     (rootfs / "usr/lib/x86_64-linux-gnu/libc.so.6", "lib/x86_64-linux-gnu/libc.so.6")]:
        if src.exists():
            entries.append((dst.rsplit("/", 1)[0], stat.S_IFDIR | 0o755, b"", 2))
            entries.append((dst, stat.S_IFREG | 0o755, src.read_bytes(), 1))
    # include virtio/ext4 modules when they are not built in
    cfg = (rootfs / f"boot/config-{kernel}").read_text().splitlines()
    def is_module(sym):
        return any(l.startswith(f"{sym}=") and l.endswith("=m") for l in cfg)
    for mod, path in [("VIRTIO_BLK", "kernel/drivers/block/virtio_blk.ko"), ("VIRTIO_PCI", "kernel/drivers/virtio/virtio_pci.ko"),
                      ("VIRTIO", "kernel/drivers/virtio/virtio.ko"), ("VIRTIO_RING", "kernel/drivers/virtio/virtio_ring.ko"),
                      ("EXT4_FS", "kernel/fs/ext4/ext4.ko")]:
        if is_module(f"CONFIG_{mod}"):
            src = modules_dir / kernel / path
            if src.exists():
                dst = f"lib/modules/{src.name}"
                entries.append((dst, stat.S_IFREG | 0o644, src.read_bytes(), 1))
    initrd = work / "initrd.img-fenestra"
    initrd.write_bytes(gzip.compress(cpio_newc(entries), mtime=0))
    shutil.copy2(initrd, rootfs / "boot/initrd.img-fenestra")

    # ---- stage 5b: EFI System Partition (Ubuntu shim + signed GRUB) --------------------
    root_uuid = str(uuidlib.uuid5(uuidlib.NAMESPACE_URL, f"fenestra.root.{version}"))
    # The ESP is mounted by GPT partition UUID: the kernel publishes PARTUUID at
    # partition scan, whereas a by-label link waits for udev to probe the FAT.
    esp_uuid = str(uuidlib.uuid5(uuidlib.NAMESPACE_URL, f"fenestra.esp.{version}"))
    esp = work / "esp.img"
    run(["rm", "-f", str(esp)])
    run(["mkfs.fat", "-C", "-n", "ESP", str(esp), "32768"])
    mcopy = lambda *a: run(["mcopy", "-i", str(esp), "-s", *a])
    run(["mmd", "-i", str(esp), "::/EFI", "::/EFI/BOOT"])
    shim = next((p for p in [rootfs / "usr/lib/shim/shimx64.efi.signed.latest", rootfs / "usr/lib/shim/shimx64.efi.signed", rootfs / "usr/lib/shim/shimx64.efi"] if p.exists()), None)
    grubs = next((p for p in [rootfs / "usr/lib/grub/x86_64-efi-signed/grubx64.efi.signed", rootfs / "usr/lib/grub/x86_64-efi-signed/grubx64.efi"] if p.exists()), None)
    if shim is None or grubs is None:
        sys.exit("signed shim/grub missing from rootfs")
    mcopy(str(shim), "::/EFI/BOOT/BOOTX64.EFI")
    mcopy(str(grubs), "::/EFI/BOOT/grubx64.efi")
    (work / "grub.cfg").write_text(GRUB_CFG.format(version=version, kernel=kernel, root_uuid=root_uuid))
    mcopy(str(work / "grub.cfg"), "::/EFI/BOOT/grub.cfg")

    # ---- stage 5c: disk image ---------------------------------------------------------
    (etc / "fstab").write_text(files["fstab"].replace("{ROOT_UUID}", root_uuid).replace("{ESP_UUID}", esp_uuid))
    (rootfs / "boot/efi").mkdir(parents=True, exist_ok=True)
    root_img = work / "root.img"
    run(["rm", "-f", str(root_img)])
    run(["mke2fs", "-q", "-F", "-d", str(rootfs), "-t", "ext4", "-L", "FENESTRA", "-U", root_uuid, "-E", "lazy_itable_init=0", str(root_img), f"{args.size_mb - 512}M"])
    fix_ownership(root_img, rootfs)
    verify_symlinks(root_img, rootfs)
    # Never package a damaged filesystem: e2fsck must come back clean (WUN-STOR-001).
    fsck = subprocess.run(["e2fsck", "-f", "-n", str(root_img)], capture_output=True, text=True)
    print(fsck.stdout.strip().splitlines()[-1] if fsck.stdout.strip() else "e2fsck: no output")
    if fsck.returncode != 0:
        sys.exit(f"e2fsck reported problems (rc={fsck.returncode}) in the root filesystem image:\n{fsck.stdout}\n{fsck.stderr}")
    disk = out / f"fenestra-core-{version}-amd64.img"
    run(["rm", "-f", str(disk)])
    run(["truncate", "-s", f"{args.size_mb}M", str(disk)])
    # GPT: 1 MiB safe gap, 64 MiB ESP (FAT image padded), remainder root
    esp_start, root_start = 2048, 2048 + 131072
    run(["sfdisk", "--quiet", str(disk)], input=f"label: gpt\nunit: sectors\nstart={esp_start}, size=131072, type=U, name=ESP, uuid={esp_uuid}\nstart={root_start}, type=L, name=Fenestra, bootable\n")
    with open(disk, "r+b") as fh:
        fh.seek(esp_start * 512)
        fh.write(esp.read_bytes())  # the remainder of the ESP partition stays a hole
        fh.seek(root_start * 512)
        with open(root_img, "rb") as ri:
            # Copy zero chunks as holes so the assembled image stays sparse;
            # a plain copy would need the full partition size on the host disk.
            pos = 0
            while chunk := ri.read(1 << 20):
                if chunk.count(0) != len(chunk):
                    fh.seek(root_start * 512 + pos)
                    fh.write(chunk)
                pos += len(chunk)
    esp.unlink()
    if os.environ.get("FENESTRA_KEEP_ROOT_IMG"):
        print(f"kept {root_img} for filesystem checking")
    else:
        root_img.unlink()
    # sparse the image
    run(["fallocate", "-d", str(disk)])

    # ---- stage 6: checksums, SBOM, provenance -------------------------------------------
    image_sha = sha256_of(disk)
    (out / "SHA256SUMS").write_text(f"{image_sha}  {disk.name}\n")
    components = [{"type": "library", "bom-ref": f"pkg:deb/ubuntu/{p['name']}@{p['version']}?arch={p.get('architecture')}",
                   "name": p["name"], "version": p["version"],
                   "purl": f"pkg:deb/ubuntu/{p['name']}@{p['version']}?arch={p.get('architecture')}",
                   "hashes": {"SHA-256": p["sha256"]}, "properties": [{"name": "fenestra:source-suite", "value": p["suite"]}]}
                  for p in packages]
    components.append({"type": "operating-system", "bom-ref": f"{product.lower()}-{version}", "name": product, "version": version})
    cargo_lock = ROOT / "Cargo.lock"
    if cargo_lock.exists():
        for line in cargo_lock.read_text().split("[[package]]")[1:]:
            name = next((l.split('"')[1] for l in line.splitlines() if l.startswith("name = ")), None)
            ver = next((l.split('"')[1] for l in line.splitlines() if l.startswith("version = ")), None)
            if name and ver:
                components.append({"type": "library", "bom-ref": f"pkg:cargo/{name}@{ver}", "name": name, "version": ver, "purl": f"pkg:cargo/{name}@{ver}"})
    sbom = {"bomFormat": "CycloneDX", "specVersion": "1.5", "serialNumber": f"urn:uuid:{uuidlib.uuid5(uuidlib.NAMESPACE_URL, f'fenestra.sbom.{version}')}",
            "version": 1, "metadata": {"timestamp": "2026-12-31T00:00:00Z", "component": components[-(1 + (1 if cargo_lock.exists() else 0))]},
            "components": components}
    (out / f"fenestra-{version}-sbom.cdx.json").write_text(json.dumps(sbom, indent=1))
    try:
        commit = run(["git", "rev-parse", "HEAD"], cwd=ROOT).strip()
    except SystemExit:
        commit = "unknown"
    provenance = {
        "product": product, "version": version, "architecture": "amd64", "source_revision": commit,
        "image": disk.name, "image_sha256": image_sha, "image_size_bytes": disk.stat().st_size,
        "kernel": kernel, "root_fs_uuid": root_uuid, "reproducibility_level": 1,
        "package_manifest_sha256": sha256_of(Path(args.packages)), "build_manifest_sha256": sha256_of(Path(args.manifest)),
        "build_date": "2026-12-31", "builder": "image/build_image.py (rootless)", "firmware": "UEFI (OVMF) tested; Secure Boot: unsigned Fenestra binaries, Ubuntu-signed shim+GRUB",
        "toolchain": manifest.get("toolchain", {}),
    }
    (out / f"fenestra-{version}-provenance.json").write_text(json.dumps(provenance, indent=1))
    print(f"image: {disk} ({disk.stat().st_size / 1e9:.2f} GB nominal, sha256 {image_sha[:16]}...)")
    print(f"artefacts in {out}")


if __name__ == "__main__":
    main()
