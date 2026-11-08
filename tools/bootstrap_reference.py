#!/usr/bin/env python3
"""Restore frozen development sources from a preloaded, checksum-bound input.

A trusted ordinary-job preparation step obtains the manifest's generic package
with read-only access. This program never fetches source history or credentials.
Rust package consumers do not need this development-only TypeScript baseline.
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import stat
import subprocess
import sys
import tarfile
import tempfile

import bootstrap_tooling

ROOT = Path(__file__).resolve().parents[1]
INPUT_MANIFEST = ROOT / 'contracts/inputs/typescript-reference.json'
MAX_UNPACKED_BYTES = 32 * 1024 * 1024
MAX_MEMBERS = 4096


class InvalidInput(ValueError):
    """Closed diagnostics intentionally omit supplied paths and archive content."""


def require(condition: bool, message: str) -> None:
    if not condition:
        raise InvalidInput(message)


def load_input(root: Path = ROOT) -> dict:
    record = json.loads((root / 'contracts/inputs/typescript-reference.json').read_text())
    baseline = json.loads((root / 'contracts/manifest.json').read_text())['baseline']
    require(record.get('schema_version') == 1 and record.get('owner') == 'goshawks.io', 'Invalid input owner/schema')
    require(record.get('package') == 'scm-sdk-typescript-reference' and record.get('file') == 'source.tar.gz', 'Unexpected source package')
    require(record.get('source', {}).get('revision') == baseline['commit'], 'Historical source revision differs from frozen baseline')
    require(record.get('consumer') == {'repository': 'goshawks.io/scm-sdk-rs', 'recipe': 'tools/bootstrap_reference.py'}, 'Input consumer differs')
    expected = 'https://git.cdot.io/api/packages/goshawks.io/generic/' + record['package'] + '/' + record['version'] + '/' + record['file']
    require(record.get('download_url') == expected, 'Input URL differs from new registry identity')
    digest = record.get('sha256')
    require(isinstance(digest, str) and len(digest) == 64 and all(c in '0123456789abcdef' for c in digest), 'Invalid archive digest')
    require(type(record.get('size')) is int and 0 < record['size'] <= MAX_UNPACKED_BYTES, 'Invalid archive size')
    return record


def verified_payload(archive: Path, record: dict) -> bytes:
    require(not archive.is_symlink(), 'Preloaded archive must be a regular file')
    flags = os.O_RDONLY | getattr(os, 'O_NOFOLLOW', 0) | getattr(os, 'O_NONBLOCK', 0)
    try:
        descriptor = os.open(archive, flags)
    except OSError as exc:
        raise InvalidInput('Preloaded archive unavailable') from exc
    with os.fdopen(descriptor, 'rb') as stream:
        metadata = os.fstat(stream.fileno())
        require(stat.S_ISREG(metadata.st_mode), 'Preloaded archive must be a regular file')
        require(metadata.st_size == record['size'], 'Archive size mismatch')
        payload = stream.read(record['size'] + 1)
    require(len(payload) == record['size'], 'Archive changed during read')
    require(hashlib.sha256(payload).hexdigest() == record['sha256'], 'Archive SHA-256 mismatch')
    return payload


def extract_payload(payload: bytes, destination: Path) -> None:
    """Extract only bounded plain files/directories into an empty owned directory."""
    require(destination.is_dir() and not destination.is_symlink() and not any(destination.iterdir()), 'Extraction destination must be empty and owned')
    with tarfile.open(fileobj=io.BytesIO(payload), mode='r:gz') as archive:
        members = []
        seen: set[str] = set()
        total = 0
        for member in archive:
            require(len(members) < MAX_MEMBERS, 'Too many archive entries')
            members.append(member)
            name = member.name.rstrip('/')
            path = PurePosixPath(name)
            require(bool(path.parts) and not path.is_absolute() and '..' not in path.parts and '\\' not in name and ':' not in name,
                    'Unsafe archive path')
            require(name == path.as_posix() and name not in seen, 'Duplicate or noncanonical archive path')
            require(not any(p in ('.git', 'node_modules') or p.startswith('.env') for p in path.parts), 'Forbidden source metadata in input')
            require(member.isfile() or member.isdir(), 'Archive links and special files are forbidden')
            require(not member.mode & 0o7000, 'Special permission bits are forbidden')
            seen.add(name)
            total += member.size
            require(total <= MAX_UNPACKED_BYTES, 'Unpacked archive exceeds bound')
        # The entire archive was checked before creating a single member.
        for member in members:
            target = destination / member.name
            if member.isdir():
                target.mkdir(parents=True, exist_ok=True)
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            require(not target.exists(), 'Conflicting archive file path')
            stream = archive.extractfile(member)
            require(stream is not None, 'Missing archive file data')
            data = stream.read(member.size + 1)
            require(len(data) == member.size, 'Truncated archive member')
            with target.open('xb') as output:
                output.write(data)
            target.chmod(0o755 if member.mode & 0o111 else 0o644)


def verify_baseline(destination: Path, root: Path = ROOT) -> None:
    baseline = json.loads((root / 'contracts/manifest.json').read_text())['baseline']
    require(not (destination / 'package.json').is_symlink(), 'Baseline package metadata must be a regular file')
    require(json.loads((destination / 'package.json').read_text())['version'] == baseline['version'], 'Frozen package version differs')
    subprocess.run([sys.executable, str(root / 'tools/verify-contracts.py'), '--baseline', str(destination)], cwd=root, check=True)


def source_inventory(directory: Path) -> dict:
    result = {}
    for parent, directories, files in os.walk(directory, followlinks=False):
        for name in directories[:]:
            path = Path(parent) / name
            if path.is_symlink():
                if path == directory / 'node_modules' and path.readlink() == ROOT / 'tools/node_modules':
                    directories.remove(name)
                else:
                    raise InvalidInput('Unexpected link in cached baseline')
        for name in files:
            path = Path(parent) / name
            if path == directory / 'node_modules' and path.is_symlink() and path.readlink() == ROOT / 'tools/node_modules':
                continue
            require(not path.is_symlink() and path.is_file(), 'Unexpected link or special file in cached baseline')
            result[path.relative_to(directory).as_posix()] = (hashlib.sha256(path.read_bytes()).hexdigest(), bool(path.stat().st_mode & 0o111))
    return result


def restore(archive: Path, destination: Path, record: dict, verify=verify_baseline) -> None:
    """Always prove preloaded bytes and every cached source file before use."""
    payload = verified_payload(archive, record)
    require(not destination.is_symlink(), 'Baseline destination must not be a symlink')
    require(not destination.exists() or destination.is_dir(), 'Baseline destination must be a directory')
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='scm-sdk-reference-', dir=destination.parent) as temporary:
        staged = Path(temporary) / 'source'
        staged.mkdir()
        extract_payload(payload, staged)
        verify(staged)
        if destination.exists():
            require(source_inventory(destination) == source_inventory(staged), 'Cached baseline differs from exact immutable input')
        else:
            require(not destination.is_symlink(), 'Baseline destination appeared during verification')
            staged.rename(destination)


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input-archive', type=Path, default=os.environ.get('SCM_SDK_REFERENCE_ARCHIVE'),
                        help='Preloaded source.tar.gz from the pinned new generic package; required on every invocation')
    parser.add_argument('--tooling-capsule', type=Path, default=os.environ.get('SCM_SDK_NPM_CAPSULE'),
                        help='Preloaded exact npm capsule from contracts/inputs/npm-tooling.json')
    parser.add_argument('--verify-only', action='store_true', help='Restore/prove exact source without installing npm tooling')
    args = parser.parse_args(argv)
    if args.input_archive is None:
        parser.error('--input-archive or SCM_SDK_REFERENCE_ARCHIVE is required; no source fetch fallback exists')
    if not args.verify_only and args.tooling_capsule is None:
        parser.error('--tooling-capsule or SCM_SDK_NPM_CAPSULE is required for offline tooling')
    try:
        destination = ROOT / '.local/typescript'
        restore(Path(args.input_archive), destination, load_input())
        if not args.verify_only:
            bootstrap_tooling.install(ROOT, Path(args.tooling_capsule))

            modules = destination / 'node_modules'
            if modules.is_symlink():
                require(modules.readlink() == ROOT / 'tools/node_modules', 'Unexpected existing module link')
            else:
                require(not modules.exists(), 'Reference node_modules must be an owned symlink')
                modules.symlink_to(ROOT / 'tools/node_modules', target_is_directory=True)
        print('Frozen source verified from new registry input; no source history fetched. No live or release acceptance claimed.')
        return 0
    except (OSError, ValueError, KeyError, TypeError, tarfile.TarError, subprocess.CalledProcessError):
        print('Frozen source preparation failed; inspect input bindings and retained verifier outcome.', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
