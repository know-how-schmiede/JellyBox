"""Preview/install a verified user service, retaining and restoring the previous deployment."""
from __future__ import annotations
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from urllib.parse import urlsplit

UNIT = "jellybox.service"

def quote(value: str) -> str:
    if any(c in value for c in "\r\n\x00"):
        raise ValueError("Zeilenumbruch oder NUL im Dienstargument")
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"').replace("%", "%%").replace("$", "$$") + '"'

def atomic_write(path: Path, data: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, delete=False) as handle:
        temporary = Path(handle.name)
        handle.write(data)
    try:
        os.chmod(temporary, 0o600)
        os.replace(temporary, path)
    finally:
        temporary.unlink(missing_ok=True)

def activate(root: Path, release: str | None) -> None:
    current = root / "current"
    if current.exists() and not current.is_symlink():
        raise ValueError("current ist kein Versionslink; Abbruch")
    if release is None:
        if current.is_symlink():
            current.unlink()
        return
    target = Path(release).resolve(strict=True)
    if not target.is_relative_to(root / "releases"):
        raise ValueError("Versionsziel liegt nicht im bestätigten releases-Ordner")
    with tempfile.TemporaryDirectory(prefix=".activate-", dir=root) as folder:
        link = Path(folder) / "current"
        link.symlink_to(target, target_is_directory=True)
        os.replace(link, current)

def plan(root: Path, release: Path, video: Path | list[Path], config_home: Path, server: str | None = None, jellyfin: bool = False) -> dict:
    root = root.resolve(strict=True)
    release = release.resolve(strict=True)
    videos = [video] if isinstance(video, Path) else video
    if not 1 <= len(videos) <= 3:
        raise ValueError("Ein bis drei lokale Testdateien angeben")
    videos = [item.resolve(strict=True) for item in videos]
    if not release.is_relative_to(root / "releases") or release == root / "releases":
        raise ValueError("Kandidat muss unter dem bestätigten releases-Ordner liegen")
    if any(not item.is_file() for item in videos):
        raise ValueError("Lokale Testdatei fehlt")
    binary = release / "jellybox"
    record = json.loads((release / "BUILD.json").read_text(encoding="utf-8"))
    if hashlib.sha256(binary.read_bytes()).hexdigest() != record["binary_sha256"]:
        raise ValueError("Binärhash stimmt nicht mit BUILD.json überein")
    current = root / "current"
    if (current.exists() or current.is_symlink()) and not current.is_symlink():
        raise ValueError("current ist kein Versionslink; Abbruch")
    if current.is_symlink() and not current.resolve(strict=True).is_relative_to(root / "releases"):
        raise ValueError("Vorheriger Versionslink zeigt außerhalb von releases")
    unit = config_home / "systemd/user" / UNIT
    if unit.is_symlink() or (unit.exists() and not unit.read_text(encoding="utf-8").startswith("# Managed by JellyBox.")):
        raise ValueError("Vorhandene fremde Unit wird nicht überschrieben")
    template = (Path(__file__).resolve().parent.parent / "packaging/jellybox.service.in").read_text(encoding="utf-8")
    content = template.replace("@EXECUTABLE@", quote(str(current / "jellybox")))
    content = content.replace("@VIDEOS@", " ".join("--test-video " + quote(str(item)) for item in videos)).replace("@STATE@", quote(str(root / "state/playback.state")))
    jellyfin = jellyfin or server is not None
    arguments = "--jellyfin --session-file " + quote(str(root / "state/jellyfin-session.json")) if jellyfin else ""
    if server is not None:
        address = urlsplit(server)
        if address.scheme not in ("http", "https") or not address.hostname or address.username is not None or address.password is not None or address.query or address.fragment or any(c in server for c in "\r\n\x00"):
            raise ValueError("Ungültige Jellyfin-Serveradresse")
        _ = address.port
        arguments += " --server-url " + quote(server)
    content = content.replace("@JELLYFIN@", arguments)
    return {"root": root, "release": release, "binary": binary, "videos": videos, "unit": unit,
            "content": content, "version": record["version"], "jellyfin": jellyfin, "server": server}

