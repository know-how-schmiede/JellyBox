"""Preview/install a verified user service, retaining and restoring the previous deployment."""
from __future__ import annotations
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import uuid
from urllib.parse import urlsplit

UNIT = "jellybox.service"

def quote(value: str) -> str:
    if any(c in value for c in "\r\n\x00"):
        raise ValueError("Zeilenumbruch oder NUL im Dienstargument")
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"').replace("%", "%%").replace("$", "$$") + '"'

def atomic_write(path: Path, data: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, delete=False) as handle:
            temporary = Path(handle.name)
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
        os.chmod(temporary, 0o600)
        os.replace(temporary, path)
        sync_directory(path.parent)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)

def sync_directory(path: Path) -> None:
    if os.name == 'posix':
        descriptor = os.open(path, os.O_RDONLY | os.O_DIRECTORY)
        try:
            os.fsync(descriptor)
        finally:
            os.close(descriptor)

def activate(root: Path, release: str | None) -> None:
    current = root / "current"
    if current.exists() and not current.is_symlink():
        raise ValueError("current ist kein Versionslink; Abbruch")
    if release is None:
        if current.is_symlink():
            current.unlink()
            sync_directory(root)
        return
    target = Path(release).resolve(strict=True)
    if not target.is_relative_to(root / "releases"):
        raise ValueError("Versionsziel liegt nicht im bestätigten releases-Ordner")
    with tempfile.TemporaryDirectory(prefix=".activate-", dir=root) as folder:
        link = Path(folder) / "current"
        link.symlink_to(target, target_is_directory=True)
        os.replace(link, current)
        sync_directory(root)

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
    if binary.is_symlink() or not binary.is_file() or (release / 'BUILD.json').is_symlink():
        raise ValueError('Kandidat und Buildnachweis müssen reguläre Dateien sein')
    record_bytes = (release / 'BUILD.json').read_bytes()
    record = json.loads(record_bytes)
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
            "content": content, "version": record["version"], "jellyfin": jellyfin, "server": server,
            "record_digest": hashlib.sha256(record_bytes).hexdigest()}

