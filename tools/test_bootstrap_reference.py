"""Focused hostile-input and cache regressions for the preloaded input boundary."""
import gzip
import hashlib
import importlib.util
import io
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest import mock

SPEC = importlib.util.spec_from_file_location('bootstrap_reference', Path(__file__).with_name('bootstrap_reference.py'))
bootstrap = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bootstrap)


def payload(entries):
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode='w') as archive:
        for name, data, kind in entries:
            member = tarfile.TarInfo(name)
            member.type = kind
            member.mode = 0o644
            member.size = len(data) if kind == tarfile.REGTYPE else 0
            if kind in (tarfile.SYMTYPE, tarfile.LNKTYPE):
                member.linkname = '../outside'
            archive.addfile(member, io.BytesIO(data) if member.isfile() else None)
    return gzip.compress(raw.getvalue(), mtime=0)


class BootstrapTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.archive = self.root / 'source.tar.gz'
        self.destination = self.root / 'local/typescript'

    def prepare(self, entries=None):
        data = payload(entries or [('package.json', b'{"version":"fixture"}', tarfile.REGTYPE),
                                   ('scripts/openapi/check.ts', b'original', tarfile.REGTYPE)])
        self.archive.write_bytes(data)
        return {'size': len(data), 'sha256': hashlib.sha256(data).hexdigest()}

    def test_exact_restore_verifies_before_install_and_never_fetches(self):
        record = self.prepare()
        observed = []
        def verify(staged):
            self.assertFalse(self.destination.exists())
            self.assertEqual((staged / 'scripts/openapi/check.ts').read_bytes(), b'original')
            observed.append(True)
        with mock.patch.object(bootstrap.subprocess, 'run') as external:
            bootstrap.restore(self.archive, self.destination, record, verify)
            external.assert_not_called()
        self.assertTrue(observed)
        self.assertEqual((self.destination / 'package.json').read_bytes(), b'{"version":"fixture"}')

    def test_corrupt_archive_fails_even_with_existing_verified_cache(self):
        record = self.prepare()
        bootstrap.restore(self.archive, self.destination, record, lambda _: None)
        data = bytearray(self.archive.read_bytes()); data[-1] ^= 1
        self.archive.write_bytes(data)
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(self.archive, self.destination, record, lambda _: self.fail('corrupt input reached verifier'))

    def test_missing_and_wrong_size_input_fail_without_fallback(self):
        record = self.prepare()
        self.archive.unlink()
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(self.archive, self.destination, record, lambda _: None)
        self.archive.write_bytes(b'wrong')
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(self.archive, self.destination, record, lambda _: None)
        self.assertFalse(self.destination.exists())

    def test_preloaded_symlink_is_rejected(self):
        record = self.prepare()
        linked = self.root / 'link'; linked.symlink_to(self.archive)
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(linked, self.destination, record, lambda _: None)

    def test_path_traversal_metadata_and_duplicate_paths_fail(self):
        for name in ('../outside', '/absolute', 'nested/../outside', 'nested\\outside', 'C:/outside', 'C:relative', 'nested/file:stream', '.git/config', '.env', 'node_modules/code', './file'):
            with self.subTest(path=name):
                record = self.prepare([(name, b'unsafe', tarfile.REGTYPE)])
                with self.assertRaises(bootstrap.InvalidInput):
                    bootstrap.restore(self.archive, self.destination, record, lambda _: None)
                self.assertFalse(self.destination.exists())
        record = self.prepare([('same', b'first', tarfile.REGTYPE), ('same', b'second', tarfile.REGTYPE)])
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(self.archive, self.destination, record, lambda _: None)

    def test_links_and_special_files_fail(self):
        for kind in (tarfile.SYMTYPE, tarfile.LNKTYPE, tarfile.FIFOTYPE):
            with self.subTest(kind=kind):
                record = self.prepare([('unsafe', b'', kind)])
                with self.assertRaises(bootstrap.InvalidInput):
                    bootstrap.restore(self.archive, self.destination, record, lambda _: None)
                self.assertFalse(self.destination.exists())

    @unittest.skipUnless(hasattr(os, 'mkfifo'), 'FIFO fixture requires POSIX')
    def test_fifo_preload_fails_without_waiting_for_writer(self):
        fifo = self.root / 'input-fifo'; os.mkfifo(fifo)
        probe = '''import sys
from pathlib import Path
sys.path.insert(0, sys.argv[1])
import bootstrap_reference as bootstrap
try:
    bootstrap.verified_payload(Path(sys.argv[2]), {'size': 1, 'sha256': '0' * 64})
except (ValueError, OSError):
    sys.exit(0)
sys.exit(1)
'''
        result = subprocess.run([sys.executable, '-c', probe, str(Path(bootstrap.__file__).parent), str(fifo)],
                                timeout=3, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_failed_contract_proof_never_installs_partial_source(self):
        record = self.prepare()
        def reject(_):
            raise bootstrap.InvalidInput('synthetic proof failure')
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(self.archive, self.destination, record, reject)
        self.assertFalse(self.destination.exists())
        self.assertEqual(list(self.destination.parent.iterdir()), [])

    def test_cached_extra_or_changed_script_fails_without_overwrite(self):
        record = self.prepare()
        bootstrap.restore(self.archive, self.destination, record, lambda _: None)
        script = self.destination / 'scripts/openapi/check.ts'
        script.write_bytes(b'modified')
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(self.archive, self.destination, record, lambda _: None)
        self.assertEqual(script.read_bytes(), b'modified')
        script.write_bytes(b'original')
        extra = self.destination / 'scripts/openapi/additional.ts'; extra.write_bytes(b'addition')
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(self.archive, self.destination, record, lambda _: None)

    def test_identical_cache_is_accepted_but_symlink_destination_is_not(self):
        record = self.prepare()
        bootstrap.restore(self.archive, self.destination, record, lambda _: None)
        bootstrap.restore(self.archive, self.destination, record, lambda _: None)
        linked = self.root / 'other'; linked.symlink_to(self.destination, target_is_directory=True)
        with self.assertRaises(bootstrap.InvalidInput):
            bootstrap.restore(self.archive, linked, record, lambda _: None)

    def test_unpacked_size_bound_is_enforced(self):
        record = self.prepare()
        with mock.patch.object(bootstrap, 'MAX_UNPACKED_BYTES', 4):
            with self.assertRaises(bootstrap.InvalidInput):
                bootstrap.restore(self.archive, self.destination, record, lambda _: None)
        self.assertFalse(self.destination.exists())


if __name__ == '__main__':
    unittest.main()
