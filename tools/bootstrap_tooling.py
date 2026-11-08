#!/usr/bin/env python3
"""Internal exact npm capsule consumer; no registry fetch or privileged identity.

The published consumer entrypoint is bootstrap_reference.py. JSON recipe strings
are provenance only and are never executed. All npm argv/environment are fixed.
"""
from __future__ import annotations

import base64
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import stat
import subprocess
import tarfile
import tempfile
from urllib.parse import quote

MAX_INPUT_SIZE = 128 * 1024 * 1024
MAX_MEMBERS = 1024
NODE_VERSION = 'v22.23.2'
NPM_VERSION = '10.9.8'


class InvalidTooling(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise InvalidTooling(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read_json(path):
    def pairs(items):
        value = {}
        for key, item in items:
            require(key not in value, 'Duplicate JSON field')
            value[key] = item
        return value
    return json.loads(path.read_text(), object_pairs_hook=pairs)


def safe_relative(value):
    require(isinstance(value, str), 'Invalid capsule path')
    path = PurePosixPath(value)
    require(bool(path.parts) and not path.is_absolute() and '..' not in path.parts
            and '\\' not in value and ':' not in value and value == path.as_posix(), 'Unsafe capsule path')
    require(not any(p in ('.git', 'node_modules') or p.startswith('.env') for p in path.parts), 'Forbidden capsule metadata')
    return path


def load_manifest(root):
    record = read_json(root / 'contracts/inputs/npm-tooling.json')
    require(type(record.get('schema_version')) is int and record['schema_version'] == 1, 'Invalid capsule schema')
    require(record.get('owner') == 'goshawks.io' and record.get('package') == 'scm-sdk-npm-tooling'
            and record.get('file') == 'capsule.tar.gz', 'Invalid capsule package identity')
    require(record.get('consumer') == {'repository': 'goshawks.io/scm-sdk-rs', 'recipe': 'tools/bootstrap_reference.py'}, 'Invalid capsule consumer binding')
    require(re.fullmatch(r'lock-[0-9a-f]{16}-[0-9a-f]{16}', record.get('version', '')) is not None, 'Invalid capsule version')
    require(re.fullmatch(r'[0-9a-f]{64}', record.get('sha256', '')) is not None and record['sha256'] != '0' * 64, 'Invalid capsule digest')
    require(type(record.get('size')) is int and 0 < record['size'] <= MAX_INPUT_SIZE, 'Invalid capsule size')
    expected = 'https://git.cdot.io/api/packages/goshawks.io/generic/scm-sdk-npm-tooling/' + quote(record['version'], safe='') + '/capsule.tar.gz'
    require(record.get('download_url') == expected, 'Invalid capsule registry binding')
    return record


def verified_bytes(path, record):
    require(not path.is_symlink(), 'Capsule must be a regular file')
    flags = os.O_RDONLY | getattr(os, 'O_NOFOLLOW', 0) | getattr(os, 'O_NONBLOCK', 0)
    with os.fdopen(os.open(path, flags), 'rb') as source:
        info = os.fstat(source.fileno())
        require(stat.S_ISREG(info.st_mode) and info.st_size == record['size'], 'Capsule size/type mismatch')
        data = source.read(record['size'] + 1)
    require(len(data) == record['size'] and digest(data) == record['sha256'], 'Capsule SHA-256 mismatch')
    return data


def extract_capsule(data, target):
    require(target.is_dir() and not target.is_symlink() and not any(target.iterdir()), 'Capsule extraction target must be empty')
    with tarfile.open(fileobj=io.BytesIO(data), mode='r:gz') as archive:
        members = []
        seen = set()
        total = 0
        for member in archive:
            path = safe_relative(member.name)
            require(member.isfile() and not member.mode & 0o7000, 'Capsule links/special files/modes are forbidden')
            require(member.name not in seen and not any('/'.join(path.parts[:i]) in seen for i in range(1, len(path.parts)))
                    and not any(old.startswith(member.name + '/') for old in seen), 'Capsule duplicate/file collision')
            total += member.size
            require(total <= MAX_INPUT_SIZE and len(members) < MAX_MEMBERS, 'Capsule extraction limit exceeded')
            seen.add(member.name)
            members.append(member)
        # Validate every member before creating any file.
        for member in members:
            destination = target / member.name
            destination.parent.mkdir(parents=True, exist_ok=True)
            content = archive.extractfile(member).read(member.size + 1)
            require(len(content) == member.size, 'Truncated capsule member')
            with destination.open('xb') as stream:
                stream.write(content)
            destination.chmod(0o644)


def verify_tree(capsule_root, root):
    capsule = read_json(capsule_root / 'CAPSULE.json')
    lock_bytes = (root / 'tools/package-lock.json').read_bytes()
    package_bytes = (root / 'tools/package.json').read_bytes()
    require((capsule_root / 'package-lock.json').read_bytes() == lock_bytes
            and (capsule_root / 'package.json').read_bytes() == package_bytes, 'Capsule differs from current tooling lock/manifest')
    require(capsule.get('schema_version') == 1 and capsule.get('kind') == 'exact_npm_tooling_tarballs'
            and capsule.get('lock_sha256') == digest(lock_bytes)
            and capsule.get('package_json_sha256') == digest(package_bytes), 'Invalid capsule source binding')
    locked = json.loads(lock_bytes)['packages']
    records = capsule['packages']
    require(isinstance(records, list) and len(records) == len(locked) - 1
            and {r['lock_path'] for r in records} == set(locked) - {''}, 'Capsule package coverage differs')
    files = set()
    tarballs = []
    for item in records:
        source = locked[item['lock_path']]
        require(item['version'] == source['version'] and item['resolved_url'] == source['resolved']
                and item['integrity'] == source['integrity'], 'Capsule package lock binding differs')
        require(re.fullmatch(r'[0-9a-f]{64}', item['sha256']) is not None
                and item['payload_path'] == 'tarballs/' + item['sha256'] + '.tgz', 'Invalid tarball path binding')
        path = capsule_root / safe_relative(item['payload_path'])
        data = path.read_bytes()
        integrity = item['integrity']
        require(isinstance(integrity, str) and integrity.startswith('sha512-') and ' ' not in integrity, 'Unsupported npm integrity')
        require(len(data) == item['size'] and digest(data) == item['sha256']
                and hashlib.sha512(data).digest() == base64.b64decode(integrity[7:], validate=True), 'Tarball integrity mismatch')
        files.add(item['payload_path'])
        tarballs.append(path)
        notices = list(item['notices'])
        if item.get('shared_notice_basis'):
            notices.append(item['shared_notice_basis']['notice'])
        for notice in notices:
            path = safe_relative(notice['capsule_path'])
            require(path.parts[0] == 'licenses', 'Notice escaped license subtree')
            data = (capsule_root / path).read_bytes()
            require(len(data) == notice['size'] and digest(data) == notice['sha256'], 'Retained notice differs')
            files.add(path.as_posix())
    license_index = capsule['license_index']
    require(license_index['path'] == 'licenses/index.json'
            and digest((capsule_root / 'licenses/index.json').read_bytes()) == license_index['sha256'], 'License index differs')
    files.update(('CAPSULE.json', 'package.json', 'package-lock.json', 'licenses/index.json'))
    actual = {p.relative_to(capsule_root).as_posix() for p in capsule_root.rglob('*') if p.is_file()}
    require(actual == files, 'Capsule has unowned or missing files')
    return tarballs


def environment(home, cache):
    # Distinct paths are required: npm rejects double-loading /dev/null.
    global_config = home / 'empty-global.npmrc'
    with global_config.open('x'):
        pass
    return {'PATH': os.environ.get('PATH', ''), 'HOME': str(home), 'TMPDIR': str(home),
            'LANG': 'en_US.UTF-8', 'CI': 'true', 'NPM_CONFIG_USERCONFIG': os.devnull,
            'NPM_CONFIG_GLOBALCONFIG': str(global_config), 'NPM_CONFIG_CACHE': str(cache),
            'NPM_CONFIG_OFFLINE': 'true', 'NPM_CONFIG_IGNORE_SCRIPTS': 'true',
            'NPM_CONFIG_AUDIT': 'false', 'NPM_CONFIG_FUND': 'false',
            'NPM_CONFIG_UPDATE_NOTIFIER': 'false'}


def toolchain(env):
    node = shutil.which('node', path=env['PATH'])
    npm = shutil.which('npm', path=env['PATH'])
    require(node is not None and npm is not None, 'Pinned Node/npm profile is unavailable')
    for program, expected in ((node, NODE_VERSION), (npm, NPM_VERSION)):
        value = subprocess.run([program, '--version'], cwd=Path(env['HOME']), env=env, capture_output=True, text=True)
        require(value.returncode == 0 and value.stdout.strip() == expected, 'Pinned Node/npm version differs')
    return npm


def offline_ci(npm, project, env):
    subprocess.run([npm, 'ci', '--offline', '--ignore-scripts', '--no-audit', '--no-fund'],
                   cwd=project, env=env, check=True)


def commit_modules(prepared, modules):
    """Keep a recoverable old tree outside disposable staging until commit succeeds."""
    recovery = None
    if modules.exists():
        recovery = Path(tempfile.mkdtemp(prefix='.npm-recovery-', dir=modules.parent))
        backup = recovery / 'node_modules'
        try:
            modules.rename(backup)
        except OSError:
            recovery.rmdir()
            raise
    try:
        prepared.rename(modules)
    except OSError as failure:
        if recovery is not None:
            # Never overwrite a destination that appeared during the failed commit.
            require(not modules.exists() and not modules.is_symlink(),
                    'Module commit failed; previous modules preserved in tooling recovery directory')
            try:
                backup.rename(modules)
            except OSError as rollback:
                raise InvalidTooling('Module rollback failed; previous modules preserved in tooling recovery directory') from rollback
            recovery.rmdir()
        raise failure
    if recovery is not None:
        shutil.rmtree(recovery)


def install(root, archive):
    """Install only proven input data with fixed offline argv; commit modules last."""
    root = Path(root)
    tools = root / 'tools'
    require(root.is_dir() and not root.is_symlink() and tools.is_dir() and not tools.is_symlink(), 'Unsafe workspace tooling directory')
    for config in (root / '.npmrc', tools / '.npmrc'):
        require(not config.exists() and not config.is_symlink(), 'Unexpected project npm configuration')
    modules = tools / 'node_modules'
    require(not modules.is_symlink() and (not modules.exists() or modules.is_dir()), 'Unsafe tooling module destination')
    record = load_manifest(root)
    data = verified_bytes(Path(archive), record)
    with tempfile.TemporaryDirectory(prefix='.npm-stage-', dir=tools) as temporary:
        stage = Path(temporary)
        home = stage / 'home'; home.mkdir()
        cache = stage / 'cache'; cache.mkdir()
        env = environment(home, cache)
        npm = toolchain(env)
        extracted = stage / 'capsule'; extracted.mkdir()
        extract_capsule(data, extracted)
        tarballs = verify_tree(extracted, root)
        project = stage / 'project'; project.mkdir()
        for name in ('package.json', 'package-lock.json'):
            (project / name).write_bytes((extracted / name).read_bytes())
        subprocess.run([npm, 'cache', 'add', '--offline', '--ignore-scripts', '--no-audit', '--no-fund',
                        *map(str, tarballs)], cwd=project, env=env, check=True)
        offline_ci(npm, project, env)
        require((project / 'package.json').read_bytes() == (tools / 'package.json').read_bytes()
                and (project / 'package-lock.json').read_bytes() == (tools / 'package-lock.json').read_bytes(), 'npm changed source bindings')
        installed = read_json(project / 'node_modules/.package-lock.json')['packages']
        locked = read_json(tools / 'package-lock.json')['packages']
        for path, package in installed.items():
            require(path in locked and package['version'] == locked[path]['version']
                    and package.get('integrity') == locked[path].get('integrity'), 'Installed package differs from lock')
        require(all(path in installed for path, package in locked.items() if path and not package.get('optional')), 'Missing nonoptional locked package')
        require(not modules.is_symlink() and (not modules.exists() or modules.is_dir()),
                'Tooling destination changed during preparation')
        commit_modules(project / 'node_modules', modules)
    return {'status': 'installed_offline', 'input_sha256': record['sha256'], 'node': NODE_VERSION,
            'npm': NPM_VERSION, 'tarballs_verified': len(tarballs), 'installed_packages': len(installed)}
