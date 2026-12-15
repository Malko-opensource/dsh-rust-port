import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, isAbsolute, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const manifest = join(root, 'runtime', 'Cargo.toml');

function executableFromCargo(output) {
  const executables = new Set();
  for (const line of output.split(/\r?\n/)) {
    if (!line) continue;
    const message = JSON.parse(line);
    if (message.reason === 'compiler-message' && message.message.rendered) {
      process.stderr.write(message.message.rendered);
    }
    if (message.reason === 'compiler-artifact' && message.manifest_path === manifest &&
        message.target.name === 'dsh' && message.target.kind.includes('bin') &&
        !message.profile.test && message.executable &&
        isAbsolute(message.executable) && basename(message.executable) === 'dsh.exe') {
      executables.add(message.executable);
    }
  }
  if (executables.size !== 1) throw new Error('Cargo did not report a unique Rust dsh.exe');
  return [...executables][0];
}

function prepare(args) {
  if (args[0] === '--if-windows') {
    if (process.platform !== 'win32') return;
    args = args.slice(1);
  }
  const [option, target] = args;
  if (args.length && (args.length !== 2 || option !== '--target' ||
      !/^(?:x86_64|aarch64|i686)-pc-windows-(?:msvc|gnu|gnullvm)$/.test(target))) {
    throw new Error('Usage: node tools/prepare-windows-cli.mjs [--target <Windows Rust target>]');
  }
  if (process.platform !== 'win32') throw new Error('Run Windows CLI preparation on Windows');

  const cargoArgs = ['build', '--manifest-path', manifest, '--locked', '--release',
    '--bin', 'dsh', '--message-format=json-render-diagnostics'];
  if (target) cargoArgs.push('--target', target);

  const build = spawnSync(process.env.CARGO || 'cargo', cargoArgs, {
    cwd: dirname(manifest),
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
    maxBuffer: 32 * 1024 * 1024,
  });
  if (build.error) throw build.error;
  if (build.status !== 0) {
    process.stderr.write(build.stdout);
    throw new Error('Cargo failed to build the Rust CLI');
  }

  // Cargo reports the executable even when it reuses a cached build.
  const executable = executableFromCargo(build.stdout);
  const bin = join(root, 'desktop', 'target', 'windows-cli', 'runtime', 'cli', 'bin');
  mkdirSync(bin, { recursive: true });
  copyFileSync(executable, join(bin, 'dsh.exe'));
  const launcher = readFileSync(new URL('./dsh-cli-launcher.cmd', import.meta.url), 'ascii');
  writeFileSync(join(bin, 'dsh.cmd'), launcher.replace(/\r?\n/g, '\r\n'), 'ascii');
}

try {
  prepare(process.argv.slice(2));
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
