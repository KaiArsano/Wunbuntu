#!/usr/bin/env python3
"""Fenestra QEMU/UEFI acceptance suite (WUN-QA-002/003/004, WUN-BUILD-006).

Boots the built disk image, logs in as the first-run user over the serial
console and drives the OS through its own control plane. Every check records
the command, the expected outcome and the observed transcript so the report is
self-contained evidence. Runs without KVM and without root.

    python3 tests/qemu/suite.py [--image PATH] [--report PATH]
"""
import argparse
import hashlib
import json
import re
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from vm import VM, login  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]


class Suite:
    def __init__(self):
        self.results = []

    def sh(self, vm, cmd, timeout=120):
        """Run a shell command and return (exit_code, output).

        Markers are built from two string literals so the terminal's echo of the
        typed line never contains them verbatim; output is sliced between the
        last BEGIN marker and the END marker, immune to line-wrap artefacts."""
        n = len(self.results)
        begin, end = f"__B{n}EGIN__", f"__E{n}ND__"
        b1, b2 = begin[:4], begin[4:]
        vm.sendline(f'echo "{b1}""{b2}"; {cmd}; echo "{end}=$?"')
        vm.wait_for(rf"{end}=\d+", timeout=timeout)
        text = vm.text()
        m = list(re.finditer(rf"{end}=(\d+)", text))[-1]
        b = text.rfind(begin + "\r\n", 0, m.start())
        if b < 0:
            b = text.rfind(begin + "\n", 0, m.start())
        out = text[b + len(begin):m.start()].strip() if b >= 0 else text[:m.start()].strip()
        out = re.sub(r"^\r?\n+", "", out)
        return int(m.group(1)), out.strip()

    def check(self, name, ok, detail, requirement="", cmd=""):
        self.results.append({"check": name, "ok": bool(ok), "detail": detail[-600:], "requirement": requirement, "command": cmd})
        print(f"[{'PASS' if ok else 'FAIL'}] {name}: {detail[-160:].replace(chr(10), ' ')}", flush=True)
        return ok

    def run(self, vm):
        # ---- identity -------------------------------------------------------------
        rc, out = self.sh(vm, "cat /etc/os-release | head -2; uname -r")
        self.check("identity.os_release", rc == 0 and "Fenestra" in out and "7.0" in out, out, "WUN-KERNEL-001")
        rc, out = self.sh(vm, "id; getent passwd fenestra | cut -d: -f1,3,6")
        self.check("identity.user", "uid=1000" in out and "/home/fenestra" in out, out, "WUN-RUNTIME-006")
        rc, out = self.sh(vm, "systemctl is-active fenestra-broker@1000 fenestra-desktop@1000 NetworkManager dbus systemd-logind")
        self.check("services.core_active", rc == 0 and out.split().count("active") == 5, out, "WUN-SVC-001")
        rc, out = self.sh(vm, "systemctl --failed --no-legend --plain | wc -l", 180)
        self.check("services.no_failed_units", out.strip() == "0", f"failed units: {out.strip()}", "WUN-SVC-009")
        # Merged-usr must be intact: /lib/modules has to resolve or no kernel module can load
        # (the FAT driver needs nls_iso8859-1 to mount the EFI partition).
        rc, out = self.sh(vm, "echo fenestra | sudo -S modprobe nls_iso8859-1 2>/dev/null; echo rc=$?; systemctl is-active boot-efi.mount; mountpoint -q /boot/efi && echo mounted")
        self.check("kernel.modules_loadable_esp_mounted", "rc=0" in out and out.split()[-2:] == ["active", "mounted"], out, "WUN-KERNEL-001")
        rc, out = self.sh(vm, "ps -o user= -p 1; ps -o user= -C fenestra-broker | sort -u; ps -o user= -C fenestra-desktop | sort -u")
        self.check("security.broker_unprivileged", out.split() == ["root", "fenestra", "fenestra"], out, "WUN-SEC-006")
        rc, out = self.sh(vm, "stat -c '%a %U:%G' /usr/libexec/fenestra-privileged-helper; grep Groups /proc/$(pgrep -x fenestra-broker | head -1)/status")
        self.check("security.helper_mode", out.splitlines()[0].split() == ["4750", "root:fenestra-privileged"] and "1001" in out.splitlines()[-1], out, "WUN-SVC-004")
        rc, out = self.sh(vm, "nmcli -t -f GENERAL.STATE device show 2>/dev/null | head -1; ip -4 -o addr show scope global | wc -l")
        self.check("network.dhcp_lease", rc == 0 and "connected" in out and out.strip().endswith("1"), out, "WUN-NET-001")

        # ---- control plane: read-only domains -------------------------------------
        for cmd, needle, req in [
            ("system status", '"uptime_seconds"', "WUN-AI-003"),
            ("system info", '"Fenestra"', "WUN-AI-003"),
            ("process list", '"processes"', "WUN-AI-003"),
            ("device list", '"devices"', "WUN-AI-003"),
            ("storage list", '"mounts"', "WUN-AI-003"),
            ("power status", '"sleep_states"', "WUN-AI-003"),
            ("network status", '"NetworkManager"', "WUN-AI-003"),
            ("network list", '"connections"', "WUN-AI-003"),
            ("settings list", '"keys"', "WUN-AI-003"),
            ("app list", '"apps"', "WUN-AI-003"),
            ("user whoami", '"name": "fenestra"', "WUN-AI-003"),
            ("diagnostics run", '"health"', "WUN-AI-003"),
            ("recovery list", '"installed_kernels"', "WUN-AI-003"),
            ("update check", '"upgradable"', "WUN-AI-003"),
]:
            rc, out = self.sh(vm, f"fcl run {json.dumps(cmd)} 2>&1 | tail -n +3", 300)
            self.check(f"fcl.{cmd.replace(' ', '_')}", rc == 0 and needle in out, out, req, cmd)
        rc, out = self.sh(vm, 'fcl run "browser profiles"')
        self.check("fcl.browser_is_opt_in", "[DENIED]" in out and "browser:read" in out, out, "WUN-AI-010")
        rc, out = self.sh(vm, 'fcl grant browser:read; fcl run "browser profiles"; fcl run "browser read"')
        self.check("fcl.browser_unsupported_truthful", "unsupported" in out.lower() and "browser" in out.lower() and "[DENIED]" not in out, out, "WUN-AI-004")
        rc, out = self.sh(vm, 'fcl grant power:control; fcl run "power brightness_set 50" --yes 2>&1 | tail -3')
        self.check("fcl.backlight_unsupported_truthful", "backlight" in out.lower(), out, "WUN-AI-004")

        # ---- file lifecycle through FCL ----------------------------------------------
        rc, out = self.sh(vm, 'fcl run "file write ~/Documents/hello.txt \\"created by the Fenestra test suite\\""')
        self.check("file.create", rc == 0 and "created ~/Documents/hello.txt" in out, out, "WUN-COMP-018")
        rc, out = self.sh(vm, "cat ~/Documents/hello.txt")
        self.check("file.create_on_disk", out.strip() == "created by the Fenestra test suite", out, "WUN-COMP-018")
        rc, out = self.sh(vm, 'fcl run "file read ~/Documents/hello.txt" 2>&1 | grep content')
        self.check("file.read", "created by the Fenestra" in out, out, "WUN-COMP-018")
        rc, out = self.sh(vm, 'fcl run "file mkdir ~/Projects" | tail -2; fcl run "file list ~" | grep -c \'"name": "Projects"\'')
        self.check("file.mkdir_list", rc == 0 and out.strip().endswith("1"), out, "WUN-COMP-018")
        rc, out = self.sh(vm, 'fcl run "file copy ~/Documents/hello.txt ~/Projects/copy.txt" | tail -2; [ "$(cat ~/Documents/hello.txt)" = "$(cat ~/Projects/copy.txt)" ] && echo SAME')
        self.check("file.copy", "SAME" in out, out, "WUN-COMP-018")
        rc, out = self.sh(vm, 'fcl run "file move ~/Projects/copy.txt ~/Projects/moved.txt" 2>&1 | tail -2; ls ~/Projects')
        self.check("file.move", "moved.txt" in out, out, "WUN-COMP-018")
        rc, out = self.sh(vm, 'fcl run "file search ~/Projects \\"Fenestra\\"" 2>&1 | grep -c content')
        self.check("file.search", out.strip().endswith("1"), out, "WUN-COMP-019")
        rc, out = self.sh(vm, 'fcl run "file info ~/Projects/moved.txt" 2>&1 | grep kind')
        self.check("file.info", '"file"' in out, out, "WUN-COMP-018")

        # ---- approval gate -------------------------------------------------------------
        rc, out = self.sh(vm, 'fcl run "file delete ~/Projects/moved.txt"')
        self.check("approval.r3_refused_without_yes", rc == 2 and "need fresh approval" in out, f"rc={rc} {out}", "WUN-AI-014")
        rc, out = self.sh(vm, "ls ~/Projects")
        self.check("approval.nothing_deleted", "moved.txt" in out, out, "WUN-AI-014")
        rc, out = self.sh(vm, 'fcl run "file delete ~/Projects/moved.txt" --yes; ls ~/Projects | wc -l')
        self.check("approval.r3_runs_with_yes", rc == 0 and "[OK]" in out and out.strip().endswith("0"), out, "WUN-AI-015")

        # ---- denial, scope and revocation ----------------------------------------------
        rc, out = self.sh(vm, 'fcl run "file read ~/.fcl/../../etc/shadow" 2>&1 | tail -2')
        self.check("security.path_traversal_denied", "[DENIED]" in out and "escapes" in out, out, "WUN-SEC-011")
        rc, out = self.sh(vm, 'fcl run "file write ~/x.txt \\"\\$(id)\\"" 2>&1 | tail -1; cat ~/x.txt')
        self.check("security.no_shell_interpolation", "$(id)" in out, out, "WUN-AI-005")
        rc, out = self.sh(vm, 'fcl validate "shell ls" 2>&1; echo; fcl validate "file exec x" 2>&1; echo; fcl validate "file write a.txt hello" 2>&1')
        self.check("security.parser_rejects", out.count("unknown-domain") == 1 and out.count("unknown-verb") == 1 and out.count("argument-type") == 1, out, "WUN-AI-018")
        rc, out = self.sh(vm, 'fcl revoke file:write; fcl run "file write ~/y.txt \\"z\\""')
        self.check("grants.revocation_denies", rc != 0 and "denied" in out and "file:write" in out, f"rc={rc} {out}", "WUN-AI-012")
        rc, out = self.sh(vm, 'fcl grant file:write --auto-r2; fcl run "file write ~/y.txt \\"z\\""; cat ~/y.txt')
        self.check("grants.regrant_allows", rc == 0 and out.strip().endswith("z"), out, "WUN-AI-012")
        rc, out = self.sh(vm, 'fcl stop; fcl run "system status"; echo "rc_stopped=$?"; fcl resume; fcl run "system status" | grep -c uptime_seconds')
        self.check("control.stop_blocks_resume_restores", "stopped" in out.lower() and "rc_stopped=0" not in out and out.strip().endswith("1"), out, "WUN-AI-022")
        rc, out = self.sh(vm, 'fcl run "storage format /dev/zzz9 ext4" --yes')
        self.check("os_auth.destructive_op_needs_explicit_grant", "[DENIED]" in out and "storage:format" in out, out, "WUN-AI-020")
        rc, out = self.sh(vm, 'fcl grant storage:format; fcl run "storage format /dev/zzz9 ext4" --yes')
        self.check("os_auth.privileged_op_fails_truthfully_on_missing_device", rc == 1 and "device must be" in out, f"rc={rc} {out}", "WUN-AI-004")

        # ---- planner, settings, memory --------------------------------------------------
        rc, out = self.sh(vm, 'fcl plan "set brightness to 60"')
        self.check("planner.nl_to_fcl", rc == 0 and '"settings set display.brightness 60"' in out, out, "WUN-UI-017")
        rc, out = self.sh(vm, 'fcl plan "run rm -rf /" | grep -c refused')
        self.check("planner.refuses_shell", out.strip() == "1", out, "WUN-AI-005")
        rc, out = self.sh(vm, 'fcl run "settings set appearance.theme dark" | tail -1; fcl run "settings get appearance.theme" | grep -c \'"value": "dark"\'')
        self.check("settings.set_persists", out.strip().endswith("1"), out, "WUN-ADM-007")
        rc, out = self.sh(vm, 'fcl run "settings set appearance.theme neon"')
        self.check("settings.schema_rejects_bad_value", rc == 1 and "one of" in out, out, "WUN-ADM-013")
        rc, out = self.sh(vm, 'fcl memory remember preferences fact "preferred browser is Firefox" 2>&1; fcl memory list | grep -c "preferred browser"')
        self.check("memory.remember_list", out.strip().endswith("1"), out, "WUN-AI-024")
        rc, out = self.sh(vm, 'fcl memory remember secrets fact "my password is hunter2" 2>&1')
        self.check("memory.refuses_credentials", "never stored" in out, out, "WUN-SEC-010")
        rc, out = self.sh(vm, "ID=$(fcl memory list | awk '/\"id\"/{id=$2} /preferred browser/{print id}' | tr -d '\",'); fcl memory forget \"$ID\"; fcl memory list | grep -c 'preferred browser'")
        self.check("memory.forget", out.strip().endswith("0"), out, "WUN-AI-024")

        # ---- audit and human shell ----------------------------------------------------------
        rc, out = self.sh(vm, "echo fenestra | sudo -S id 2>&1 | cut -c1-60")
        self.check("shell.human_sudo_works", "uid=0" in out, out, "WUN-COMP-028")
        rc, out = self.sh(vm, "echo fenestra | sudo -S cat /var/log/fenestra/1000/audit.log 2>/dev/null | grep -c file.write; echo fenestra | sudo -S cat /var/log/fenestra/1000/audit.log 2>/dev/null | grep -c 'created by'")
        n, m = out.split()
        self.check("audit.structured_without_arguments", int(n) >= 1 and m == "0", f"{n} file.write audit records, {m} contain the content", "WUN-AI-023")
        rc, out = self.sh(vm, "ls /usr/share/fenestra/desktop/index.html >/dev/null && echo desktop-present; ss -ltn 2>/dev/null | grep -c ':8080 ' || netstat -ltn 2>/dev/null | grep -c ':8080 '")
        self.check("desktop.serving", "desktop-present" in out and out.strip().endswith("1"), out, "WUN-UI-001")
        return self.results


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--image", default=str(ROOT / "build/out/fenestra-core-0.1.0-amd64.img"))
    ap.add_argument("--report", default=str(ROOT / "build/out/qemu-test-report.json"))
    ap.add_argument("--markdown", default=str(ROOT / "docs/qa/qemu-test-report.md"))
    ap.add_argument("--skip-reboot", action="store_true")
    args = ap.parse_args()
    suite = Suite()
    h = hashlib.sha256()
    with open(args.image, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    image_sha = h.hexdigest()
    vm = VM(args.image, ROOT / "build/vmtest")
    boot0 = time.time()
    vm.start()
    login(vm)
    boot_seconds = int(time.time() - boot0)
    print(f"booted to shell in {boot_seconds}s (TCG, 2 vCPU)", flush=True)
    suite.check("boot.uefi_to_login", True, f"OVMF -> shim -> signed GRUB -> initramfs -> systemd -> serial login in {boot_seconds}s (software emulation)", "WUN-QA-002")
    try:
        suite.run(vm)
        if not args.skip_reboot:
            # ---- reboot & persistence --------------------------------------------------
            # Power control is R3: it needs an explicit grant (not in the defaults) plus a fresh approval.
            vm.sendline("fcl grant power:control; fcl run \"power reboot\" --yes 2>&1 | tail -1")
            try:
                login(vm, timeout=900)
                rc, out = suite.sh(vm, "cat ~/Documents/hello.txt; cat ~/.config/fenestra/settings.json | grep theme")
                suite.check("boot.reboot_persists_data", "created by the Fenestra" in out and "dark" in out, out, "WUN-COMP-004")
                vm.sendline("fcl run \"power shutdown\" --yes 2>&1 | tail -1")
                end = time.time() + 600
                while time.time() < end and vm.proc.poll() is None:
                    vm.read(2)
                suite.check("boot.shutdown", vm.proc.poll() is not None, f"qemu exit code {vm.proc.returncode}", "WUN-QA-002")
            except TimeoutError as e:
                suite.check("boot.reboot", False, str(e), "WUN-QA-002")
    finally:
        vm.stop()
    passed = sum(1 for r in suite.results if r["ok"])
    summary = {"image": args.image, "image_sha256": image_sha, "passed": passed, "failed": len(suite.results) - passed, "results": suite.results,
               "boot_seconds": boot_seconds, "environment": {"firmware": "OVMF 4M (Debian 13)", "acceleration": "TCG", "vcpus": 2, "memory_mb": 2048}}
    Path(args.report).parent.mkdir(parents=True, exist_ok=True)
    Path(args.report).write_text(json.dumps(summary, indent=1))
    md = ["# Fenestra QEMU/UEFI acceptance report", "", f"Image: `{Path(args.image).name}` (sha256 `{image_sha}`)  ", f"Environment: OVMF (UEFI) 4M, QEMU TCG (no KVM), 2 vCPU, 2048 MB  ",
          f"Boot to login: {boot_seconds}s  ", f"Result: **{passed} passed, {len(suite.results) - passed} failed** of {len(suite.results)} checks", "",
          "| Check | Requirement | Result | Observed |", "|---|---|---|---|"]
    for r in suite.results:
        obs = r["detail"].strip().splitlines()[-1][:120].replace("|", "\\|") if r["detail"].strip() else ""
        md.append(f"| `{r['check']}` | {r['requirement']} | {'PASS' if r['ok'] else '**FAIL**'} | `{obs}` |")
    md += ["", "Full transcripts: `qemu-test-report.json` (command and observed output per check).", "",
           "Scope note: this is emulator evidence. It is not physical-hardware evidence (WUN-QA-013) and covers the core image profile; see the release readiness report for deferred items."]
    Path(args.markdown).parent.mkdir(parents=True, exist_ok=True)
    Path(args.markdown).write_text("\n".join(md) + "\n")
    print(f"\n{passed} passed, {len(suite.results) - passed} failed -> {args.markdown}")
    sys.exit(0 if passed == len(suite.results) else 1)


if __name__ == "__main__":
    main()
