"""Focused ordinary-input/runtime/wrapper regressions; no Rust/private/live use."""
import gzip
import io
import json
import os
from pathlib import Path
import subprocess
import shutil
import signal
import sys
import tarfile
import tempfile
import time
import unittest
import zlib
from unittest import mock

import current_source as checks

ROOT = Path(__file__).resolve().parents[1]


def archive(files=(), links=(), dirs=(), extra=None):
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.PAX_FORMAT) as output:
        for path in dirs:
            member = tarfile.TarInfo(path)
            member.type = tarfile.DIRTYPE
            output.addfile(member)
        for path, data, executable in files:
            member = tarfile.TarInfo(path)
            member.size = len(data)
            member.mode = 0o755 if executable else 0o644
            if extra:
                extra(member)
            output.addfile(member, io.BytesIO(data))
        for path, target in links:
            member = tarfile.TarInfo(path)
            member.type = tarfile.SYMTYPE
            member.linkname = target
            output.addfile(member)
    return gzip.compress(raw.getvalue(), mtime=0)


class CurrentSourceTests(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory(prefix="sdk-source-fixture-")
        self.addCleanup(self.scratch.cleanup)
        self.root = Path(self.scratch.name).resolve()
        node = shutil.which("node")
        self.assertIsNotNone(node, "Use the exact project Node runtime for wrapper fixtures")
        self.env = checks.clean_environment(self.root, node)

    def test_clean_environment_excludes_ambient_credentials_and_runtime_injection(self):
        with mock.patch.dict(os.environ, {"PANW_TEST_SECRET": "synthetic-not-forwarded", "NODE_OPTIONS": "injected",
                                         "PYTHONPATH": "untrusted", "NPM_TOKEN": "synthetic-not-forwarded"}):
            env = checks.clean_environment(self.root, "/approved/node/bin/node")
        self.assertEqual(env["PATH"], "/approved/node/bin:/usr/bin:/bin")
        self.assertEqual(env["HOME"], str(self.root))
        self.assertEqual(env["UV_OFFLINE"], "1")
        self.assertFalse(any(k in env for k in ("PANW_TEST_SECRET", "NPM_TOKEN", "NODE_OPTIONS", "PYTHONPATH", "GITHUB_TOKEN")))

    def test_node_entrypoint_environment_uses_only_declared_public_fields(self):
        program = """const c=require(process.argv[1]);const e=c.environment('/empty/home','/approved/bin/node');
if(JSON.stringify(Object.keys(e).sort())!==JSON.stringify(['HOME','LANG','PATH','PYTHONDONTWRITEBYTECODE','PYTHONNOUSERSITE','SCM_SDK_PROJECT_NODE','TMPDIR'].sort()))throw Error('fields');
if(e.PATH!=='/approved/bin:/usr/bin:/bin'||e.SCM_SDK_PROJECT_NODE!=='/approved/bin/node')throw Error('path');"""
        result = subprocess.run(["node", "-e", program, str(ROOT / "tools/check-source.cjs")],
                                capture_output=True, env=self.env, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, b"")

    def test_node_entrypoint_refuses_inherited_runtime_options_before_child_work(self):
        env = {**self.env, "NODE_OPTIONS": "--trace-warnings"}
        result = subprocess.run(["node", str(ROOT / "tools/check-source.cjs")],
                                capture_output=True, env=env, timeout=10)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout, b"")
        self.assertEqual(result.stderr, b"SDK current source checks refused.\n")

    def test_exact_manifest_catalogue_includes_four_inputs_without_network(self):
        result = checks.manifests(ROOT)
        self.assertEqual(len(result), 4)
        self.assertEqual(result["python-linux-amd64.json"]["sha256"],
                         "da5357f47b1d9c8d4c439004d463d893ef688a44c27438a62b47073d26d1377e")
        self.assertEqual(result["uv-linux-amd64.json"]["sha256"],
                         "aa5138b9f0f3f7b9faf84d911fb0b41206aeb5a63717995f412e74f8189cd699")

    def test_changed_manifest_metadata_is_refused_before_any_payload(self):
        source = self.root / "contracts/inputs"
        source.mkdir(parents=True)
        for path in (ROOT / "contracts/inputs").glob("*.json"):
            (source / path.name).write_bytes(path.read_bytes())
        data = json.loads((source / "typescript-reference.json").read_text())
        data["version"] = "unreviewed"
        (source / "typescript-reference.json").write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, "unapproved_manifest"):
            checks.manifests(self.root)

    def test_missing_input_refused_without_fallback(self):
        with self.assertRaises(OSError):
            checks.approved_inputs(ROOT, self.root)
        self.assertEqual(list(self.root.iterdir()), [])

    def test_corrupt_first_input_refused_before_other_inputs(self):
        manifest = checks.manifests(ROOT)["typescript-reference.json"]
        folder = self.root / manifest["package"]
        folder.mkdir()
        (folder / manifest["file"]).write_bytes(b"wrong bytes")
        with self.assertRaisesRegex(ValueError, "input_checksum"):
            checks.approved_inputs(ROOT, self.root)

    def test_regular_reader_rejects_symlinks_and_fifo_without_waiting(self):
        original = self.root / "original"
        original.write_bytes(b"public")
        link = self.root / "link"
        link.symlink_to(original)
        with self.assertRaisesRegex(ValueError, "symlink_input"):
            checks.regular(link)
        fifo = self.root / "fifo"
        os.mkfifo(fifo)
        with self.assertRaisesRegex(ValueError, "input_type_or_size"):
            checks.regular(fifo)

    def test_regular_reader_refuses_size_overflow(self):
        path = self.root / "public"
        path.write_bytes(b"too large")
        with self.assertRaisesRegex(ValueError, "input_type_or_size"):
            checks.regular(path, 2)

    def test_tar_preserves_file_bytes_execute_mode_and_confined_symlink(self):
        data = archive(files=[("python/bin/python3.14", b"synthetic ELF", True),
                              ("python/lib/stdlib.txt", b"source\0\xff", False)],
                       links=[("python/bin/python3", "python3.14")])
        target = self.root / "runtime"
        checks.extract_checked(data, target, "python")
        self.assertEqual((target / "bin/python3.14").read_bytes(), b"synthetic ELF")
        self.assertEqual((target / "lib/stdlib.txt").read_bytes(), b"source\0\xff")
        self.assertTrue((target / "bin/python3").is_symlink())
        self.assertEqual((target / "bin/python3").read_bytes(), b"synthetic ELF")
        self.assertEqual((target / "bin/python3.14").stat().st_mode & 0o777, 0o555)
        self.assertEqual((target / "lib/stdlib.txt").stat().st_mode & 0o777, 0o444)

    def test_tar_rejects_noncanonical_and_git_paths(self):
        for path in ("/absolute", "../outside", "python/a/../b", "python//file", "python\\file", ".git/config", "python/a\x01b"):
            with self.subTest(path=path), self.assertRaises(ValueError):
                checks.checked_tar(archive(files=[(path, b"public", False)]))

    def test_case_distinct_upstream_paths_are_preserved_without_renaming(self):
        data = archive(files=[("python/share/Eterm", b"upper", False),
                              ("python/share/eterm", b"lower", False)])
        files, _links, _dirs = checks.checked_tar(data)
        self.assertEqual(set(files), {"python/share/Eterm", "python/share/eterm"})
        probe = self.root / "CaseProbe"
        probe.touch()
        target = self.root / "runtime"
        if (self.root / "caseprobe").exists():
            with self.assertRaises(FileExistsError):
                checks.extract_checked(data, target, "python")
            self.assertEqual(set(files), {"python/share/Eterm", "python/share/eterm"})
        else:
            checks.extract_checked(data, target, "python")
            self.assertEqual((target / "share/Eterm").read_bytes(), b"upper")
            self.assertEqual((target / "share/eterm").read_bytes(), b"lower")

    def test_tar_rejects_links_outside_root_missing_targets_cycles_and_descendants(self):
        cases = [([( "python/bin/python", "../../../outside")], []),
                 ([("python/bin/python", "/outside")], []),
                 ([("python/bin/python", "missing")], []),
                 ([("python/a", "b"), ("python/b", "a")], []),
                 ([("python/link", "actual")], [("python/actual", b"data", False), ("python/link/child", b"x", False)])]
        for links, files in cases:
            with self.subTest(links=links), self.assertRaises(ValueError):
                checks.checked_tar(archive(files=files, links=links))

    def test_tar_rejects_duplicate_special_hardlink_and_file_parent_members(self):
        for data in [archive(files=[("a", b"1", False), ("a", b"2", False)]),
                     archive(files=[("a", b"1", False), ("a/b", b"2", False)]),
                     archive(files=[("a", b"", False)], extra=lambda m: setattr(m, "type", tarfile.FIFOTYPE)),
                     archive(files=[("a", b"", False)], extra=lambda m: setattr(m, "type", tarfile.LNKTYPE))]:
            with self.subTest(size=len(data)), self.assertRaises(ValueError):
                checks.checked_tar(data)

    def test_tar_rejects_concatenation_truncation_and_hidden_trailers(self):
        data = archive(files=[("file", b"public", False)])
        for corrupt in (data + data, data + b"trailing", data[:-4], gzip.decompress(data)[:1000]):
            with self.subTest(size=len(corrupt)), self.assertRaises((ValueError, zlib.error)):
                checks.checked_tar(corrupt)

    def test_tar_does_not_overwrite_existing_runtime_or_accept_wrong_root(self):
        target = self.root / "runtime"
        target.mkdir()
        sentinel = target / "owner"
        sentinel.write_bytes(b"unchanged")
        data = archive(files=[("python/bin/python3.14", b"public", True)])
        with self.assertRaisesRegex(ValueError, "existing_runtime"):
            checks.extract_checked(data, target, "python")
        self.assertEqual(sentinel.read_bytes(), b"unchanged")
        with self.assertRaisesRegex(ValueError, "archive_root"):
            checks.extract_checked(data, self.root / "different", "uv")
        self.assertFalse((self.root / "different").exists())

    def test_child_receives_empty_stdin_and_declared_environment(self):
        command = [sys.executable, "-I", "-S", "-B", "-c",
                   "import os,sys,json;print(json.dumps({'secret':os.getenv('PANW_TEST_SECRET'),'stdin':sys.stdin.read()}))"]
        output = checks.run_child(command, self.root, self.env, timeout=5)
        self.assertEqual(json.loads(output), {"secret": None, "stdin": ""})

    def test_failed_child_keeps_bounded_original_output_and_exit(self):
        with self.assertRaises(checks.CheckFailure) as failed:
            checks.run_child([sys.executable, "-I", "-S", "-B", "-c", "print('ORIGINAL FAILURE');raise SystemExit(7)"],
                             self.root, self.env)
        self.assertEqual(failed.exception.exit_code, 7)
        self.assertEqual(failed.exception.output, b"ORIGINAL FAILURE\n")
        self.assertIsNone(checks.ACTIVE)

    def test_timeout_keeps_partial_output_and_kills_descendant_process(self):
        marker = self.root / "late-child"
        script = "import os,time;print('START',flush=True);p=os.fork();time.sleep(.6);open('late-child','w').write('late')"
        with self.assertRaises(checks.CheckFailure) as failed:
            checks.run_child([sys.executable, "-I", "-S", "-B", "-c", script], self.root, self.env, timeout=.15)
        self.assertIn(b"START", failed.exception.output)
        self.assertEqual(failed.exception.code, "source_check_timeout")
        time.sleep(.65)
        self.assertFalse(marker.exists())
        self.assertIsNone(checks.ACTIVE)

    def test_timeout_after_child_closes_output_still_preserves_partial_result(self):
        script = "import os,time;os.write(1,b'START\\n');os.close(1);os.close(2);time.sleep(2)"
        with self.assertRaises(checks.CheckFailure) as failed:
            checks.run_child([sys.executable, "-I", "-S", "-B", "-c", script], self.root, self.env, timeout=.1)
        self.assertEqual(failed.exception.code, "source_check_timeout")
        self.assertEqual(failed.exception.output, b"START\n")

    def test_cancellation_immediately_after_spawn_reaps_child_and_closes_pipe(self):
        processes = []
        original_popen = subprocess.Popen
        original_handlers = {sig: signal.getsignal(sig) for sig in (signal.SIGTERM, signal.SIGINT)}

        def raising_caller_handler(_signal, _frame):
            raise ValueError("source_check_cancelled")

        def spawn_then_cancel(*args, **kwargs):
            process = original_popen(*args, **kwargs)
            processes.append(process)
            signal.raise_signal(signal.SIGTERM)
            return process

        for sig in original_handlers:
            signal.signal(sig, raising_caller_handler)
        try:
            with mock.patch.object(checks.subprocess, "Popen", side_effect=spawn_then_cancel):
                with self.assertRaisesRegex(ValueError, "source_check_cancelled"):
                    checks.run_child([sys.executable, "-I", "-S", "-B", "-c", "import time;time.sleep(10)"],
                                     self.root, self.env, timeout=2)
            process = processes[0]
            pipe_closed = process.stdout.closed
            reaped = process.returncode is not None
            handlers_restored = all(signal.getsignal(sig) is raising_caller_handler for sig in original_handlers)
        finally:
            # The negative control against generation3 deliberately leaks this
            # known sleeping child. The fixture owns its cleanup on either verdict.
            for process in processes:
                if process.returncode is None:
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    process.wait(timeout=3)
                process.stdout.close()
            for sig, handler in original_handlers.items():
                signal.signal(sig, handler)
        self.assertTrue(pipe_closed, "cancelled spawn left the owned stdout pipe open")
        self.assertTrue(reaped, "cancelled spawn left the owned child unreaped")
        self.assertTrue(handlers_restored)
        self.assertIsNone(checks.ACTIVE)

    def test_timeout_after_leader_exit_stops_descendant_holding_stdout(self):
        marker = self.root / "late-orphan"
        pid_file = self.root / "descendant-pid"
        script = ("import os,time;pid=os.fork();"
                  "open('descendant-pid','w').write(str(pid)) if pid else None;"
                  "os._exit(0) if pid else None;"
                  "print('DESCENDANT',flush=True);time.sleep(.6);"
                  "open('late-orphan','w').write('late');time.sleep(5)")
        try:
            with self.assertRaises(checks.CheckFailure) as failed:
                checks.run_child([sys.executable, "-I", "-S", "-B", "-c", script],
                                 self.root, self.env, timeout=.15)
            self.assertEqual(failed.exception.code, "source_check_timeout")
            self.assertIn(b"DESCENDANT", failed.exception.output)
            time.sleep(.65)
            self.assertFalse(marker.exists(), "descendant ran after the source check refused")
            self.assertIsNone(checks.ACTIVE)
        finally:
            # No unrelated process/group signalling: this fixture descendant
            # remains sleeping after its marker and its original group is read
            # from the live PID before killing that group on a negative control.
            if marker.exists() and pid_file.exists():
                pid = int(pid_file.read_text())
                try:
                    group = os.getpgid(pid)
                    os.killpg(group, signal.SIGKILL)
                except ProcessLookupError:
                    pass

    def test_cancellation_during_output_preserves_partial_bytes_and_restores_handlers(self):
        original_read = os.read
        original_handlers = {sig: signal.getsignal(sig) for sig in (signal.SIGTERM, signal.SIGINT)}
        delivered = False

        def read_then_cancel(*args, **kwargs):
            nonlocal delivered
            block = original_read(*args, **kwargs)
            if block == b"READY\n" and not delivered:
                delivered = True
                signal.raise_signal(signal.SIGINT)
            return block

        with mock.patch.object(checks.os, "read", side_effect=read_then_cancel):
            with self.assertRaises(checks.CheckFailure) as failed:
                checks.run_child([sys.executable, "-I", "-S", "-B", "-c",
                                  "import time;print('READY',flush=True);time.sleep(10)"],
                                 self.root, self.env, timeout=2)
        self.assertTrue(delivered)
        self.assertEqual(failed.exception.code, "source_check_cancelled")
        self.assertEqual(failed.exception.output, b"READY\n")
        self.assertEqual({sig: signal.getsignal(sig) for sig in original_handlers}, original_handlers)
        self.assertIsNone(checks.ACTIVE)

    def test_cancellation_after_output_eof_interrupts_final_child_lifetime(self):
        original_waitid = os.waitid
        delivered = False

        def observe_then_cancel(*args, **kwargs):
            nonlocal delivered
            result = original_waitid(*args, **kwargs)
            if result is None and not delivered:
                delivered = True
                signal.raise_signal(signal.SIGTERM)
            return result

        started = time.monotonic()
        with mock.patch.object(checks.os, "waitid", side_effect=observe_then_cancel):
            with self.assertRaises(checks.CheckFailure) as failed:
                checks.run_child([sys.executable, "-I", "-S", "-B", "-c",
                                  "import os,time;os.close(1);os.close(2);time.sleep(10)"],
                                 self.root, self.env, timeout=2)
        self.assertTrue(delivered)
        self.assertEqual(failed.exception.code, "source_check_cancelled")
        self.assertLess(time.monotonic() - started, 1)
        self.assertIsNone(checks.ACTIVE)

    def test_selector_setup_failure_reaps_actual_child_and_closes_pipe(self):
        processes = []
        original_popen = subprocess.Popen

        def capture_child(*args, **kwargs):
            process = original_popen(*args, **kwargs)
            processes.append(process)
            return process

        with mock.patch.object(checks.subprocess, "Popen", side_effect=capture_child):
            with mock.patch.object(checks.selectors, "DefaultSelector", side_effect=OSError("synthetic selector failure")):
                with self.assertRaisesRegex(OSError, "synthetic selector failure"):
                    checks.run_child([sys.executable, "-I", "-S", "-B", "-c", "import time;time.sleep(10)"],
                                     self.root, self.env, timeout=2)
        self.assertIsNotNone(processes[0].returncode)
        self.assertTrue(processes[0].stdout.closed)
        self.assertIsNone(checks.ACTIVE)

    def test_cancellation_during_final_reap_still_refuses_after_cleanup(self):
        processes = []
        original_popen = subprocess.Popen

        def cancel_during_reap(*args, **kwargs):
            process = original_popen(*args, **kwargs)
            processes.append(process)
            original_wait = process.wait

            def wait_then_cancel(*wait_args, **wait_kwargs):
                result = original_wait(*wait_args, **wait_kwargs)
                signal.raise_signal(signal.SIGTERM)
                signal.raise_signal(signal.SIGINT)
                return result

            process.wait = wait_then_cancel
            return process

        with mock.patch.object(checks.subprocess, "Popen", side_effect=cancel_during_reap):
            with self.assertRaises(checks.CheckFailure) as failed:
                checks.run_child([sys.executable, "-I", "-S", "-B", "-c", "import time;time.sleep(10)"],
                                 self.root, self.env, timeout=.05)
        self.assertEqual(failed.exception.code, "source_check_cancelled")
        self.assertIsNotNone(processes[0].returncode)
        self.assertTrue(processes[0].stdout.closed)
        self.assertIsNone(checks.ACTIVE)

    def test_nondefault_child_reaper_is_refused_before_spawn(self):
        original = signal.getsignal(signal.SIGCHLD)
        try:
            signal.signal(signal.SIGCHLD, signal.SIG_IGN)
            with mock.patch.object(checks.subprocess, "Popen") as spawn:
                with self.assertRaisesRegex(ValueError, "unsupported_child_reaping"):
                    checks.run_child([sys.executable, "-c", "pass"], self.root, self.env)
            spawn.assert_not_called()
        finally:
            signal.signal(signal.SIGCHLD, original)

    def test_denied_group_signal_has_bounded_unconfirmed_cleanup_with_original_output(self):
        processes = []
        original_popen = subprocess.Popen

        def capture_and_guard_wait(*args, **kwargs):
            process = original_popen(*args, **kwargs)
            processes.append(process)
            original_wait = process.wait

            def bounded_wait(*wait_args, **wait_kwargs):
                timeout = wait_kwargs.get("timeout", wait_args[0] if wait_args else None)
                self.assertIsNotNone(timeout, "cleanup attempted an unbounded wait after signal denial")
                self.assertGreater(timeout, 0)
                self.assertLessEqual(timeout, 2)
                return original_wait(*wait_args, **wait_kwargs)

            process.wait = bounded_wait
            return process

        started = time.monotonic()
        try:
            with mock.patch.object(checks.subprocess, "Popen", side_effect=capture_and_guard_wait):
                with mock.patch.object(checks.os, "killpg", side_effect=PermissionError("synthetic denied group signal")):
                    with self.assertRaises(checks.CheckFailure) as failed:
                        checks.run_child([sys.executable, "-I", "-S", "-B", "-c",
                                          "import time;print('DENIED CLEANUP',flush=True);time.sleep(10)"],
                                         self.root, self.env, timeout=.1)
            self.assertLess(time.monotonic() - started, 3)
            self.assertEqual(failed.exception.code, "source_check_cleanup_unconfirmed")
            self.assertEqual(failed.exception.output, b"DENIED CLEANUP\n")
            self.assertEqual(failed.exception.cleanup_status, "unconfirmed")
            self.assertIsNone(failed.exception.exit_code)
            self.assertTrue(processes[0].stdout.closed)
            self.assertIsNone(processes[0].returncode, "denied signal fixture should still be live/unreaped")
            self.assertIsNone(checks.ACTIVE)
        finally:
            # The helper must explicitly refuse an unknown cleanup result. This
            # fixture, which denied its signal, owns the actual child cleanup.
            for process in processes:
                if process.returncode is None:
                    try:
                        os.killpg(process.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    subprocess.Popen.wait(process, timeout=3)
                process.stdout.close()

    def test_final_reap_cancellation_keeps_existing_partial_output_and_known_exit(self):
        original_popen = subprocess.Popen
        processes = []

        def cancel_after_actual_reap(*args, **kwargs):
            process = original_popen(*args, **kwargs)
            processes.append(process)
            original_wait = process.wait

            def wait_then_cancel(*wait_args, **wait_kwargs):
                result = original_wait(*wait_args, **wait_kwargs)
                signal.raise_signal(signal.SIGTERM)
                return result

            process.wait = wait_then_cancel
            return process

        with mock.patch.object(checks.subprocess, "Popen", side_effect=cancel_after_actual_reap):
            with self.assertRaises(checks.CheckFailure) as failed:
                checks.run_child([sys.executable, "-I", "-S", "-B", "-c",
                                  "print('ORIGINAL CHILD FAILURE',flush=True);raise SystemExit(7)"],
                                 self.root, self.env, timeout=2)
        self.assertEqual(failed.exception.code, "source_check_cancelled")
        self.assertEqual(failed.exception.output, b"ORIGINAL CHILD FAILURE\n")
        self.assertEqual(failed.exception.exit_code, 7)
        self.assertEqual(processes[0].returncode, 7)
        self.assertTrue(processes[0].stdout.closed)
        self.assertIsNone(checks.ACTIVE)

    def test_final_reap_cancellation_keeps_existing_timeout_partial_output(self):
        original_popen = subprocess.Popen
        processes = []

        def cancel_after_actual_reap(*args, **kwargs):
            process = original_popen(*args, **kwargs)
            processes.append(process)
            original_wait = process.wait

            def wait_then_cancel(*wait_args, **wait_kwargs):
                result = original_wait(*wait_args, **wait_kwargs)
                signal.raise_signal(signal.SIGINT)
                return result

            process.wait = wait_then_cancel
            return process

        with mock.patch.object(checks.subprocess, "Popen", side_effect=cancel_after_actual_reap):
            with self.assertRaises(checks.CheckFailure) as failed:
                checks.run_child([sys.executable, "-I", "-S", "-B", "-c",
                                  "import time;print('ORIGINAL TIMEOUT',flush=True);time.sleep(10)"],
                                 self.root, self.env, timeout=.1)
        self.assertEqual(failed.exception.code, "source_check_cancelled")
        self.assertEqual(failed.exception.output, b"ORIGINAL TIMEOUT\n")
        self.assertIsNotNone(processes[0].returncode)
        self.assertTrue(processes[0].stdout.closed)
        self.assertIsNone(checks.ACTIVE)

    def test_final_reap_cancellation_keeps_completed_output_and_exit(self):
        original_popen = subprocess.Popen

        def cancel_after_actual_reap(*args, **kwargs):
            process = original_popen(*args, **kwargs)
            original_wait = process.wait

            def wait_then_cancel(*wait_args, **wait_kwargs):
                result = original_wait(*wait_args, **wait_kwargs)
                signal.raise_signal(signal.SIGTERM)
                return result

            process.wait = wait_then_cancel
            return process

        with mock.patch.object(checks.subprocess, "Popen", side_effect=cancel_after_actual_reap):
            with self.assertRaises(checks.CheckFailure) as failed:
                checks.run_child([sys.executable, "-I", "-S", "-B", "-c", "print('COMPLETED OUTPUT',flush=True)"],
                                 self.root, self.env, timeout=2)
        self.assertEqual(failed.exception.code, "source_check_cancelled")
        self.assertEqual(failed.exception.output, b"COMPLETED OUTPUT\n")
        self.assertEqual(failed.exception.exit_code, 0)
        self.assertIsNone(checks.ACTIVE)

    def test_child_output_is_bounded(self):
        with self.assertRaises(checks.CheckFailure) as failed:
            checks.run_child([sys.executable, "-I", "-S", "-B", "-c", "import sys;sys.stdout.write('x'*5000000)"],
                             self.root, self.env)
        self.assertEqual(failed.exception.code, "source_check_output_limit")
        self.assertEqual(len(failed.exception.output), checks.MAX_OUTPUT)

    def test_static_mode_reports_narrow_consistency_and_no_fleet_private_or_package_admission(self):
        result = subprocess.run([sys.executable, "-I", "-S", "-B", str(ROOT / "tools/current_source.py"), "--static"],
                                capture_output=True, env=self.env, timeout=30)
        self.assertEqual(result.returncode, 0, result.stdout)
        event = json.loads(result.stdout)
        self.assertEqual(event["status"], "static_source_consistency_passed")
        # The December 2026 specification adoption changed Rust inputs, so the
        # original 48 Rust results stay recorded but are no longer reusable.
        details = event["details"]
        self.assertEqual(details["rust_original_results_retained"], 48)
        self.assertIs(details["rust_original_results_reusable"], False)
        self.assertGreater(details["rust_inputs_changed"], 0)
        self.assertGreater(details["rust_inputs_added"], 0)
        self.assertEqual(details["rust_inputs_removed"], 0)
        self.assertEqual(details["rust_readset_files"], 181 + details["rust_inputs_added"])
        self.assertEqual(event["private_admission"], "not_performed")
        self.assertEqual(event["package_acceptance"], "not_performed")
        self.assertEqual(event["fleet_admission"], "external_operator_gate")
        self.assertFalse(event["new_Rust_or_native_execution"])

    def test_changed_library_or_workspace_invalidates_reuse_without_running_rust(self):
        copy_root = self.root / "source"
        shutil.copytree(ROOT, copy_root, ignore=shutil.ignore_patterns('.git', '.local', '.fleet', 'node_modules', '__pycache__', 'target'))
        for relative in ("crates/scm-sdk/src/lib.rs", "Cargo.toml"):
            path = copy_root / relative
            original = path.read_bytes()
            path.write_bytes(original + b"\n# synthetic changed migration input\n")
            result = subprocess.run([sys.executable, "-I", "-S", "-B", str(copy_root / "tools/current_source.py"), "--static"],
                                    capture_output=True, env=self.env, timeout=30)
            with self.subTest(path=relative):
                self.assertEqual(result.returncode, 2)
                self.assertEqual(json.loads(result.stdout)["status"], "current_source_checks_refused")
            path.write_bytes(original)
        self.assertFalse((copy_root / "target").exists())
        self.assertFalse((copy_root / ".local").exists())

    def test_readset_document_cannot_claim_reuse_or_drift_from_its_pin(self):
        copy_root = self.root / "readset"
        shutil.copytree(ROOT, copy_root, ignore=shutil.ignore_patterns('.git', '.local', '.fleet', 'node_modules', '__pycache__', 'target'))
        readset = copy_root / "docs/current-source-readset.json"
        original = readset.read_bytes()

        def refused():
            result = subprocess.run([sys.executable, "-I", "-S", "-B", str(copy_root / "tools/current_source.py"), "--static"],
                                    capture_output=True, env=self.env, timeout=30)
            return result.returncode == 2 and json.loads(result.stdout)["status"] == "current_source_checks_refused"
        document = json.loads(original)
        document["rust_evidence_reuse"]["status"] = "retained_unchanged_inputs"
        readset.write_bytes(json.dumps(document).encode())
        self.assertTrue(refused(), "an edited readset must not pass its pin")
        # Even a re-pinned document cannot assert reuse the two readsets contradict.
        tool = copy_root / "tools/current_source.py"
        source = tool.read_text()
        import hashlib
        digest = hashlib.sha256((json.dumps(document, sort_keys=True, separators=(",", ":")) + "\n").encode()).hexdigest()
        tool.write_text(source.replace(checks.CURRENT_READSET_SHA, digest))
        self.assertTrue(refused(), "reuse status is recomputed, never trusted")
        tool.write_text(source)
        readset.write_bytes(original)
        # A file added under a protected tree is refused as well.
        (copy_root / "crates/scm-sdk/src/unreviewed.rs").write_text("// unreviewed\n")
        self.assertTrue(refused())

    def test_unknown_cli_option_refuses(self):
        result = subprocess.run([sys.executable, "-I", "-S", "-B", str(ROOT / "tools/current_source.py"), "--network-fallback"],
                                capture_output=True, env=self.env, timeout=10)
        self.assertNotEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()
