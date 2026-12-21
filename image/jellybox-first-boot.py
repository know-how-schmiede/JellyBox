#!/usr/bin/python3
"""Bind the generic image to the user created by Raspberry Pi Imager."""

import json
import os
from pathlib import Path
import pwd
import re
import subprocess
import sys

sys.path.insert(0, "/usr/lib/jellybox")
from jellybox_session import server_url


class UserSetupRequired(ValueError):
    """The image needs an ordinary Imager-created user before it can start."""


def validate_account(account):
    if (account.pw_uid != 1000 or not re.fullmatch(r"[a-z_][a-z0-9_-]{0,31}", account.pw_name)
            or Path(account.pw_dir) != Path("/home") / account.pw_name
            or account.pw_shell not in ("/bin/bash", "/bin/sh", "/usr/bin/bash", "/usr/bin/sh")):
        raise UserSetupRequired(
            "JellyBox: Benutzer-Einrichtung fehlt. Bitte in Raspberry Pi Imager "
            "einen normalen Benutzer (z.B. pi), kein root-Konto, einrichten. "
            "JellyBox laeuft mit UID 1000 ohne Rootrechte.")


def run(*args):
    subprocess.run(args, check=True)


def configure_user(home=None, boot_config=Path("/boot/firmware/jellybox-config.json")):
    if os.getuid() == 0:
        raise ValueError("User configuration must run without root privileges")
    home = home or Path.home()
    config = home / ".config/jellybox/image.json"
    config.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    options = json.loads(boot_config.read_text())
    if not isinstance(options, dict) or set(options) != {"server_url"}:
        raise ValueError("Invalid boot configuration")
    address = server_url(options["server_url"])
    if not config.exists():
        with config.open("x", encoding="utf-8") as stream:
            json.dump({"server_url": address}, stream)
            stream.write("\n")
        config.chmod(0o600)
    wants = home / ".config/systemd/user/default.target.wants"
    wants.mkdir(parents=True, exist_ok=True)
    link = wants / "jellybox.service"
    target = "/usr/lib/systemd/user/jellybox.service"
    if link.is_symlink() and os.readlink(link) == target:
        return
    # Do not replace a foreign unit or a different service link.
    link.symlink_to(target)


def setup():
    if os.getuid() != 0:
        raise ValueError("First boot setup requires root")
    marker = Path("/var/lib/jellybox/ready")
    if marker.exists():
        return
    try:
        account = pwd.getpwuid(1000)
    except KeyError as error:
        raise UserSetupRequired("JellyBox: Normalen Benutzer in Raspberry Pi Imager einrichten; UID 1000 fehlt.") from error
    validate_account(account)
    if not Path(account.pw_dir).is_dir():
        raise UserSetupRequired("JellyBox: Das Home-Verzeichnis des Imager-Benutzers fehlt.")
    run("usermod", "-a", "-G", "video,render,input,audio", account.pw_name)
    run("runuser", "-u", account.pw_name, "--", "/usr/bin/env", "-i",
        f"HOME={account.pw_dir}", f"USER={account.pw_name}",
        "PATH=/usr/bin:/bin", "/usr/bin/python3", __file__, "--configure-user")
    run("loginctl", "enable-linger", account.pw_name)
    # Refresh the manager's supplementary groups once on first boot only.
    run("systemctl", "restart", "user@1000.service")
    marker.parent.mkdir(parents=True, exist_ok=True)
    marker.write_text(account.pw_name + "\n", encoding="ascii")


if __name__ == "__main__":
    os.umask(0o077)
    if sys.argv[1:] == ["--configure-user"]:
        configure_user()
    elif not sys.argv[1:]:
        try:
            setup()
        except UserSetupRequired as error:
            print(str(error), flush=True)
            raise SystemExit(78) from None
    else:
        raise SystemExit("Unsupported first boot arguments")
