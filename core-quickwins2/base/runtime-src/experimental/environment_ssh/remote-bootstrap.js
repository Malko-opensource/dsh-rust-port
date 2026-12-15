
const request = JSON.parse(process.argv[1]);
let daemonPath = request.daemonPath;
const report = (value) => process.stdout.write(JSON.stringify({ ...value, daemonPath, nodeVersion: process.versions.node }) + '\n');
const fail = (code, message) => { const error = new Error(message); error.bootstrapCode = code; throw error; };
try {
  const dependencies = {};
  for (const name of ['fs', 'fs/promises', 'path', 'crypto', 'os', 'stream', 'util', 'v8', 'vm', 'child_process', 'worker_threads']) {
    try { dependencies[name] = require('node:' + name); }
    catch (error) { fail('ENVIRONMENT_SSH_DEPENDENCY_MISSING', 'Node builtin node:' + name + ' is unavailable: ' + error.message); }
  }
  const { fs, path, crypto, os } = dependencies;
  daemonPath = daemonPath || path.join(os.homedir(), '.cache', 'dsh', 'environment', 'daemon.js');
  const incompatible = (detail) => fail('ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE', daemonPath + ': ' + detail + '. Choose an absent daemon path or remove the incompatible file after inspection.');
  const inspect = () => {
    let stat;
    try { stat = fs.lstatSync(daemonPath); }
    catch (error) { if (error.code === 'ENOENT') return null; throw error; }
    if (!stat.isFile() || stat.isSymbolicLink()) incompatible('expected a regular file without a symlink');
    const fd = fs.openSync(daemonPath, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW | fs.constants.O_NONBLOCK);
    try {
      if (!fs.fstatSync(fd).isFile()) incompatible('expected a regular file');
      const first = Buffer.alloc(4096);
      const count = fs.readSync(fd, first, 0, first.length, 0);
      const newline = first.subarray(0, count).indexOf(10);
      const prefix = '// dsh-environment-daemon ';
      if (newline < 0) incompatible('missing or oversized daemon metadata banner');
      const line = first.subarray(0, newline).toString('utf8');
      if (!line.startsWith(prefix)) incompatible('unrecognized daemon metadata banner');
      let metadata;
      try { metadata = JSON.parse(line.slice(prefix.length)); }
      catch (error) { incompatible('invalid daemon metadata JSON: ' + error.message); }
      if (metadata === null || typeof metadata !== 'object' || Array.isArray(metadata)
        || Object.keys(metadata).sort().join(',') !== 'node,protocol,version'
        || typeof metadata.version !== 'string' || !Number.isInteger(metadata.protocol) || typeof metadata.node !== 'string') incompatible('invalid daemon metadata fields');
      const digest = crypto.createHash('sha256');
      const chunk = Buffer.alloc(65536);
      let position = 0;
      for (;;) {
        const bytes = fs.readSync(fd, chunk, 0, chunk.length, position);
        if (bytes === 0) break;
        digest.update(chunk.subarray(0, bytes));
        position += bytes;
      }
      const actual = digest.digest('hex');
      return { version: metadata.version, protocol: metadata.protocol, digest: actual };
    } finally { fs.closeSync(fd); }
  };
  const matches = (current) => current !== null && current.version === request.version && current.protocol === request.protocol && current.digest === request.digest;
  const initial = inspect();
  if (request.mode === 'probe') {
    report(initial === null ? { status: 'missing' } : { status: 'existing', ...initial });
  } else if (matches(initial)) {
    report({ status: 'ready' });
  } else {
    const source = fs.readFileSync(0);
    const actual = crypto.createHash('sha256').update(source).digest('hex');
    if (actual !== request.digest) fail('ENVIRONMENT_SSH_BOOTSTRAP_FAILED', 'Upload SHA-256 mismatch: expected ' + request.digest + ', found ' + actual);
    fs.mkdirSync(path.dirname(daemonPath), { recursive: true, mode: 0o700 });
    const temporary = daemonPath + '.upload-' + crypto.randomUUID();
    const fd = fs.openSync(temporary, 'wx', 0o600);
    const lock = daemonPath + '.install-lock';
    let locked = false;
    try {
      try { fs.writeFileSync(fd, source); } finally { fs.closeSync(fd); }
      try { fs.mkdirSync(lock, { mode: 0o700 }); locked = true; }
      catch (error) {
        if (error.code !== 'EEXIST') throw error;
        if (!matches(inspect())) fail('ENVIRONMENT_SSH_BOOTSTRAP_FAILED', 'Daemon installation is busy at ' + lock + '. Retry after the installer finishes; inspect a leftover lock before removing it.');
      }
      if (locked) {
        const current = inspect();
        if (!matches(current)) {
          if (current === null) {
            try { fs.linkSync(temporary, daemonPath); }
            catch (error) { if (error.code !== 'EEXIST') throw error; }
          } else if (current.version === request.previousVersion && current.digest === request.previousDigest) {
            fs.renameSync(temporary, daemonPath);
          } else incompatible('daemon changed during installation; retry to check its version');
          if (!matches(inspect())) incompatible('published daemon does not match the requested version and digest');
        }
      }
      report({ status: 'ready' });
    } finally {
      try { fs.rmSync(temporary, { force: true }); } finally { if (locked) fs.rmdirSync(lock); }
    }
  }
} catch (error) {
  report({ status: 'error', code: error.bootstrapCode || 'ENVIRONMENT_SSH_BOOTSTRAP_FAILED', message: error.message });
}