def systemctl(*args: str, check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(["systemctl", "--user", *args], check=check, capture_output=True, text=True, timeout=25)

def restore(p: dict, previous: dict) -> None:
    systemctl("stop", UNIT, check=False)
    systemctl("disable", UNIT, check=False)
    activate(p["root"], previous["current"])
    if previous["unit"] is None:
        p["unit"].unlink(missing_ok=True)
    else:
        atomic_write(p["unit"], previous["unit"])
    systemctl("daemon-reload")
    if previous["enabled"]:
        systemctl("enable", UNIT)
    if previous["active"]:
        systemctl("start", UNIT)

def apply(p: dict) -> None:
    version = subprocess.check_output([str(p["binary"]), "--version"], text=True, encoding="utf-8").strip()
    if not version.endswith("Version " + p["version"]):
        raise ValueError("Tatsächliche Binärversion passt nicht zum Nachweis")
    with tempfile.TemporaryDirectory(prefix="jellybox-unit-check-") as temporary:
        check_unit = Path(temporary) / UNIT
        check_unit.write_text(p["content"].replace(quote(str(p["root"] / "current/jellybox")), quote(str(p["binary"]))), encoding="utf-8")
        subprocess.run(["systemd-analyze", "--user", "verify", str(check_unit)], check=True, capture_output=True, text=True)
    current = p["root"] / "current"
    previous = {"current": str(current.resolve()) if current.is_symlink() else None,
                "unit": p["unit"].read_text(encoding="utf-8") if p["unit"].exists() else None,
                "active": systemctl("is-active", UNIT, check=False).returncode == 0,
                "enabled": systemctl("is-enabled", UNIT, check=False).returncode == 0}
    state = p["root"] / "state"
    state.mkdir(mode=0o700, exist_ok=True)
    atomic_write(state / "deployment.previous.json", json.dumps(previous, indent=2))
    try:
        if previous["active"]:
            systemctl("stop", UNIT)
        activate(p["root"], str(p["release"]))
        atomic_write(p["unit"], p["content"])
        systemctl("daemon-reload")
        systemctl("enable", "--now", UNIT)
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            pid = systemctl("show", UNIT, "-p", "MainPID", "--value").stdout.strip()
            if pid.isdigit() and int(pid) and Path(f"/proc/{pid}/exe").resolve() == p["binary"]:
                if systemctl("is-active", UNIT, check=False).returncode == 0:
                    print("Dienst gestartet, tatsächliche Binärdatei und Grafik-Bereitschaft geprüft.")
                    return
            time.sleep(0.25)
        raise RuntimeError("Kandidat hat keine Grafik-Bereitschaft gemeldet")
    except Exception:
        restore(p, previous)
        print("Vorherige Unit und Versionszuordnung wiederhergestellt.")
        raise

def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--release", type=Path, required=True)
    parser.add_argument("--video", type=Path, required=True, action="append", help="Für bis zu drei Testvideos wiederholen")
    parser.add_argument("--apply", action="store_true", help="Geprüften Benutzerdienst tatsächlich aktivieren")
    parser.add_argument("--jellyfin", action="store_true", help="Jellyfin-Serverzugang beim Start öffnen")
    parser.add_argument("--server", help="Anfängliche Jellyfin-HTTP-/HTTPS-Adresse; sonst Discovery")
    args = parser.parse_args()
    config = Path(os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config")))
    p = plan(args.root, args.release, args.video, config, server=args.server, jellyfin=args.jellyfin)
    print(f"Version: {p['version']}\nQuelle: {p['release']}\nAktivierung: {p['root'] / 'current'}\nUnit: {p['unit']}")
    print(p["content"])
    if args.apply:
        os.umask(0o077)
        apply(p)
    else:
        print("Nur Vorschau; keine Zieländerung.")

if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        print(error.stderr or error.stdout or str(error), file=sys.stderr)
        raise SystemExit(error.returncode) from error
