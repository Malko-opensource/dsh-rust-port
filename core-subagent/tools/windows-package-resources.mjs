import {existsSync, lstatSync, mkdirSync, realpathSync, rmdirSync, symlinkSync, unlinkSync} from 'node:fs';

// Tauri packages the root of a resource mapping, including a Windows junction.
// Preserve an empty directory when that platform's optional package is absent.
export function mountPackageResources(link, source, installed) {
  const existing = lstatSync(link, {throwIfNoEntry:false});
  if (existing?.isSymbolicLink()) {
    if (installed && existsSync(link) && realpathSync(link) === realpathSync(source)) return;
    unlinkSync(link);
  } else if (existing) {
    if (!installed && existing.isDirectory()) return;
    rmdirSync(link); // Only replace an empty placeholder from a build without the optional engine.
  }
  if (installed) symlinkSync(source, link, 'junction');
  else mkdirSync(link);
}
