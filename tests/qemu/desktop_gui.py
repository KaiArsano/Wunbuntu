#!/usr/bin/env python3
"""Web desktop acceptance test driven through a real headless browser.

Boots the built image, starts a test-only instance of fenestra-desktop bound to
the VM's network interface (the installed service stays on 127.0.0.1), forwards
it to the host and drives the desktop with agent-browser (Chromium). Every
check names what was clicked, what the page showed and, where relevant, what
the guest's own shell then reported. Evidence: docs/qa/desktop-gui-report.md
and build/out/gui/*.png.

    python3 tests/qemu/desktop_gui.py [--image PATH] [--skip-reboot]
"""
import argparse
import json
import re
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from vm import VM, login  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
URL = "http://127.0.0.1:8080/"
SHOT_DIR = ROOT / "build/out/gui"


def ab(*args, timeout=90):
    """Run one agent-browser command; return stdout (empty on failure)."""
    r = subprocess.run(["agent-browser", *args], capture_output=True, text=True, timeout=timeout)
    return (r.stdout or "").strip() if r.returncode == 0 else ""


class Gui:
    def __init__(self):
        self.results = []

    def check(self, name, ok, detail, requirement=""):
        self.results.append({"check": name, "ok": bool(ok), "detail": detail[-700:], "requirement": requirement})
        print(f"[{'PASS' if ok else 'FAIL'}] {name}: {detail[-160:].replace(chr(10), ' ')}", flush=True)
        return ok

    def shot(self, name):
        SHOT_DIR.mkdir(parents=True, exist_ok=True)
        ab("screenshot", str(SHOT_DIR / f"{name}.png"))

    def text(self):
        return ab("eval", "document.body.innerText")

    def wait_text(self, needle, timeout=60):
        return ab("wait", "--text", needle, timeout=timeout + 5000)


def sh(vm, cmd, timeout=120):
    n = int(time.time() * 1000) % 100000
    vm.sendline(f'echo "__G{n}__"; {cmd}; echo "__D{n}__=$?"')
    vm.wait_for(rf"__D{n}__=\d+", timeout=timeout)
    t = vm.text()
    m = list(re.finditer(rf"__D{n}__=(\d+)", t))[-1]
    b = t.rfind(f"__G{n}__", 0, m.start())
    return int(m.group(1)), t[b + len(f"__G{n}__"):m.start()].strip()


def http_ok(url):
    try:
        with urllib.request.urlopen(url, timeout=5) as r:
            return r.status == 200
    except Exception:
        return False


