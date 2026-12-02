"""Runs the Jay VM on the host and checks that the session works.

Usage: host.py run-vm                              run with a window (QEMU_OPTS overrides it)
       host.py test                                boot headless and check the session
"""

import json
import os
import re
import socket
import subprocess
import sys
import tempfile
import time

VM = os.environ["JAY_VM"]  # the run script of the guest


def qmp(path):
    s = socket.socket(socket.AF_UNIX)
    for _ in range(50):
        try:
            s.connect(path)
            break
        except OSError:
            time.sleep(0.1)
    f = s.makefile("rw")
    json.loads(f.readline())

    def call(cmd, **args):
        f.write(json.dumps({"execute": cmd, "arguments": args}) + "\n")
        f.flush()
        while True:
            reply = json.loads(f.readline())
            if "return" in reply or "error" in reply:
                return reply

    call("qmp_capabilities")
    return call


def distinct_colors(ppm):
    """The number of different colors in a sample of the pixels of a binary PPM."""
    with open(ppm, "rb") as f:
        assert f.readline().strip() == b"P6"
        f.readline()
        f.readline()
        data = f.read()
    return len({data[i : i + 3] for i in range(0, len(data) - 2, 3 * 7)})


def run_vm(extra):
    tmp = tempfile.mkdtemp(prefix="jay-vm-")
    env = dict(
        os.environ,
        NIX_DISK_IMAGE=f"{tmp}/disk.qcow2",
        TMPDIR=tmp,
        QEMU_OPTS=os.environ.get("QEMU_OPTS", "-display gtk"),
    )
    os.execve(VM, [VM, *extra], env)


def test():
    tmp = tempfile.mkdtemp(prefix="jay-vm-test-")
    serial, sock = f"{tmp}/serial", f"{tmp}/qmp"
    env = dict(
        os.environ,
        NIX_DISK_IMAGE=f"{tmp}/disk.qcow2",
        TMPDIR=tmp,
        QEMU_KERNEL_PARAMS="jay.selftest=1",
        QEMU_OPTS=" ".join(
            [
                "-display none",
                f"-chardev file,id=ser,path={serial}",
                "-serial chardev:ser",
                f"-qmp unix:{sock},server=on,wait=off",
            ]
        ),
    )
    vm = subprocess.Popen([VM], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    call = qmp(sock)
    seen = set()
    deadline = time.time() + 300
    ok = False
    try:
        while time.time() < deadline and vm.poll() is None:
            try:
                text = open(serial, errors="replace").read()
            except OSError:
                text = ""
            for found in re.finditer(r"JAY-VM-TEST: (.*)", text):
                line = found.group(1).strip()
                if found.start() not in seen:
                    seen.add(found.start())
                    print(line, flush=True)
                    if line.startswith("FAIL"):
                        return 1
                    if line == "PASS":
                        # what the virtual display shows, as opposed to Jay's own
                        # screenshot in the guest
                        shot = f"{tmp}/screen.ppm"
                        reply = call("screendump", filename=shot, format="ppm")
                        if "error" in reply:
                            print("FAIL screendump:", reply["error"])
                            return 1
                        colors = distinct_colors(shot)
                        print(f"the virtual display shows {colors} different colors")
                        ok = colors >= 4
                        if not ok:
                            print("FAIL the virtual display is blank")
                        return 0 if ok else 1
            time.sleep(1)
        print("FAIL timed out")
        return 1
    finally:
        try:
            call("quit")
        except Exception:
            vm.kill()
        vm.wait()
        if not ok:
            print(f"(serial log is in {tmp})")


if __name__ == "__main__":
    if sys.argv[1:2] == ["test"]:
        sys.exit(test())
    elif sys.argv[1:2] == ["run-vm"]:
        run_vm(sys.argv[2:])
    else:
        sys.exit(__doc__)
