"""Keep the image's application account separate from Imager maintenance users."""

from cloudinit.distros import debian, raspberry_pi_os


class Distro(raspberry_pi_os.Distro):
    def __init__(self, name, cfg, paths):
        # Keep eligibility for Raspberry Pi OS-specific Cloud-init modules.
        super().__init__("raspberry-pi-os", cfg, paths)

    def create_user(self, name, **kwargs):
        # Raspberry Pi OS normally renames UID 1000 for the first configured
        # user. JellyBox already owns that identity. Imager creates a separate
        # ordinary account, using Debian's existing account implementation.
        if (name in ("jellybox", "root") or str(kwargs.get("uid")) == "1000"
                or kwargs.get("homedir") == "/home/jellybox"):
            raise ValueError("jellybox is reserved; choose a different maintenance username")
        return super().create_user(name, **kwargs)

    def add_user(self, name, **kwargs):
        return debian.Distro.add_user(self, name, **kwargs)
