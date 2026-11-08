'use strict';

// Ordinary source checks only. The supervised operator separately admits the
// execution profile; this entrypoint grants no credential or publishing access.
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');

function environment(home, node) {
  return {
    PATH: `${path.dirname(node)}:/usr/bin:/bin`,
    HOME: home,
    TMPDIR: home,
    LANG: 'C.UTF-8',
    PYTHONNOUSERSITE: '1',
    PYTHONDONTWRITEBYTECODE: '1',
    SCM_SDK_PROJECT_NODE: node,
  };
}

async function run() {
  if (process.platform !== 'linux' || process.arch !== 'x64'
      || process.version !== 'v22.23.2' || process.env.NODE_OPTIONS
      || process.execPath !== '/opt/goshawks/node-project/bin/node') {
    throw new Error('unqualified ordinary source runtime');
  }
  const root = path.resolve(__dirname, '..');
  const home = fs.mkdtempSync(path.join(os.tmpdir(), 'scm-sdk-source-home-'));
  let child;
  let timer;
  let force;
  let stopped = false;
  const terminate = () => {
    stopped = true;
    if (child?.pid) {
      try { process.kill(-child.pid, 'SIGTERM'); } catch {}
      force = setTimeout(() => {
        try { process.kill(-child.pid, 'SIGKILL'); } catch {}
      }, 3000);
      force.unref();
    }
  };
  process.once('SIGTERM', terminate);
  process.once('SIGINT', terminate);
  try {
    const status = await new Promise((resolve, reject) => {
      child = spawn('/usr/bin/python3.10', ['-I', '-S', '-B',
        path.join(root, 'tools/current_source.py'), '--inputs-dir', '/data/inputs'], {
        cwd: root, env: environment(home, process.execPath), stdio: 'inherit', detached: true,
      });
      timer = setTimeout(terminate, 240000);
      child.once('error', reject);
      child.once('close', (code) => resolve(code));
    });
    if (status !== 0 || stopped) throw new Error('current source checks failed');
  } finally {
    clearTimeout(timer);
    clearTimeout(force);
    process.removeListener('SIGTERM', terminate);
    process.removeListener('SIGINT', terminate);
    fs.rmSync(home, { recursive: true, force: true });
  }
}

module.exports = { environment, run };
if (require.main === module) {
  run().catch(() => {
    process.stderr.write('SDK current source checks refused.\n');
    process.exitCode = 1;
  });
}
