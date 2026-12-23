"""Read-only Polkit/logind checks in the disposable image boot; never power off."""

import json
import os
from pathlib import Path
import shlex
import subprocess
import sys

PREFIX = "org.freedesktop.login1."


def authorized(action):
    # Bind the request to this actual process identity, including start time.
    fields = Path("/proc/self/stat").read_text().rsplit(") ", 1)[1].split()
    subject = f"{os.getpid()},{fields[19]},{os.getuid()}"
    result = subprocess.run(["pkcheck", "--action-id", PREFIX + action, "--process", subject],
                            capture_output=True, text=True, timeout=15)
    # pkcheck documents 1..3 as non-authorized results (including a challenge
    # without interaction), and 126/127 as invocation/authority failures:
    # https://manpages.debian.org/trixie/polkitd/pkcheck.1.en.html
    if result.returncode not in (0, 1, 2, 3):
        raise ValueError(f"Polkit check failed for {action}: {result.returncode}: {result.stderr}")
    return result.returncode == 0


def check(service):
    if os.getuid() == 0:
        raise ValueError("Authorization must be checked as an unprivileged user")
    expected = {"power-off": service, "power-off-multiple-sessions": service,
                "reboot": False, "power-off-ignore-inhibit": False}
    actual = {name: authorized(name) for name in expected}
    if actual != expected:
        raise ValueError(f"Unexpected power-off authorization: {actual}; expected {expected}")
    if service:
        result = subprocess.run(["busctl", "--system", "call", "org.freedesktop.login1",
            "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "CanPowerOff"],
            capture_output=True, text=True, timeout=15, check=True)
        if shlex.split(result.stdout) != ["s", "yes"]:
            raise ValueError(f"logind CanPowerOff did not confirm yes: {result.stdout}")
        actual["can_poweroff"] = "yes"
    print(json.dumps(actual))


if __name__ == "__main__":
    if sys.argv[1:] not in (["--service"], ["--outside-service"]):
        raise SystemExit("Specify --service or --outside-service")
    check(sys.argv[1:] == ["--service"])
