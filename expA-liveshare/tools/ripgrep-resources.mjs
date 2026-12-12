import {createHash} from 'node:crypto';
import {existsSync, readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {mountPackageResources} from './windows-package-resources.mjs';

const pins = JSON.parse(readFileSync(new URL('./ripgrep-binaries.json', import.meta.url), 'utf8'));

export function checkRipgrepPackages(sourcePackage, sourceLock, productPackages) {
  const name = '@vscode/ripgrep';
  if (JSON.parse(sourcePackage).dependencies[name] !== '^' + pins.version) throw Error('Unknown source ripgrep dependency');
  function requirePin(pkg, integrity) {
    const entry = "  '" + pkg + '@' + pins.version + "':\n    resolution: {integrity: " + integrity + '}';
    if (!sourceLock.includes(entry)) throw Error('Unknown ripgrep archive ' + pkg);
  }
  requirePin(name, pins.loaderIntegrity);
  for (const pin of Object.values(pins.windows)) {
    requirePin(pin.package, pin.integrity);
    const installed = productPackages['node_modules/' + pin.package];
    if (installed?.version !== pins.version || installed.integrity !== pin.integrity)
      throw Error('Product ripgrep package differs from source ' + pin.package);
  }
}

export function prepareRipgrepResources(root, platform, arch) {
  if (platform !== 'win32') return;
  const modules = join(root, 'node_modules');
  const pin = Object.hasOwn(pins.windows, arch) ? pins.windows[arch] : undefined;
  const source = pin && join(modules, pin.package);
  const installed = Boolean(source && existsSync(join(source, 'package.json')));
  if (installed) {
    const pkg = JSON.parse(readFileSync(join(source, 'package.json'), 'utf8'));
    const binary = readFileSync(join(source, 'bin', 'rg.exe'));
    if (pkg.name !== pin.package || pkg.version !== pins.version || !pkg.cpu.includes(arch) || !pkg.os.includes('win32') ||
        createHash('sha256').update(binary).digest('hex') !== pin.binarySha256 || !existsSync(join(source, 'LICENSE'))) {
      throw Error('Incomplete or mismatched Windows search engine ' + pin.package);
    }
  }
  mountPackageResources(join(modules, '.dsh-ripgrep'), source, installed);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  prepareRipgrepResources(fileURLToPath(new URL('../', import.meta.url)), process.platform, process.env.npm_config_arch || process.arch);
}
