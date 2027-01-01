#!/usr/bin/env python3
"""QEMU/UEFI boot-test harness for the Fenestra core image (WUN-BUILD-006, WUN-QA-002).

Starts the disk image with OVMF firmware, captures the serial console from the
first byte, waits for text, types commands and records a transcript. The VM
runs without KVM (TCG) and without root.

    python3 vm.py boot            # boot to login, log in, print status
    python3 vm.py shell "cmd"     # (requires a running session file) — see suite.py
"""
import os
import re
import socket
import subprocess
import sys
import time
from pathlib import Path

HOSTTOOLS = os.environ.get("HOSTTOOLS", os.path.expanduser("~/opt/hosttools"))
OVMF_CODE = os.path.join(HOSTTOOLS, "usr/share/OVMF/OVMF_CODE_4M.fd")
OVMF_VARS = os.path.join(HOSTTOOLS, "usr/share/OVMF/OVMF_VARS_4M.fd")


class VM:
    def __init__(self, image, workdir, serial_log=None, hostfwd=8080, extra_args=None, memory=2048, guest_port=8080):
        self.image = Path(image)
        self.work = Path(workdir)
        self.work.mkdir(parents=True, exist_ok=True)
        self.vars = self.work / "OVMF_VARS.fd"
        if not self.vars.exists():
            self.vars.write_bytes(Path(OVMF_VARS).read_bytes())
        self.serial_sock = self.work / "serial.sock"
        self.mon_sock = self.work / "mon.sock"
        self.log = open(serial_log or (self.work / "serial.log"), "ab")
        self.buf = b""
        self.extra = extra_args or []
        self.hostfwd = hostfwd
        self.guest_port = guest_port
        self.memory = memory
        self.proc = None
        self.serial = None

    def start(self, boot_menu=False, kernel_args_override=None):
        for f in (self.serial_sock, self.mon_sock):
            if f.exists():
                f.unlink()
        cmd = ["qemu-system-x86_64"]
        for d in ("usr/share/qemu", "usr/share/seabios", "usr/lib/ipxe/qemu"):
            cmd += ["-L", os.path.join(HOSTTOOLS, d)]
        cmd += ["-machine", "q35", "-cpu", "max", "-m", str(self.memory), "-smp", "2",
                "-drive", f"if=pflash,format=raw,readonly=on,file={OVMF_CODE}",
                "-drive", f"if=pflash,format=raw,file={self.vars}",
                "-drive", f"file={self.image},format=raw,if=virtio,discard=unmap",
                "-netdev", f"user,id=n0,hostfwd=tcp:127.0.0.1:{self.hostfwd}-:{self.guest_port}",
                "-device", "virtio-net-pci,netdev=n0",
                "-display", "none", "-vga", "std",
                "-serial", f"unix:{self.serial_sock},server,nowait",
                "-monitor", f"unix:{self.mon_sock},server,nowait"]
        if boot_menu:
            cmd += ["-boot", "menu=on"]
        cmd += self.extra
        self.proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        deadline = time.time() + 20
        while time.time() < deadline and not self.serial_sock.exists():
            time.sleep(0.1)
        self.serial = socket.socket(socket.AF_UNIX)
        self.serial.connect(str(self.serial_sock))
        self.serial.settimeout(0.2)
        return self

    def read(self, seconds=1.0):
        end = time.time() + seconds
        while time.time() < end:
            try:
                data = self.serial.recv(65536)
                if data:
                    self.buf += data
                    self.log.write(data)
                    self.log.flush()
            except socket.timeout:
                pass
        return self.text()

    def text(self):
        t = self.buf.decode(errors="replace")
        return re.sub(r"\x1b\[[0-9;=?]*[a-zA-Z]", "", t)

    def wait_for(self, patterns, timeout=600, quiet=False):
        if isinstance(patterns, str):
            patterns = [patterns]
        end = time.time() + timeout
        start = len(self.text())  # text offset (escape sequences are stripped)
        while time.time() < end:
            self.read(1.0)
            recent = self.text()[max(0, start - 200):]
            for p in patterns:
                if re.search(p, recent):
                    return p
            if not quiet and int(time.time()) % 30 == 0:
                pass
        raise TimeoutError(f"none of {patterns} within {timeout}s; tail: {self.text()[-800:]!r}")

    def send(self, text):
        self.serial.sendall(text.encode())

    def sendline(self, text):
        self.send(text + "\n")

    def monitor(self, command):
        s = socket.socket(socket.AF_UNIX)
        s.connect(str(self.mon_sock))
        time.sleep(0.3)
        s.recv(65536)
        s.sendall((command + "\n").encode())
        time.sleep(1.5)
        out = b""
        s.settimeout(0.5)
        try:
            while True:
                out += s.recv(65536)
        except Exception:
            pass
        s.close()
        return out.decode(errors="replace")

    def screenshot(self, png_path):
        ppm = str(png_path)[:-4] + ".ppm"
        self.monitor(f"screendump {ppm}")
        from vmctl import ppm_to_png  # noqa
        ppm_to_png(ppm, png_path)
        return png_path

    def stop(self):
        if self.proc:
            self.proc.terminate()
            try:
                self.proc.wait(10)
            except Exception:
                self.proc.kill()
        self.log.close()


def login(vm, user="fenestra", password="fenestra", timeout=900):
    """Boot to the login prompt and authenticate over serial (WUN-RUNTIME-007)."""
    vm.wait_for(r"login:", timeout=timeout)
    vm.sendline(user)
    vm.wait_for(r"Password:", timeout=60)
    vm.sendline(password)
    vm.wait_for(r"\$ $", timeout=120)
    return True


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[2]
    image = root / "build/out/fenestra-core-0.1.0-amd64.img"
    vm = VM(image, root / "build/vmtest")
    vm.start()
    try:
        login(vm)
        print("logged in")
        vm.sendline("cat /etc/os-release | head -3; uname -r; systemctl --failed --no-legend | head")
        vm.read(5)
        print(vm.text()[-1500:])
    finally:
        vm.stop()
