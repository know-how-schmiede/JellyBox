#!/usr/bin/python3
"""Start the image's client as the Imager-created user, never as root."""

import json
import os
from pathlib import Path
from urllib.parse import urlsplit


def server_url(value):
    if not isinstance(value, str):
        raise ValueError("server_url must be a string")
    if not value:
        return ""
    parsed = urlsplit(value)
    if (parsed.scheme not in ("http", "https") or not parsed.hostname
            or parsed.username or parsed.password or parsed.query or parsed.fragment
            or any(c.isspace() or ord(c) < 32 for c in value)):
        raise ValueError("server_url must be an HTTP(S) address without credentials")
    # Also validate malformed ports before passing the address to the client.
    _ = parsed.port
    return value.rstrip("/")


def arguments(home):
    state = home / ".local/state/jellybox"
    state.mkdir(parents=True, exist_ok=True, mode=0o700)
    config = home / ".config/jellybox/image.json"
    options = json.loads(config.read_text()) if config.exists() else {}
    if not isinstance(options, dict) or set(options) - {"server_url"}:
        raise ValueError("Unsupported JellyBox image configuration")
    address = server_url(options.get("server_url", ""))
    args = ["/opt/jellybox/current/jellybox", "--gui", "--kiosk", "--jellyfin",
            "--state-file", str(state / "gui-state.json"),
            "--session-file", str(state / "jellyfin-session.json")]
    for number in range(1, 4):
        args += ["--test-video", f"/opt/jellybox/media/test-{number}.mp4"]
    if address:
        args += ["--server-url", address]
    return args


if __name__ == "__main__":
    if os.getuid() == 0:
        raise SystemExit("JellyBox must run as an ordinary user")
    os.umask(0o077)
    command = arguments(Path.home())
    os.execv(command[0], command)