def systemctl(*args: str, check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(['systemctl', '--user', *args], check=check,
                          capture_output=True, text=True, timeout=25)


class RecoveryRequired(RuntimeError):
    """The journal is retained; no success or rollback is asserted."""


@contextmanager
def deployment_lock(root: Path):
    state = root / 'state'
    if state.is_symlink():
        raise ValueError('Deployment-Zustandsordner ist ein Link')
    state.mkdir(mode=0o700, exist_ok=True)
    path = state / 'deployment.lock'
    if path.is_symlink():
        raise ValueError('Deployment-Sperre ist ein Link')
    with path.open('a+b') as handle:
        os.chmod(path, 0o600)
        if os.name == 'posix':
            import fcntl
            try:
                fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise RecoveryRequired('Ein anderer Versionswechsel läuft bereits') from error
            try:
                yield
            finally:
                fcntl.flock(handle, fcntl.LOCK_UN)
        else:
            import msvcrt
            handle.seek(0, 2)
            if not handle.tell():
                handle.write(b'0'); handle.flush()
            handle.seek(0)
            try:
                msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
            except OSError as error:
                raise RecoveryRequired('Ein anderer Versionswechsel läuft bereits') from error
            try:
                yield
            finally:
                handle.seek(0)
                msvcrt.locking(handle.fileno(), msvcrt.LK_UNLCK, 1)


def service_state() -> dict:
    reply = systemctl('show', UNIT, '--property=LoadState,ActiveState,MainPID,UnitFileState', check=False)
    if reply.returncode not in (0, 4):
        raise RecoveryRequired('Dienstzustand ist nicht feststellbar')
    values = dict(line.split('=', 1) for line in reply.stdout.splitlines() if '=' in line)
    if values.get('LoadState') == 'not-found':
        return {'active': False, 'enabled': False, 'pid': 0, 'state': 'inactive'}
    active = values.get('ActiveState')
    enabled = values.get('UnitFileState')
    pid = values.get('MainPID', '')
    if active not in ('active', 'inactive', 'failed', 'activating', 'deactivating', 'reloading') or not pid.isdigit():
        raise RecoveryRequired('Unvollständiger Dienstzustand')
    if enabled not in ('enabled', 'disabled', 'enabled-runtime'):
        raise RecoveryRequired('Unerwarteter Aktivierungszustand des Dienstes')
    return {'active': active == 'active', 'enabled': enabled != 'disabled',
            'runtime': enabled == 'enabled-runtime', 'pid': int(pid), 'state': active}


def process_matches(pid: int, binary: Path, digest: str) -> bool:
    try:
        running = Path(f'/proc/{pid}/exe')
        return running.resolve(strict=True) == binary and hashlib.sha256(running.read_bytes()).hexdigest() == digest
    except (OSError, RuntimeError):
        return False


def stopped() -> bool:
    value = service_state()
    return value['state'] in ('inactive', 'failed') and value['pid'] == 0


def await_condition(check, seconds: float = 20) -> bool:
    deadline = time.monotonic() + seconds
    while True:
        try:
            if check():
                return True
        except (OSError, subprocess.SubprocessError, RecoveryRequired):
            pass
        if time.monotonic() >= deadline:
            return False
        time.sleep(0.25)


def journal_path(p: dict) -> Path:
    return p['root'] / 'state/deployment.transaction.json'


def save(p: dict, transaction: dict, **fields) -> None:
    transaction.update(fields)
    atomic_write(journal_path(p), json.dumps(transaction, indent=2))


def load_transaction(p: dict) -> dict | None:
    path = journal_path(p)
    if path.is_symlink():
        raise RecoveryRequired('Transaktionsprotokoll ist ein Link')
    if not path.exists():
        return None
    if path.stat().st_size > 1_048_576:
        raise RecoveryRequired('Transaktionsprotokoll zu groß; keine Zieländerung')
    try:
        record = json.loads(path.read_text(encoding='utf-8'))
        valid = (isinstance(record, dict)
                 and record['status'] in ('applying', 'rollback_pending', 'committed', 'rolled_back')
                 and isinstance(record['phase'], str) and isinstance(record['id'], str)
                 and isinstance(record['target']['release'], str) and isinstance(record['target']['content'], str)
                 and record['target']['content'].startswith('# Managed by JellyBox.')
                 and isinstance(record['target']['digest'], str) and len(record['target']['digest']) == 64
                 and all(c in '0123456789abcdef' for c in record['target']['digest'])
                 and isinstance(record['target']['record_digest'], str) and len(record['target']['record_digest']) == 64
                 and isinstance(record['previous']['active'], bool) and isinstance(record['previous']['enabled'], bool)
                 and (record['previous']['current'] is None or isinstance(record['previous']['current'], str))
                 and (record['previous']['unit'] is None or isinstance(record['previous']['unit'], str))
                 and (record['previous']['current'] is None or (isinstance(record['previous']['digest'], str) and len(record['previous']['digest']) == 64)))
        if not valid:
            raise ValueError('Ungültige Transaktionsfelder')
    except (ValueError, KeyError, TypeError) as error:
        raise RecoveryRequired('Beschädigtes Transaktionsprotokoll; keine Zieländerung') from error
    if record.get('schema') != 1 or record.get('root') != str(p['root']) or record.get('unit') != str(p['unit']):
        raise RecoveryRequired('Transaktionsprotokoll gehört nicht zum gewählten Ziel')
    for candidate in (record['target']['release'], record['previous']['current']):
        if candidate is not None:
            target = Path(candidate).resolve()
            if target == p['root'] / 'releases' or not target.is_relative_to(p['root'] / 'releases'):
                raise RecoveryRequired('Ungültiger Versionspfad im Transaktionsprotokoll')
    content = record['previous']['unit']
    if content is not None and not content.startswith('# Managed by JellyBox.'):
        raise RecoveryRequired('Fremde Unit im Transaktionsprotokoll')
    return record


def desired_matches(p: dict, target: dict) -> bool:
    current = p['root'] / 'current'
    binary = Path(target['release']) / 'jellybox'
    try:
        if hashlib.sha256((binary.parent / 'BUILD.json').read_bytes()).hexdigest() != target['record_digest']:
            return False
    except OSError:
        return False
    if not current.is_symlink() or current.resolve() != binary.parent:
        return False
    if not p['unit'].is_file() or p['unit'].is_symlink() or p['unit'].read_text(encoding='utf-8') != target['content']:
        return False
    value = service_state()
    if not value['active'] or not value['enabled'] or not value['pid']:
        return False
    if not process_matches(value['pid'], binary, target['digest']):
        return False
    return service_state() == value


def command_then_check(p: dict, transaction: dict, phase: str, args: tuple, check) -> None:
    save(p, transaction, phase=phase)
    try:
        systemctl(*args)
    except (OSError, subprocess.SubprocessError) as error:
        # A timed-out command may have completed. Reconcile; never resend blindly.
        save(p, transaction, command_error=type(error).__name__)
    if not await_condition(check):
        raise RecoveryRequired(f'Zustand nach {phase} nicht bestätigt; Protokoll bleibt erhalten')


def verify_previous(p: dict, previous: dict) -> bool:
    current = p['root'] / 'current'
    if previous['current'] is None:
        if current.exists() or current.is_symlink():
            return False
    elif not current.is_symlink() or str(current.resolve()) != previous['current']:
        return False
    if previous['unit'] is None:
        if p['unit'].exists() or p['unit'].is_symlink():
            return False
    elif not p['unit'].is_file() or p['unit'].is_symlink() or p['unit'].read_text(encoding='utf-8') != previous['unit']:
        return False
    value = service_state()
    if value['enabled'] != previous['enabled'] or value.get('runtime', False) != previous.get('runtime', False):
        return False
    if not previous['active']:
        return stopped()
    binary = Path(previous['current']) / 'jellybox'
    return value['active'] and bool(value['pid']) and process_matches(value['pid'], binary, previous['digest'])


def restore(p: dict, previous: dict, transaction: dict | None = None) -> None:
    transaction = transaction or load_transaction(p)
    if transaction is None:
        raise RecoveryRequired('Kein Wiederherstellungsprotokoll vorhanden')
    if previous['current'] is not None:
        binary = Path(previous['current']) / 'jellybox'
        if not binary.is_file() or binary.is_symlink() or hashlib.sha256(binary.read_bytes()).hexdigest() != previous['digest']:
            raise RecoveryRequired('Vorgänger nicht mehr unverändert vorhanden; keine ungeprüfte Rückkehr')
    save(p, transaction, status='rollback_pending')
    if verify_previous(p, previous):
        save(p, transaction, status='rolled_back', phase='verified_previous')
        return
    if service_state()['state'] == 'deactivating':
        if not await_condition(stopped):
            raise RecoveryRequired('Bereits angeforderter Stopp läuft noch; keine doppelte Anforderung')
    elif not stopped():
        command_then_check(p, transaction, 'rollback_stop', ('stop', UNIT), stopped)
    # Never switch files while an unconfirmed candidate may still be running.
    if p['unit'].is_symlink() or (p['unit'].exists() and not p['unit'].read_text(encoding='utf-8').startswith('# Managed by JellyBox.')):
        raise RecoveryRequired('Fremde Unit während Wiederherstellung erkannt')
    save(p, transaction, phase='rollback_files')
    activate(p['root'], previous['current'])
    if previous['unit'] is None:
        p['unit'].unlink(missing_ok=True)
        if p['unit'].parent.exists(): sync_directory(p['unit'].parent)
    else:
        atomic_write(p['unit'], previous['unit'])
    save(p, transaction, phase='rollback_reload')
    systemctl('daemon-reload')
    actual = service_state()
    if actual['enabled'] and actual.get('runtime', False) != previous.get('runtime', False):
        command_then_check(p, transaction, 'rollback_disable_new_mode', ('disable', UNIT), lambda: not service_state()['enabled'])
    enable = ('enable', '--runtime', UNIT) if previous.get('runtime') else ('enable', UNIT)
    command_then_check(p, transaction, 'rollback_enable', enable if previous['enabled'] else ('disable', UNIT),
                       lambda: service_state()['enabled'] == previous['enabled'])
    if previous['active']:
        command_then_check(p, transaction, 'rollback_start', ('start', UNIT), lambda: verify_previous(p, previous))
    if not await_condition(lambda: verify_previous(p, previous)):
        raise RecoveryRequired('Rückkehr nicht bestätigt; Wiederherstellung fortsetzbar')
    save(p, transaction, status='rolled_back', phase='verified_previous')


def recover(p: dict) -> str:
    with deployment_lock(p['root']):
        record = load_transaction(p)
        if record is None:
            return 'Kein offener Versionswechsel.'
        if record['status'] in ('committed', 'rolled_back'):
            verified = desired_matches(p, record['target']) if record['status'] == 'committed' else verify_previous(p, record['previous'])
            if not verified:
                raise RecoveryRequired('Abgeschlossener Wechsel, aber aktueller Zustand abweichend; keine automatische Änderung')
            return 'Abgeschlossener Versionswechsel und aktueller Zustand nachgeprüft: ' + record['status']
        if record['status'] != 'rollback_pending' and desired_matches(p, record['target']):
            save(p, record, status='committed', phase='verified_target')
            return 'Bereits laufender Kandidat nachgeprüft; Vorgänger erhalten.'
        restore(p, record['previous'], record)
        return 'Vorherige Unit, Version und tatsächlicher Dienstzustand nachgeprüft wiederhergestellt.'


def apply(p: dict) -> None:
    with deployment_lock(p['root']):
        existing = load_transaction(p)
        if existing and existing['status'] not in ('committed', 'rolled_back'):
            raise RecoveryRequired('Offener Versionswechsel vorhanden; zuerst --recover ausführen')
        record_bytes = (p['release'] / 'BUILD.json').read_bytes()
        if hashlib.sha256(record_bytes).hexdigest() != p['record_digest']:
            raise ValueError('Buildnachweis wurde seit Vorschau verändert')
        record = json.loads(record_bytes)
        if hashlib.sha256(p['binary'].read_bytes()).hexdigest() != record['binary_sha256']:
            raise ValueError('Kandidat wurde seit Vorschau verändert')
        target = {'release': str(p['release']), 'version': p['version'],
                  'digest': record['binary_sha256'], 'record_digest': p['record_digest'], 'content': p['content']}
        if desired_matches(p, target):
            print('Unveränderter Kandidat bereits aktiv und nachgeprüft; keine erneute Aktivierung.')
            return
        version = subprocess.check_output([str(p['binary']), '--version'], text=True, encoding='utf-8', timeout=10).strip()
        if not version.endswith('Version ' + p['version']):
            raise ValueError('Tatsächliche Binärversion passt nicht zum Nachweis')
        with tempfile.TemporaryDirectory(prefix='jellybox-unit-check-') as temporary:
            check_unit = Path(temporary) / UNIT
            check_unit.write_text(p['content'].replace(quote(str(p['root'] / 'current/jellybox')), quote(str(p['binary']))), encoding='utf-8')
            subprocess.run(['systemd-analyze', '--user', 'verify', str(check_unit)], check=True,
                           capture_output=True, text=True, timeout=15)
        value = service_state()
        if value['state'] not in ('active', 'inactive', 'failed'):
            raise RecoveryRequired('Dienst ist noch im Übergang; kein neuer Wechsel begonnen')
        current = p['root'] / 'current'
        old = str(current.resolve(strict=True)) if current.is_symlink() else None
        digest = hashlib.sha256((Path(old) / 'jellybox').read_bytes()).hexdigest() if old else None
        previous = dict(value, current=old, digest=digest,
                        unit=p['unit'].read_text(encoding='utf-8') if p['unit'].exists() else None)
        if value['active'] and (not old or not process_matches(value['pid'], Path(old) / 'jellybox', digest)):
            raise RecoveryRequired('Laufender Vorgänger passt nicht zum Versionslink')
        transaction = {'schema': 1, 'id': uuid.uuid4().hex, 'root': str(p['root']), 'unit': str(p['unit']),
                       'status': 'applying', 'phase': 'prepared', 'target': target, 'previous': previous}
        save(p, transaction)
        atomic_write(p['root'] / 'state/deployment.previous.json', json.dumps(previous, indent=2))
        try:
            if not stopped():
                command_then_check(p, transaction, 'stop_previous', ('stop', UNIT), stopped)
            save(p, transaction, phase='activate_files')
            activate(p['root'], str(p['release']))
            atomic_write(p['unit'], p['content'])
            save(p, transaction, phase='reload')
            systemctl('daemon-reload')
            command_then_check(p, transaction, 'enable_target', ('enable', UNIT), lambda: service_state()['enabled'])
            command_then_check(p, transaction, 'start_target', ('start', UNIT), lambda: desired_matches(p, target))
            save(p, transaction, status='committed', phase='verified_target')
            print('Dienst, tatsächliche Binärdatei/Hash und Grafik-Bereitschaft geprüft; Wechsel abgeschlossen.')
        except Exception as error:
            save(p, transaction, status='rollback_pending', failure=type(error).__name__)
            try:
                restore(p, previous, transaction)
            except Exception as rollback_error:
                raise RecoveryRequired('Rückkehr unbestätigt; --recover mit dem erhaltenen Protokoll ausführen') from rollback_error
            print('Vorherige Unit, Version und tatsächlicher Dienstzustand nachgeprüft wiederhergestellt.')
            raise


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, required=True)
    parser.add_argument('--release', type=Path)
    parser.add_argument('--video', type=Path, action='append')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--apply', action='store_true')
    mode.add_argument('--recover', action='store_true')
    mode.add_argument('--status', action='store_true')
    parser.add_argument('--jellyfin', action='store_true')
    parser.add_argument('--server')
    args = parser.parse_args()
    config = Path(os.environ.get('XDG_CONFIG_HOME', str(Path.home() / '.config')))
    if args.recover or args.status:
        p = {'root': args.root.resolve(strict=True), 'unit': config / 'systemd/user' / UNIT}
        if args.recover:
            print(recover(p))
        else:
            record = load_transaction(p)
            summary = {key: record[key] for key in ('id', 'status', 'phase')} if record else {'status': 'none'}
            if record:
                try:
                    summary['target_running_verified'] = desired_matches(p, record['target'])
                    summary['previous_state_verified'] = verify_previous(p, record['previous'])
                except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
                    summary['verification_error'] = type(error).__name__
            print(json.dumps(summary))
        return
    if not args.release or not args.video:
        parser.error('--release und --video sind für Vorschau/Aktivierung erforderlich')
    p = plan(args.root, args.release, args.video, config, server=args.server, jellyfin=args.jellyfin)
    print(f"Version: {p['version']}\nQuelle: {p['release']}\nAktivierung: {p['root'] / 'current'}\nUnit: {p['unit']}")
    print(p['content'])
    if args.apply:
        os.umask(0o077)
        apply(p)
    else:
        print('Nur Vorschau; keine Zieländerung.')


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        print(str(error), file=sys.stderr)
        raise SystemExit(1) from error
