"""Verify a complete source archive, then atomically publish an immutable snapshot.

SOURCE.json is a map of relative filenames to SHA-256 values. A mutable build
copy may be resumed separately; final artifacts still require their source proof.
"""
from __future__ import annotations
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import shutil
import tarfile
import tempfile

RECEIPT = '.jellybox-source.json'

def digest(path: Path) -> str:
    value = hashlib.sha256()
    with path.open('rb') as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b''): value.update(chunk)
    return value.hexdigest()

def sync_folder(path: Path) -> None:
    if os.name == 'posix':
        fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY)
        try: os.fsync(fd)
        finally: os.close(fd)

def safe_name(name: str) -> str:
    path = PurePosixPath(name)
    if not name or '\\' in name or ':' in name or path.is_absolute() or any(p in ('', '.', '..') for p in name.split('/')):
        raise ValueError('Ungültiger Archivpfad')
    return path.as_posix()

def destination(root: Path, target: Path) -> Path:
    root = root.resolve(strict=True)
    if target.is_symlink(): raise ValueError('Ziel ist ein Link')
    value = target.resolve()
    if value.parent != root: raise ValueError('Ziel muss ein direkter Unterordner des bestätigten Wurzelordners sein')
    return value

@contextmanager
def lock(root: Path):
    import fcntl
    path = root / '.jellybox-stage.lock'
    if path.is_symlink(): raise ValueError('Sperre ist ein Link')
    with path.open('a+b') as handle:
        os.chmod(path, 0o600)
        try: fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error: raise RuntimeError('Andere Quellvorbereitung läuft bereits') from error
        try: yield
        finally: fcntl.flock(handle, fcntl.LOCK_UN)

def verify(folder: Path, manifest: dict) -> None:
    if folder.is_symlink() or not folder.is_dir():
        raise ValueError('Quellordner fehlt oder ist ein Link')
    files = set()
    for path in folder.rglob('*'):
        if path.is_symlink(): raise ValueError('Link im Quellstand')
        if path.is_file(): files.add(path.relative_to(folder).as_posix())
    if files != set(manifest) | {'SOURCE.json', RECEIPT}:
        raise ValueError('Unvollständiger oder veränderter Quellstand')
    if json.loads((folder / 'SOURCE.json').read_text(encoding='utf-8')) != manifest:
        raise ValueError('Quellmanifest wurde verändert')
    for name, expected in manifest.items():
        if digest(folder / name) != expected: raise ValueError('Quellhash stimmt nicht überein: ' + name)

def publish(root: Path, archive: Path, target: Path, expected: str) -> Path:
    root = root.resolve(strict=True); target = destination(root, target)
    if archive.is_symlink() or not archive.is_file() or digest(archive) != expected:
        raise ValueError('Archiv fehlt oder wurde nicht vollständig und unverändert übertragen')
    with lock(root):
        if target.exists():
            if (target / RECEIPT).is_symlink():
                raise ValueError('Quellnachweis ist ein Link')
            record = json.loads((target / RECEIPT).read_text())
            if record['archive_sha256'] != expected: raise ValueError('Vorhandenes Ziel gehört zu einem anderen Auftrag')
            verify(target, record['files'])
            return target
        with tempfile.TemporaryDirectory(prefix='.jellybox-stage-', dir=root) as temporary:
            folder = Path(temporary) / 'source'; folder.mkdir()
            seen = set(); total = 0
            with tarfile.open(archive, 'r:*') as stream:
                for member in stream:
                    name = safe_name(member.name.rstrip('/') if member.isdir() else member.name)
                    if name in seen or name == RECEIPT or not (member.isdir() or member.isfile()):
                        raise ValueError('Doppelter oder unzulässiger Archiveintrag')
                    seen.add(name); total += member.size
                    if len(seen) > 5000 or member.size > 64 << 20 or total > 256 << 20:
                        raise ValueError('Quellarchiv überschreitet die festgelegten Grenzen')
                    path = folder / name
                    if member.isdir(): path.mkdir(parents=True, exist_ok=True); continue
                    path.parent.mkdir(parents=True, exist_ok=True)
                    with stream.extractfile(member) as source, path.open('xb') as output:
                        shutil.copyfileobj(source, output, 1 << 20)
                        output.flush(); os.fsync(output.fileno())
                    path.chmod(0o644)
                    os.utime(path, None)
            manifest = json.loads((folder / 'SOURCE.json').read_text(encoding='utf-8'))
            if not isinstance(manifest, dict) or not manifest: raise ValueError('Quellmanifest fehlt')
            for name, value in manifest.items():
                safe_name(name)
                if name in ('SOURCE.json', RECEIPT) or not isinstance(value, str) or len(value) != 64 or any(c not in '0123456789abcdef' for c in value):
                    raise ValueError('Ungültiges Quellmanifest')
            (folder / RECEIPT).write_text(json.dumps({'archive_sha256':expected,'files':manifest}, sort_keys=True), encoding='utf-8')
            with (folder / RECEIPT).open('rb') as receipt: os.fsync(receipt.fileno())
            verify(folder, manifest)
            for parent in sorted((p for p in folder.rglob('*') if p.is_dir()), reverse=True): sync_folder(parent)
            sync_folder(folder)
            os.replace(folder, target); sync_folder(root)
    return target

def build_copy(root: Path, source: Path, target: Path) -> Path:
    root = root.resolve(strict=True); target = destination(root, target)
    source = destination(root, source)
    if (source / RECEIPT).is_symlink():
        raise ValueError('Quellnachweis ist ein Link')
    record = json.loads((source / RECEIPT).read_text()); verify(source, record['files'])
    with lock(root):
        if target.exists():
            if (target / RECEIPT).is_symlink() or (target / RECEIPT).read_bytes() != (source / RECEIPT).read_bytes():
                raise ValueError('Buildziel gehört zu einem anderen Quellauftrag')
            return target
        with tempfile.TemporaryDirectory(prefix='.jellybox-build-', dir=root) as temporary:
            folder = Path(temporary) / 'work'; shutil.copytree(source, folder)
            for name in record['files']: os.utime(folder / name, None)
            for path in folder.rglob('*'):
                if path.is_file():
                    with path.open('rb') as handle: os.fsync(handle.fileno())
            for parent in sorted((p for p in folder.rglob('*') if p.is_dir()), reverse=True): sync_folder(parent)
            sync_folder(folder)
            os.replace(folder, target); sync_folder(root)
    return target

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, required=True)
    parser.add_argument('--archive', type=Path, required=True)
    parser.add_argument('--sha256', required=True)
    parser.add_argument('--destination', type=Path, required=True)
    parser.add_argument('--build', type=Path)
    args = parser.parse_args()
    source = publish(args.root, args.archive, args.destination, args.sha256)
    print('Vollständiger Quellstand geprüft:', source)
    if args.build: print('Fortsetzbares Buildziel:', build_copy(args.root, source, args.build))

if __name__ == '__main__':
    try: main()
    except (OSError, ValueError, KeyError, TypeError, RuntimeError, tarfile.TarError) as error:
        raise SystemExit(str(error)) from error
