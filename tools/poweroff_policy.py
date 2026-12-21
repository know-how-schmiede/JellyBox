#!/usr/bin/env python3
"""Preview or explicitly install a scoped logind power-off rule; never shut down."""
import argparse
import json
import os
from pathlib import Path
import re


def render(username: str) -> str:
    if username == "root" or not re.fullmatch(r"[a-z_][a-z0-9_-]{0,31}", username):
        raise ValueError("Ungültiger lokaler Benutzername")
    return '''// JellyBox: manual power-off only, for one user's jellybox.service.
// No reboot, inhibitor bypass, sudo access, relay control or automatic schedule.
polkit.addRule(function(action, subject) {
    if (subject.user !== USER ||
        (action.id !== "org.freedesktop.login1.power-off" &&
         action.id !== "org.freedesktop.login1.power-off-multiple-sessions")) {
        return;
    }
    try {
        var group = polkit.spawn(["/usr/bin/cat", "/proc/" + subject.pid + "/cgroup"]);
        if (group.indexOf("/user.slice/user-") >= 0 &&
            group.indexOf("/jellybox.service\\n") >= 0) {
            return polkit.Result.YES;
        }
    } catch (error) {
        return;
    }
});
'''.replace("USER", json.dumps(username))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--user", required=True)
    parser.add_argument("--output", type=Path, help="Nur eine unprivilegierte Vorlagendatei schreiben")
    parser.add_argument("--install", action="store_true", help="Mit lokalem sudo die geprüfte Regel installieren; kein Shutdown")
    args = parser.parse_args()
    rule = render(args.user)
    if args.install:
        if args.output or not hasattr(os, "geteuid") or os.geteuid() != 0:
            parser.error("--install benötigt lokales sudo und darf nicht mit --output kombiniert werden")
        destination = Path("/etc/polkit-1/rules.d/49-jellybox-poweroff.rules")
        install(destination, rule)
        print(f"Regel installiert: {destination}. Kein Herunterfahren ausgeführt.")
    elif args.output:
        with args.output.open("x", encoding="utf-8", newline="\n") as output:
            output.write(rule)
        print(f"Vorlage: {args.output}. Nicht installiert; kein Herunterfahren ausgeführt.")
    else:
        print(rule, end="")


def install(destination: Path, rule: str) -> None:
    if destination.is_symlink():
        raise ValueError("Verlinkte Regeldatei wird nicht verändert")
    if destination.exists():
        if destination.read_text(encoding="utf-8") != rule:
            raise ValueError("Vorhandene abweichende Regel wird nicht überschrieben")
        return
    # Exclusive creation; no replacement of an existing rule, even after a race.
    with destination.open("x", encoding="utf-8", newline="\n") as output:
        os.fchmod(output.fileno(), 0o644)
        output.write(rule)


if __name__ == "__main__":
    main()
