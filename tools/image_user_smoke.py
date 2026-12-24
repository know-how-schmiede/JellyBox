"""Run the real Cloud-init user module in a disposable image test overlay."""

import json
from pathlib import Path
import pwd
import subprocess
import sys
from types import SimpleNamespace

from cloudinit import distros, util
from cloudinit.config import cc_raspberry_pi, cc_users_groups
from cloudinit.distros import ug_util


def check(optional_admin):
    config = util.read_conf_with_confd("/etc/cloud/cloud.cfg")
    klass = distros.fetch(config["system_info"]["distro"])
    distro = klass("jellybox", config["system_info"], None)
    assert distro.name in cc_raspberry_pi.meta["distros"]
    cloud = SimpleNamespace(distro=distro, get_public_ssh_keys=lambda: [])
    account = pwd.getpwnam("jellybox")
    assert account.pw_uid == 1000 and account.pw_dir == "/home/jellybox"
    assert not Path("/etc/ssh/sshd_config.d/rename_user.conf").exists()
    shadow = Path("/etc/shadow").read_bytes()
    if optional_admin:
        # Same singular-user shape emitted by Imager 2. Password is a public
        # fixture confined to this overlay; production remains locked.
        hashed = subprocess.check_output(["openssl", "passwd", "-6", "-stdin"],
                                         input=b"disposable-smoke-fixture\n").decode().strip()
        config["user"] = {"name": "maintenance", "hashed_passwd": hashed,
                          "lock_passwd": False, "sudo": None}
    users, _ = ug_util.normalize_users_groups(config, distro)
    assert set(users) == ({"maintenance"} if optional_admin else set()), users.keys()
    cc_users_groups.handle("users_groups", config, cloud, [])
    assert pwd.getpwnam("jellybox") == account
    assert next(line for line in Path("/etc/shadow").read_bytes().splitlines()
                if line.startswith(b"jellybox:")) == next(
                    line for line in shadow.splitlines() if line.startswith(b"jellybox:"))
    if optional_admin:
        admin = pwd.getpwnam("maintenance")
        assert admin.pw_uid > 1000 and admin.pw_dir == "/home/maintenance"
        groups = subprocess.check_output(["id", "-nG", "maintenance"], text=True).split()
        assert "sudo" in groups
        assert not any("NOPASSWD" in line and not line.lstrip().startswith("#")
                       for p in Path("/etc/sudoers.d").iterdir() if p.is_file()
                       for line in p.read_text().splitlines())
        try:
            distro.create_user("jellybox", hashed_passwd=hashed, lock_passwd=False)
        except ValueError:
            pass
        else:
            raise AssertionError("Reserved app account was accepted as an Imager user")
        assert pwd.getpwnam("jellybox") == account
    assert "sudo" not in subprocess.check_output(["id", "-nG", "jellybox"], text=True).split()
    print(json.dumps({"app_user": "jellybox", "uid": 1000,
                      "optional_admin": optional_admin, "cloud_init_user_module": "passed"}))


if __name__ == "__main__":
    check(sys.argv[1:] == ["--optional-admin"])
