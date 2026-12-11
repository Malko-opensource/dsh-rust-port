import {existsSync, readFileSync} from 'node:fs';
import {mountPackageResources} from './windows-package-resources.mjs';
import {join} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';

const project = fileURLToPath(new URL('../', import.meta.url));

// Tauri walks the root directory of a resource mapping, including a Windows junction.
// Map the whole package to keep the native helper, its data and third-party notices together.
export function prepareOfficeResources(root, platform, arch) {
  if (platform !== 'win32') return;
  const modules = join(root, 'node_modules');
  const link = join(modules, '.dsh-office-kit');
  const name = '@deepseek-ai/libreoffice-kit-win32-' + arch;
  const source = join(modules, name);
  const installed = ['x64', 'arm64'].includes(arch) && existsSync(join(source, 'package.json'));
  if (installed) {
    const pkg = JSON.parse(readFileSync(join(source, 'package.json'), 'utf8'));
    const pinned = JSON.parse(readFileSync(join(root, 'package-lock.json'), 'utf8')).packages['node_modules/' + name];
    if (pkg.name !== name || pkg.version !== pinned?.version || !pkg.cpu?.includes(arch)
        || !existsSync(join(source, 'prebuilds.json')) || !existsSync(join(source, 'bin/dsoffice.exe'))) {
      throw Error('Incomplete or mismatched Windows Office engine: ' + name);
    }
  }
  mountPackageResources(link, source, installed);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  prepareOfficeResources(project, process.platform, process.arch);
}
