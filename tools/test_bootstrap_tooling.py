"""Adversarial preloaded-capsule/toolchain/offline-install boundary regressions."""
import base64
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest import mock

import bootstrap_tooling as tooling


def encoded(value):
    return (json.dumps(value, sort_keys=True) + '\n').encode()


def archive_bytes(files, special=None):
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode='w') as tar:
        for name, content in files:
            entry = tarfile.TarInfo(name); entry.mode = 0o644; entry.size = len(content)
            if special:
                entry.type = special; entry.linkname = '../outside'; entry.size = 0
            tar.addfile(entry, io.BytesIO(content) if entry.isfile() else None)
    return gzip.compress(data.getvalue(), mtime=0)


class ToolingTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(); self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name); (self.root / 'tools').mkdir()
        (self.root / 'contracts/inputs').mkdir(parents=True)
        self.body = b'fixed synthetic package tarball'
        self.sha = hashlib.sha256(self.body).hexdigest()
        self.integrity = 'sha512-' + base64.b64encode(hashlib.sha512(self.body).digest()).decode()
        self.package = {'name': 'fixture-tools', 'version': '1.0.0', 'private': True, 'dependencies': {'fixture': '1.0.0'}}
        self.lock = {'name': 'fixture-tools', 'version': '1.0.0', 'lockfileVersion': 3, 'requires': True,
                     'packages': {'': self.package, 'node_modules/fixture': {'version': '1.0.0',
                     'resolved': 'https://registry.invalid/fixture/-/fixture-1.0.0.tgz', 'integrity': self.integrity}}}
        self.package_bytes = encoded(self.package); self.lock_bytes = encoded(self.lock)
        (self.root / 'tools/package.json').write_bytes(self.package_bytes)
        (self.root / 'tools/package-lock.json').write_bytes(self.lock_bytes)
        self.capsule = {'schema_version': 1, 'kind': 'exact_npm_tooling_tarballs',
            'lock_sha256': hashlib.sha256(self.lock_bytes).hexdigest(),
            'package_json_sha256': hashlib.sha256(self.package_bytes).hexdigest(),
            'license_index': {'path': 'licenses/index.json', 'sha256': hashlib.sha256(b'{}\n').hexdigest()},
            'packages': [{'lock_path': 'node_modules/fixture', 'version': '1.0.0',
                'resolved_url': self.lock['packages']['node_modules/fixture']['resolved'],
                'integrity': self.integrity, 'sha256': self.sha, 'size': len(self.body),
                'payload_path': 'tarballs/' + self.sha + '.tgz', 'notices': []}]}
        self.archive = self.root / 'capsule.tar.gz'
        self.write_capsule()

    def write_capsule(self):
        self.files = [('CAPSULE.json', encoded(self.capsule)), ('package.json', self.package_bytes),
                      ('package-lock.json', self.lock_bytes), ('licenses/index.json', b'{}\n'),
                      ('tarballs/' + self.sha + '.tgz', self.body)]
        data = archive_bytes(self.files); self.archive.write_bytes(data)
        record = {'schema_version': 1, 'owner': 'goshawks.io', 'package': 'scm-sdk-npm-tooling',
                  'version': 'lock-' + hashlib.sha256(self.lock_bytes).hexdigest()[:16] + '-' + hashlib.sha256(data).hexdigest()[:16],
                  'file': 'capsule.tar.gz', 'sha256': hashlib.sha256(data).hexdigest(), 'size': len(data),
                  'consumer': {'repository': 'goshawks.io/scm-sdk-rs', 'recipe': 'tools/bootstrap_reference.py'}}
        record['download_url'] = 'https://git.cdot.io/api/packages/goshawks.io/generic/scm-sdk-npm-tooling/' + record['version'] + '/capsule.tar.gz'
        (self.root / 'contracts/inputs/npm-tooling.json').write_bytes(encoded(record))

    def extracted(self):
        target = self.root / 'extracted'; target.mkdir()
        tooling.extract_capsule(self.archive.read_bytes(), target)
        return target

    def test_complete_known_input_verifies_all_bytes_and_lock(self):
        record = tooling.load_manifest(self.root)
        target = self.extracted()
        self.assertEqual(tooling.verified_bytes(self.archive, record), self.archive.read_bytes())
        self.assertEqual(len(tooling.verify_tree(target, self.root)), 1)

    def test_equal_size_outer_and_inner_corruption_rejected(self):
        record = tooling.load_manifest(self.root)
        value = bytearray(self.archive.read_bytes()); value[-1] ^= 1; self.archive.write_bytes(value)
        with self.assertRaises(tooling.InvalidTooling): tooling.verified_bytes(self.archive, record)
        self.write_capsule(); target = self.extracted()
        tarball = target / self.capsule['packages'][0]['payload_path']; tarball.write_bytes(b'x' * len(self.body))
        with self.assertRaises(tooling.InvalidTooling): tooling.verify_tree(target, self.root)

    def test_current_lock_change_and_unowned_files_rejected(self):
        target = self.extracted(); (self.root / 'tools/package-lock.json').write_bytes(self.lock_bytes + b' ')
        with self.assertRaises(tooling.InvalidTooling): tooling.verify_tree(target, self.root)
        (self.root / 'tools/package-lock.json').write_bytes(self.lock_bytes); (target / 'unexpected').write_bytes(b'data')
        with self.assertRaises(tooling.InvalidTooling): tooling.verify_tree(target, self.root)

    def test_missing_preload_or_symlink_never_fetches(self):
        record = tooling.load_manifest(self.root); self.archive.unlink()
        with mock.patch.object(tooling.subprocess, 'run') as command:
            with self.assertRaises(OSError): tooling.verified_bytes(self.archive, record)
            command.assert_not_called()
        self.write_capsule(); link = self.root / 'link'; link.symlink_to(self.archive)
        with self.assertRaises(tooling.InvalidTooling): tooling.verified_bytes(link, record)

    def test_hostile_paths_links_duplicates_rejected_before_writes(self):
        for name in ('../outside', '/outside', './file', 'nested\\outside', 'C:/outside', 'C:relative', 'nested/file:stream', '.git/config', '.env', 'node_modules/code'):
            target = self.root / 'target'; target.mkdir()
            with self.assertRaises(tooling.InvalidTooling): tooling.extract_capsule(archive_bytes([(name, b'x')]), target)
            self.assertEqual(list(target.iterdir()), []); target.rmdir()
        for kind in (tarfile.SYMTYPE, tarfile.LNKTYPE, tarfile.FIFOTYPE):
            target = self.root / 'target'; target.mkdir()
            with self.assertRaises(tooling.InvalidTooling): tooling.extract_capsule(archive_bytes([('unsafe', b'')], kind), target)
            self.assertEqual(list(target.iterdir()), []); target.rmdir()
        target = self.root / 'target'; target.mkdir()
        with self.assertRaises(tooling.InvalidTooling): tooling.extract_capsule(archive_bytes([('same', b'a'), ('same', b'b')]), target)
        self.assertEqual(list(target.iterdir()), [])

    @unittest.skipUnless(hasattr(os, 'mkfifo'), 'FIFO fixture requires POSIX')
    def test_fifo_preload_fails_without_waiting_for_writer(self):
        fifo = self.root / 'input-fifo'; os.mkfifo(fifo)
        probe = '''import sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import bootstrap_tooling as tooling
try:
    tooling.verified_bytes(Path(sys.argv[2]), {'size': 1, 'sha256': '0' * 64})
except (ValueError, OSError):
    sys.exit(0)
sys.exit(1)
'''
        result = subprocess.run([sys.executable, '-c', probe, str(Path(tooling.__file__).parent), str(fifo)],
                                timeout=3, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_wrong_npm_version_is_rejected_without_output_values(self):
        home = self.root / 'home'; home.mkdir(); cache = self.root / 'cache'; cache.mkdir()
        env = tooling.environment(home, cache)
        with mock.patch.object(tooling.shutil, 'which', side_effect=['/node', '/npm']):
            with mock.patch.object(tooling.subprocess, 'run', side_effect=[subprocess.CompletedProcess([], 0, 'v22.23.2\n'),
                                                                       subprocess.CompletedProcess([], 0, '9.0.0\n')]):
                with self.assertRaisesRegex(tooling.InvalidTooling, 'Pinned Node/npm version differs'):
                    tooling.toolchain(env)

    def test_environment_uses_distinct_empty_configs_and_drops_inherited_values(self):
        home = self.root / 'home'; home.mkdir(); cache = self.root / 'cache'; cache.mkdir()
        with mock.patch.dict(os.environ, {'UNRELATED_SYNTHETIC_VALUE': 'fixture'}): env = tooling.environment(home, cache)
        self.assertNotIn('UNRELATED_SYNTHETIC_VALUE', env)
        self.assertEqual(env['NPM_CONFIG_USERCONFIG'], os.devnull)
        self.assertNotEqual(env['NPM_CONFIG_GLOBALCONFIG'], os.devnull)
        self.assertEqual(Path(env['NPM_CONFIG_GLOBALCONFIG']).read_bytes(), b'')
        self.assertEqual(env['NPM_CONFIG_OFFLINE'], 'true'); self.assertEqual(env['NPM_CONFIG_IGNORE_SCRIPTS'], 'true')

    def test_project_config_and_destination_symlink_are_rejected(self):
        (self.root / 'tools/.npmrc').write_text('registry=https://registry.invalid\n')
        with self.assertRaises(tooling.InvalidTooling): tooling.install(self.root, self.archive)
        (self.root / 'tools/.npmrc').unlink(); outside = self.root / 'outside'; outside.mkdir()
        (self.root / 'tools/node_modules').symlink_to(outside, target_is_directory=True)
        with self.assertRaises(tooling.InvalidTooling): tooling.install(self.root, self.archive)
        self.assertEqual(list(outside.iterdir()), [])

    def test_failed_offline_install_retains_existing_modules_and_cleans_staging(self):
        old = self.root / 'tools/node_modules'; old.mkdir(); (old / 'sentinel').write_bytes(b'original')
        def command(argv, **kwargs):
            self.assertIn('--offline', argv); self.assertIn('--ignore-scripts', argv)
            if argv[1] == 'ci': raise subprocess.CalledProcessError(1, argv, stderr='ENOTCACHED')
            return subprocess.CompletedProcess(argv, 0)
        with mock.patch.object(tooling, 'toolchain', return_value='/npm'):
            with mock.patch.object(tooling.subprocess, 'run', side_effect=command):
                with self.assertRaises(subprocess.CalledProcessError): tooling.install(self.root, self.archive)
        self.assertEqual((old / 'sentinel').read_bytes(), b'original')
        self.assertFalse(list((self.root / 'tools').glob('.npm-stage-*')))

    def test_success_commits_only_proven_modules_with_fixed_offline_argv(self):
        def command(argv, **kwargs):
            self.assertIn('--offline', argv); self.assertIn('--ignore-scripts', argv)
            self.assertNotIn('registry.invalid', ' '.join(argv))
            if argv[1] == 'ci':
                modules = kwargs['cwd'] / 'node_modules'; modules.mkdir()
                (modules / '.package-lock.json').write_bytes(encoded({'packages': {'node_modules/fixture':
                    {'version': '1.0.0', 'integrity': self.integrity}}}))
            return subprocess.CompletedProcess(argv, 0)
        with mock.patch.object(tooling, 'toolchain', return_value='/npm'):
            with mock.patch.object(tooling.subprocess, 'run', side_effect=command): result = tooling.install(self.root, self.archive)
        self.assertEqual(result['status'], 'installed_offline')
        self.assertTrue((self.root / 'tools/node_modules/.package-lock.json').is_file())
        self.assertFalse(list((self.root / 'tools').glob('.npm-stage-*')))

    def test_failed_commit_rolls_back_existing_modules(self):
        old = self.root / 'tools/node_modules'; old.mkdir(); (old / 'sentinel').write_bytes(b'original')
        with tempfile.TemporaryDirectory(prefix='.npm-stage-', dir=self.root / 'tools') as temporary:
            prepared = Path(temporary) / 'node_modules'; prepared.mkdir()
            rename = Path.rename
            def fail_commit(path, destination):
                if path == prepared: raise OSError('synthetic commit failure')
                return rename(path, destination)
            with mock.patch.object(Path, 'rename', fail_commit):
                with self.assertRaises(OSError): tooling.commit_modules(prepared, old)
        self.assertEqual((old / 'sentinel').read_bytes(), b'original')
        self.assertFalse(list((self.root / 'tools').glob('.npm-recovery-*')))

    def test_failed_commit_and_rollback_preserve_recovery_outside_cleaned_stage(self):
        old = self.root / 'tools/node_modules'; old.mkdir(); (old / 'sentinel').write_bytes(b'original')
        with tempfile.TemporaryDirectory(prefix='.npm-stage-', dir=self.root / 'tools') as temporary:
            prepared = Path(temporary) / 'node_modules'; prepared.mkdir()
            rename = Path.rename
            def fail_twice(path, destination):
                if path == prepared or path.parent.name.startswith('.npm-recovery-'):
                    raise OSError('synthetic commit/rollback failure')
                return rename(path, destination)
            with mock.patch.object(Path, 'rename', fail_twice):
                with self.assertRaisesRegex(tooling.InvalidTooling, 'previous modules preserved'):
                    tooling.commit_modules(prepared, old)
        recovery = list((self.root / 'tools').glob('.npm-recovery-*'))
        self.assertEqual(len(recovery), 1)
        self.assertEqual((recovery[0] / 'node_modules/sentinel').read_bytes(), b'original')
        self.assertFalse(old.exists())
        self.assertFalse(list((self.root / 'tools').glob('.npm-stage-*')))

    def test_real_pinned_npm_empty_cache_fails_closed_offline(self):
        home = self.root / 'home'; home.mkdir(); cache = self.root / 'cache'; cache.mkdir()
        env = tooling.environment(home, cache)
        try: npm = tooling.toolchain(env)
        except tooling.InvalidTooling: self.skipTest('Exact Node/npm profile not available for runtime negative check')
        real_run = subprocess.run
        def captured(argv, **kwargs):
            return real_run(argv, **{**kwargs, 'capture_output': True, 'text': True})
        with mock.patch.object(tooling.subprocess, 'run', side_effect=captured):
            with self.assertRaises(subprocess.CalledProcessError) as failure: tooling.offline_ci(npm, self.root / 'tools', env)
        self.assertIn('ENOTCACHED', failure.exception.stderr)


if __name__ == '__main__': unittest.main()