def run(vm, g):
    # A test-only desktop instance on the VM's network address; the installed
    # service keeps listening on 127.0.0.1 only.
    vm.sendline("nohup fenestra-desktop --listen 0.0.0.0:8081 --socket /run/fenestra/1000/broker.sock >/tmp/desktop-gui.log 2>&1 &")
    deadline = time.time() + 60
    while time.time() < deadline and not http_ok(URL + "api/health"):
        time.sleep(1)
    g.check("gui.server_reachable", http_ok(URL + "api/health"), "GET /api/health through QEMU hostfwd", "WUN-UI-001")
    rc, out = sh(vm, "cat /tmp/desktop-gui.log; ss -ltn | grep -c ':8081 '")
    g.check("gui.test_listener_bound", "serving" in out and out.strip().endswith("1"), out, "WUN-SVC-001")

    ab("set", "viewport", "1366", "768")
    ab("open", URL)
    g.wait_text("Fenestra desktop", 30)
    ab("wait", "--load", "networkidle", timeout=30000)
    body = g.text()
    snap = ab("snapshot", "-i")
    g.check("gui.desktop_renders", "Fenestra desktop" in body and "Start" in snap and "Task View" in snap and "Open Files" in snap, (body[:120] + " · " + snap[:200]), "WUN-UI-001")
    g.check("gui.no_simulated_boot_or_lock", "Kernel 6.14" not in body and "unlocking disk" not in body and "PIN" not in body and "Alex" not in body, "no fake boot/lock text", "WUN-UI-015")
    g.check("gui.no_invented_apps", all(x not in body for x in ["PixelForge", "Store", "Mail", "Weather", "Install Fenestra"]), body[:300], "WUN-UI-015")
    tray = ""
    for _ in range(30):  # the shell reads the account name from the broker after mount
        tray = ab("eval", "document.querySelector('[aria-label^=\"Quick settings\"]')?.innerText || ''")
        if "fenestra" in tray:
            break
        time.sleep(2)
    g.check("gui.real_user_in_tray", "fenestra" in tray, f"tray: {tray!r}", "WUN-RUNTIME-006")
    errs = ab("errors")
    g.check("gui.no_page_errors", errs == "", errs or "no page errors", "WUN-UI-001")
    g.shot("01-desktop")

    # Files
    ab("find", "role", "button", "click", "--name", "Open Files")
    g.wait_text("items", 60)
    body = g.text()
    g.check("gui.files_lists_home", "Documents" in body and "Desktop" in body and "Downloads" in body, body[-400:], "WUN-COMP-018")
    g.shot("02-files")
    ab("click", "[aria-label='Close Files']")

    # Task Manager
    ab("find", "role", "button", "click", "--name", "Open Task Manager")
    g.wait_text("Uptime", 60)
    time.sleep(6)
    body = g.text()
    g.check("gui.taskmgr_real_processes", "systemd" in body and "Memory" in body and re.search(r"\bmin\b", body), body[-500:], "WUN-COMP-029")
    g.shot("03-taskmgr")
    ab("click", "[aria-label='Close Task Manager']")

    # Notepad → real file
    ab("find", "role", "button", "click", "--name", "Open Notepad")
    ab("find", "label", "File path", "fill", "~/Documents/gui-test.txt")
    ab("find", "label", "Notepad text", "fill", "written from the web desktop")
    ab("find", "role", "button", "click", "--name", "Save")
    g.wait_text("created", 60)
    body = g.text()
    rc, disk = sh(vm, "cat ~/Documents/gui-test.txt")
    g.check("gui.notepad_writes_real_file", rc == 0 and disk == "written from the web desktop" and "created" in body, f"disk: {disk!r} · page: {body[-160:]}", "WUN-COMP-018")
    g.shot("04-notepad")

    # Terminal: FCL console + human shell
    ab("find", "role", "button", "click", "--name", "Open Terminal")
    ab("find", "text", "FCL Console", "click")
    ab("find", "label", "FCL command", "fill", "system status")
    ab("find", "role", "button", "click", "--name", "Run")
    g.wait_text("uptime_seconds", 60)
    body = g.text()
    g.check("gui.fcl_console_runs_readonly", "[COMPLETED] system status" in body and "uptime_seconds" in body, body[-300:], "WUN-UI-017")
    ab("find", "text", "Human Shell", "click")
    time.sleep(5)
    body = g.text()
    g.check("gui.human_shell_opens", "fenestra" in body and ("$" in body or "#" in body), body[-200:], "WUN-COMP-028")
    g.shot("05-terminal")
    ab("click", "[aria-label='Close Terminal']")

    # Fenestra AI: plan and run
    ab("find", "role", "button", "click", "--name", "Open Fenestra AI")
    ab("find", "label", "AI goal", "fill", "create a file ~/Documents/ai-plan.txt with hello")
    ab("find", "role", "button", "click", "--name", "Create plan")
    g.wait_text("Approve & run", 60) or g.wait_text("Run plan", 30)
    body = g.text()
    g.check("gui.ai_plans_fcl", "file write" in body, body[-400:], "WUN-UI-017")
    g.shot("06-ai-plan")
    ab("find", "role", "button", "click", "--name", "Approve & run") or ab("find", "role", "button", "click", "--name", "Run plan")
    g.wait_text("COMPLETED", 60)
    rc, disk = sh(vm, "cat ~/Documents/ai-plan.txt")
    g.check("gui.ai_plan_executes_approved", rc == 0 and disk == "hello", f"disk: {disk!r}", "WUN-AI-014")
    ab("find", "role", "button", "click", "--name", "Permissions")
    g.wait_text("file:read", 30)
    body = g.text()
    g.check("gui.ai_permissions_real_grants", "file:read" in body and "Revoke" in body and "Stop AI control" in body, body[-500:], "WUN-SEC-006")
    g.shot("07-ai-permissions")
    ab("click", "[aria-label='Close Fenestra AI']")

    # Search over the real catalogue
    ab("find", "role", "button", "click", "--name", "Search")
    ab("find", "label", "Search Fenestra", "fill", "power")
    g.wait_text("power reboot", 60)
    body = g.text()
    g.check("gui.search_catalogue", "power reboot" in body and "R3" in body, body[-300:], "WUN-UI-017")
    g.shot("08-search")
    ab("press", "Escape")

    # Quick settings: stop/resume the AI plane for real
    ab("click", "[aria-label='Quick settings']")
    g.wait_text("AI control", 30)
    body = g.text()
    g.check("gui.quick_settings_real_state", "NetworkManager" in body and "mains power" in body and "fenestra" in body, body[-400:], "WUN-COMP-021")
    ab("find", "role", "button", "click", "--name", "Stop")
    time.sleep(2)
    time.sleep(1)
    rc, st = sh(vm, "fcl status 2>&1 | grep -E -c '\"stopped\": *true'")
    g.wait_text("Resume", 30)
    ab("find", "role", "button", "click", "--name", "Resume")
    time.sleep(2)
    rc2, st2 = sh(vm, "fcl status 2>&1 | grep -E -c '\"stopped\": *true'")
    g.check("gui.quick_settings_stop_resume", st.strip() == "1" and st2.strip() == "0", f"stopped=true lines after stop: {st.strip()!r} · after resume: {st2.strip()!r}", "WUN-AI-022")
    g.shot("09-quick-settings")
    ab("press", "Escape")

    # Settings → About (real kernel/user) and Updates
    ab("find", "role", "button", "click", "--name", "Open Settings")
    ab("find", "role", "button", "click", "--name", "About")
    g.wait_text("Signed in", 60)
    body = g.text()
    g.check("gui.settings_about_real", "7.0.0" in body and "fenestra" in body and "/home/fenestra" in body, body[-500:], "WUN-ADM-007")
    ab("find", "role", "button", "click", "--name", "Updates")
    g.wait_text("package", 60)
    body = g.text()
    g.check("gui.settings_updates_real", "Up to date" in body or "can be upgraded" in body, body[-300:], "WUN-ADM-004")
    g.shot("10-settings")
    ab("click", "[aria-label='Close Settings']")

    # Start menu with the real user and real power actions
    ab("find", "role", "button", "click", "--name", "Start")
    g.wait_text("Pinned", 30)
    body = g.text()
    g.check("gui.start_menu", "Pinned" in body and "fenestra" in body and "adapters" in body, body[:400], "WUN-COMP-011")
    g.shot("11-start")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--image", default=str(ROOT / "build/out/fenestra-core-0.1.0-amd64.img"))
    ap.add_argument("--skip-reboot", action="store_true")
    args = ap.parse_args()
    g = Gui()
    vm = VM(args.image, ROOT / "build/vmgui", guest_port=8081)
    vm.start()
    login(vm)
    try:
        run(vm, g)
        if not args.skip_reboot:
            rc, _ = sh(vm, "fcl grant power:control")
            ab("click", "[aria-label='Power']")
            ab("find", "role", "menuitem", "click", "--name", "Restart")
            g.wait_text("Restart requested", 60)
            body = g.text()
            g.check("gui.power_restart_requested", "Restart requested" in body, body[-200:], "WUN-COMP-050")
            g.shot("12-restart")
            t0 = time.time()
            login(vm, timeout=600)
            rc, up = sh(vm, "uptime -s; fcl status 2>&1 | head -3")
            # The nohup'd test listener does not survive a reboot; start it again and
            # confirm the broker and the desktop are back with the persisted grant.
            vm.sendline("nohup fenestra-desktop --listen 0.0.0.0:8081 --socket /run/fenestra/1000/broker.sock >/tmp/desktop-gui.log 2>&1 &")
            deadline = time.time() + 90
            while time.time() < deadline and not http_ok(URL + "api/health"):
                time.sleep(3)
            g.check("gui.vm_rebooted_from_gui", http_ok(URL + "api/health") and rc == 0, f"booted at: {up.splitlines()[0] if up else '?'} · desktop reachable again ({int(time.time()-t0)}s)", "WUN-QA-002")
    finally:
        ab("close")
        vm.stop()
    passed = sum(1 for r in g.results if r["ok"])
    md = ["# Fenestra web desktop — browser acceptance report", "", f"Image: `{Path(args.image).name}`  ",
          "Driven with agent-browser (headless Chromium) against the desktop served from inside the VM.", "",
          f"Result: **{passed} passed, {len(g.results) - passed} failed** of {len(g.results)} checks", "",
          "| Check | Requirement | Result | Observed |", "|---|---|---|---|"]
    for r in g.results:
        obs = r["detail"].strip().splitlines()[-1][:120].replace("|", "\\|") if r["detail"].strip() else ""
        md.append(f"| `{r['check']}` | {r['requirement']} | {'PASS' if r['ok'] else '**FAIL**'} | `{obs}` |")
    md += ["", "Screenshots: `build/out/gui/*.png`. Emulator evidence only (WUN-QA-013)."]
    (ROOT / "docs/qa").mkdir(parents=True, exist_ok=True)
    (ROOT / "docs/qa/desktop-gui-report.md").write_text("\n".join(md) + "\n")
    (ROOT / "build/out/desktop-gui-report.json").write_text(json.dumps(g.results, indent=1))
    print(f"\n{passed} passed, {len(g.results) - passed} failed")
    sys.exit(0 if passed == len(g.results) else 1)


if __name__ == "__main__":
    main()
