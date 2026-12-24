#!/usr/bin/env python3
"""Boot a disposable COW copy of the image with systemd; never modify its rootfs."""

import json
import os
from pathlib import Path
import signal
import subprocess
import time
import uuid


def command(*args, check=True, **kwargs):
    return subprocess.run(list(map(str, args)), check=check, **kwargs)


def smoke_test(mounted, work, optional_admin=False):
    """Exercise first boot and reboot without a real display or network identity."""
    test = work / ("boot-smoke-admin" if optional_admin else "boot-smoke-default")
    test.mkdir()
    for name in ("upper", "overlay-work", "root"):
        (test / name).mkdir()
    root = test / "root"
    command("mount", "-t", "overlay", "overlay", "-o",
            f"lowerdir={mounted},upperdir={test / 'upper'},workdir={test / 'overlay-work'}", root)
    machine = "jellybox-test-" + uuid.uuid4().hex[:12]
    process = None
    try:
        import shutil
        helper = root / "tmp/jellybox-image-user-smoke.py"
        shutil.copyfile(Path(__file__).with_name("image_user_smoke.py"), helper)
        user_check = command("chroot", root, "python3", "/tmp/jellybox-image-user-smoke.py",
                             *(["--optional-admin"] if optional_admin else []),
                             capture_output=True, text=True)
        user_result = json.loads(user_check.stdout)
        helper.unlink()
        shutil.copyfile(Path(__file__).with_name("image_poweroff_check.py"),
                        root / "usr/lib/jellybox/image_poweroff_check.py")
        (root / "etc/cloud/cloud-init.disabled").touch()
        (root / "etc/fstab").write_text("# Container test: no Raspberry Pi block devices.\n")
        config = root / "boot/firmware/jellybox-config.json"
        config.write_text('{"server_url":""}\n')
        config.chmod(0o644)
        # Isolate tests from hardware discovery, network wait and interactive
        # OS prompts. The actual Cloud-init user module ran above; the full
        # Imager/Cloud-init boot sequence still needs a fresh-card Pi test.
        for name in ("systemd-firstboot.service", "NetworkManager-wait-online.service",
                     "systemd-networkd-wait-online.service"):
            path = root / "etc/systemd/system" / name
            path.unlink(missing_ok=True)
            path.symlink_to("/dev/null")
        if optional_admin:
            preset = root / "etc/systemd/system-preset/00-jellybox-smoke.preset"
            preset.write_text("enable ssh.service\n")
            (root / "etc/ssh/sshd_not_to_be_run").unlink(missing_ok=True)
            command("systemctl", "--root", root, "enable", "ssh.service")
        # Replace only the test overlay's player with a notify-capable process.
        # The real user unit, launcher, account setup, permissions and SSH run.
        fake = root / "opt/jellybox/current/jellybox"
        fake.write_text('''#!/usr/bin/python3
import json, os, signal, socket, subprocess, sys, time, traceback
from pathlib import Path
assert os.getuid() == 1000 and os.geteuid() == 1000
try:
    result=subprocess.run([sys.executable, '/usr/lib/jellybox/image_poweroff_check.py', '--service'],
                          capture_output=True, text=True, timeout=75, check=False)
    if result.returncode:
        raise ValueError(result.stderr)
    poweroff=json.loads(result.stdout)
except Exception:
    Path(os.environ['XDG_RUNTIME_DIR'], 'jellybox-smoke-error.txt').write_text(traceback.format_exc())
    raise
Path(os.environ['XDG_RUNTIME_DIR'], 'jellybox-smoke.json').write_text(
    json.dumps({'uid':os.getuid(), 'home':str(Path.home()), 'manual_poweroff':poweroff}))
address=os.environ['NOTIFY_SOCKET']
if address.startswith('@'):address='\\0'+address[1:]
with socket.socket(socket.AF_UNIX,socket.SOCK_DGRAM) as sender:
    sender.connect(address)
    sender.sendall(b'READY=1')
while True:time.sleep(30)
''')
        fake.chmod(0o755)
        log_path = test / "container.log"
        keys = None
        records = []
        for boot in (1, 2):
            with log_path.open("ab") as log:
                process = subprocess.Popen([
                    "systemd-nspawn", "--quiet", "--boot", "--directory", str(root),
                    "--machine", machine, "--register=yes", "--private-users=no",
                    "--private-network", "--console=read-only", "--settings=no", "--link-journal=no",
                ], stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT,
                   start_new_session=True)
                deadline = time.monotonic() + 100
                leader = ""
                while time.monotonic() < deadline:
                    if process.poll() is not None:
                        raise ValueError(f"Test container exited: {process.returncode}")
                    result = command("machinectl", "show", machine, "--property=Leader", "--value",
                                     check=False, capture_output=True, text=True)
                    leader = result.stdout.strip()
                    if leader.isdigit() and int(leader) > 1:
                        guest = Path("/proc") / leader / "root"
                        error = guest / "run/user/1000/jellybox-smoke-error.txt"
                        if error.is_file():
                            raise ValueError(error.read_text())
                        observed = guest / "run/user/1000/jellybox-smoke.json"
                        if observed.is_file():
                            break
                    time.sleep(1)
                else:
                    raise ValueError("User service did not become ready in the test boot")
                def inside(*args, check=True):
                    return command("nsenter", "--target", leader, "--mount", "--pid", "--net",
                                   "--root", "--wd=/", *args, check=check, capture_output=True, text=True)
                inside("/usr/bin/systemctl", "is-active", "user@1000.service")
                ssh = inside("/usr/bin/systemctl", "is-active", "ssh.service", check=False).stdout.strip()
                if ssh != ("active" if optional_admin else "inactive"):
                    raise ValueError(f"Unexpected SSH state: {ssh}")
                ssh_socket = inside("/usr/bin/systemctl", "is-active", "ssh.socket", check=False).stdout.strip()
                if ssh_socket != "inactive":
                    raise ValueError(f"Unexpected SSH socket state: {ssh_socket}")
                if not optional_admin:
                    inside("/usr/bin/python3", "-c",
                           "import socket; s=socket.socket(); s.settimeout(3); "
                           "assert s.connect_ex(('127.0.0.1',22)) != 0; s.close()")
                record = json.loads(observed.read_text())
                if record.get("uid") != 1000 or record.get("home") != "/home/jellybox":
                    raise ValueError("User launcher ran with an unexpected account")
                outside = inside("/usr/sbin/runuser", "-u", "jellybox", "--", "/usr/bin/python3",
                                 "/usr/lib/jellybox/image_poweroff_check.py", "--outside-service")
                other = inside("/usr/sbin/runuser", "-u", "nobody", "--", "/usr/bin/python3",
                               "/usr/lib/jellybox/image_poweroff_check.py", "--outside-service")
                if optional_admin:
                    inside("/usr/bin/python3", "-c",
                           "import socket; s=socket.create_connection(('127.0.0.1',22),3); "
                           "assert s.recv(128).startswith(b'SSH-2.0-'); s.close()")
                    options = inside("/usr/sbin/sshd", "-T", "-C",
                                     "user=jellybox,host=localhost,addr=127.0.0.1").stdout
                    if "denyusers jellybox" not in options.splitlines():
                        raise ValueError("The app account is not excluded from SSH")
                from build_test_image import sha256
                public_keys = {p.name: sha256(p) for p in (guest / "etc/ssh").glob("ssh_host_*_key.pub")}
                if not public_keys:
                    raise ValueError("No device SSH host keys were generated")
                if keys is not None and keys != public_keys:
                    raise ValueError("SSH host keys changed on reboot")
                keys = public_keys
                condition = inside("/usr/bin/systemctl", "show", "regenerate_ssh_host_keys.service",
                                   "--property=ConditionResult", "--value").stdout.strip()
                if condition != ("yes" if boot == 1 else "no"):
                    raise ValueError(f"Unexpected first-boot condition on boot {boot}: {condition}")
                records.append({"boot": boot, "ssh": ssh, "ssh_socket": ssh_socket,
                                "manual_poweroff": record["manual_poweroff"],
                                "outside_service": json.loads(outside.stdout),
                                "other_user": json.loads(other.stdout),
                                "user_uid": 1000, "native_key_unit_condition": condition})
                command("machinectl", "terminate", machine)
                process.wait(timeout=20)
                process = None
        return {"scope": "real Cloud-init user module; systemd container; simulated player; no Pi hardware",
                "users": user_result, "boots": records, "host_keys_stable_after_reboot": True}
    except Exception:
        log = test / "container.log"
        if log.exists():
            print(log.read_text(errors="replace")[-16000:], flush=True)
        raise
    finally:
        if process:
            command("machinectl", "terminate", machine, check=False,
                    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                process.wait(timeout=20)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait(timeout=10)
        command("umount", root)
