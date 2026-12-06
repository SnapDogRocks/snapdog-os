#!/usr/bin/env python3
"""Exercise a locally built SnapDog with real systemd dynamic users on Linux.

Run only in a disposable, isolated VM as root: python3 knx_systemd.py /path/to/snapdog
This is not a substitute for testing the actual OS image, hardware, ETS or RAUC.
"""

import grp
import json
import os
import pathlib
import shutil
import socket
import stat
import subprocess
import sys
import tempfile
import time


def command(*args, **kwargs):
    kwargs.setdefault("check", True)
    return subprocess.run(args, text=True, **kwargs)


def request(path, method, endpoint, body=b""):
    with socket.socket(socket.AF_UNIX) as sock:
        sock.settimeout(3)
        sock.connect(str(path))
        sock.sendall(
            f"{method} {endpoint} HTTP/1.1\r\nHost: localhost\r\n"
            f"Content-Type: application/json\r\nContent-Length: {len(body)}\r\n"
            "Connection: close\r\n\r\n".encode() + body
        )
        chunks = []
        while chunk := sock.recv(8192):
            chunks.append(chunk)
    header, payload = b"".join(chunks).split(b"\r\n\r\n", 1)
    if not header.startswith(b"HTTP/1.1 200 "):
        raise RuntimeError(f"unexpected response: {header!r} {payload!r}")
    return json.loads(payload)


def main(binary):
    if os.geteuid() != 0:
        raise SystemExit("Run as root inside a disposable Linux VM")
    group = grp.getgrnam("adm").gr_gid
    unit_prefix = f"snapdog-knx-qa-{os.getpid()}"
    units = [f"{unit_prefix}-a", f"{unit_prefix}-b"]
    # /run is commonly mounted noexec; the temporary executable must be on an
    # executable filesystem and visible despite DynamicUser's private /tmp.
    with tempfile.TemporaryDirectory(prefix="snapdog-knx-qa-", dir="/var/lib") as name:
        root = pathlib.Path(name)
        root.chmod(0o755)
        executable = root / "snapdog"
        shutil.copyfile(binary, executable)
        executable.chmod(0o755)
        state = root / "state"
        state.mkdir(mode=0o777)
        state.chmod(0o777)
        knx = root / "knx"
        knx.mkdir()
        os.chown(knx, 0, group)
        knx.chmod(0o2770)
        config = root / "snapdog.toml"
        config.write_text(
            f"[system]\nstate_dir = {json.dumps(str(state))}\n"
            "[network]\nbind = '127.0.0.1'\n[http]\nport = 5555\n"
            "[snapcast]\nstreaming_port = 1704\n[mdns]\nenabled = false\n"
            "[knx]\nrole = 'device'\nindividual_address = '1.1.100'\n"
            "restart_after_ets = false\n[[zone]]\nname = 'Test'\n"
        )
        config.chmod(0o644)
        try:
            uids = []
            for index, unit in enumerate(units):
                path = pathlib.Path("/run") / unit / "knx-control.sock"
                command(
                    "systemd-run", "--quiet", f"--unit={unit}",
                    "-p", "DynamicUser=yes", "-p", "Group=adm",
                    "-p", f"RuntimeDirectory={unit}", "-p", "RuntimeDirectoryMode=0710",
                    "-p", "PrivateNetwork=yes", "-p", f"ReadWritePaths={state} {knx}",
                    "-p", f"Environment=SNAPDOG_KNX_LOCAL_SOCKET={path}",
                    "-p", f"Environment=SNAPDOG_KNX_LOCAL_GROUP={group}",
                    "-p", f"Environment=SNAPDOG_KNX_STATE_DIR={knx}",
                    "-p", f"Environment=SNAPDOG_KNX_STATE_GROUP={group}",
                    str(executable), "--config", str(config),
                )
                deadline = time.monotonic() + 30
                while True:
                    try:
                        status = request(path, "GET", "/device-status")
                        break
                    except (OSError, ValueError):
                        if time.monotonic() >= deadline:
                            command("journalctl", "-u", unit, "--no-pager", "-n", "100", check=False)
                            raise
                        time.sleep(0.1)
                assert status["online"] and status["individual_address"] == ("1.1.100" if index == 0 else "1.2.1")
                assert request(path, "PUT", "/programming-mode", b"true") is True
                assert request(path, "GET", "/device-status")["programming_mode"]
                if index == 0:
                    # KNXnet/IP routing indication containing A_IndividualAddress_Write
                    # to 1.2.1. Enter only this service's private network namespace.
                    pid = command("systemctl", "show", "-p", "MainPID", "--value", unit, capture_output=True).stdout.strip()
                    command(
                        "nsenter", "-t", pid, "-n", "/usr/bin/python3", "-c",
                        "import socket; s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); "
                        "s.sendto(bytes.fromhex('0610053000132900b0e0ffb100000300c01201'),('127.0.0.1',3671))",
                    )
                    deadline = time.monotonic() + 5
                    while request(path, "GET", "/device-status")["individual_address"] != "1.2.1":
                        if time.monotonic() >= deadline:
                            raise RuntimeError("KNX individual address assignment was not applied")
                        time.sleep(0.1)
                command(
                    "systemd-run", "--quiet", "--wait", "--pipe", "--collect",
                    "-p", "SupplementaryGroups=adm", "-p", "CapabilityBoundingSet=CAP_NET_BIND_SERVICE",
                    "-p", "NoNewPrivileges=yes", "/usr/bin/python3", "-c",
                    "import socket,sys; s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); "
                    "s.sendall(b'GET /device-status HTTP/1.1\\r\\nHost: localhost\\r\\n\\r\\n'); "
                    "assert s.recv(4096).startswith(b'HTTP/1.1 200 ')", str(path),
                )
                uids.append(path.stat().st_uid)
                command("systemctl", "stop", unit)
                memory = knx / "knx-memory.bin"
                info = memory.stat()
                assert info.st_gid == group and stat.S_IMODE(info.st_mode) == 0o640
                command(
                    "systemd-run", "--quiet", "--wait", "--pipe", "--collect",
                    "-p", "SupplementaryGroups=adm", "-p", "CapabilityBoundingSet=CAP_NET_BIND_SERVICE",
                    "-p", "NoNewPrivileges=yes", "/usr/bin/python3", "-c",
                    "import pathlib,sys; assert pathlib.Path(sys.argv[1]).read_bytes().startswith(b'SDKM')",
                    str(memory),
                )
                denied = subprocess.run(
                    ["setpriv", "--reuid=nobody", "--regid=nogroup", "--clear-groups", "test", "-r", str(memory)],
                    check=False,
                )
                assert denied.returncode != 0, "untrusted user can read ETS state"
            assert uids[0] != uids[1], f"test requires two distinct dynamic UIDs, got {uids}"
            print(f"Two systemd starts succeeded; dynamic UIDs: {uids}; ETS file: group={group}, mode=0640")
        finally:
            for unit in units:
                subprocess.run(["systemctl", "stop", unit], check=False, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: knx_systemd.py /path/to/snapdog")
    main(sys.argv[1])
