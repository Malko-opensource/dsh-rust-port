import mime from 'mime';
import standard from 'mime/types/standard.js';
import other from 'mime/types/other.js';

export const filesSource = 'apps/desktop/src/file-drag-files.ts';
export const dragSource = 'apps/desktop/src/file-drag.ts';
export const namesSource = 'packages/util/file-drag/src/index.ts';

export function fileDragContract(sources, installation, lock) {
  const source = path => sources.get(path).toString();
  const match = (text, pattern) => {
    const found = pattern.exec(text);
    if (!found) throw Error('Unsupported file drag contract: ' + pattern);
    return found[1];
  };
  const store = source(filesSource), names = source(namesSource);
  const total = match(store, /^const MAX_TOTAL_DRAG_FILE_BYTES = ([\d_]+(?: \* [\d_]+)*)$/m)
    .split(' * ').reduce((value, factor) => value * Number(factor.replaceAll('_', '')), 1);
  if (!Number.isSafeInteger(total) || total < 1) throw Error('Invalid temporary file quota');
  const retention = match(store, /^const DELIVERED_FILE_RETENTION_MS = ([\d_]+)$/m);
  const prefix = match(store, /mkdtemp\(join\(this\.temporaryDirectory, '([a-z-]+)'\)\)/);
  const idLimit = match(source(dragSource), /requestId\.length > (\d+) \|\| preparations\.has\(requestId\)/);
  const extension = match(names, /const extensionTail = truncate\(tail, (\d+)\)/);
  const name = match(names, /, (\d+) - encoder\.encode\(extensionTail\)\.length/);
  const reserved = match(names, /if \(\/(\^\(con\|[^/]+)\/iu\.test\(clean\)\)/);
  if (!installation || !lock.includes('  mime@' + installation.version + ':\n    resolution: {integrity: ' + installation.integrity + '}'))
    throw Error('File drag MIME table differs from upstream lock');
  const catalog = Object.fromEntries([...new Set([...Object.keys(standard), ...Object.keys(other)])].sort().map(type => {
    const preferred = mime.getExtension(type);
    const extensions = [...mime.getAllExtensions(type)];
    return [type, [preferred, ...extensions.filter(ext => ext !== preferred)]];
  }));
  return new Map([
    ['desktop/src/file_drag_contract.rs', [
      '// Generated from the pinned temporary store, IPC and filename sources.',
      'pub const MAX_BYTES: usize = ' + total + ';',
      'pub const RETENTION_MS: u64 = ' + retention + ';',
      'pub const PREFIX: &str = "' + prefix + '";',
      'pub const REQUEST_UNITS: usize = ' + idLimit + ';',
      'pub const EXT_BYTES: usize = ' + extension + ';',
      'pub const NAME_BYTES: usize = ' + name + ';',
      'pub const RESERVED: &str = r"(?i)' + reserved + '";',
      '',
    ].join('\n')],
    ['desktop/src/drag_mime.json', JSON.stringify(catalog) + '\n'],
  ]);
}


export const addressSource = 'packages/util/workspace-path/src/file-address.ts';

export function fileAddressContract(input) {
  const text = input.toString();
  const prefix = /const FILE_ADDRESS_PREFIX = '([a-z-]+:\/\/[a-z-]+\/)'/.exec(text)?.[1];
  const scopes = [...text.matchAll(/if \(scope === '([a-z]+)'\) \{/g)].map(match => match[1]);
  if (!prefix || scopes.length !== 2 || !text.includes('return { scope, sessionId: decodeURIComponent(id),') ||
      !text.includes('const unc = rest[0]') || scopes.some(s => !text.includes('FILE_ADDRESS_PREFIX}' + s + '/')))
    throw Error('Unsupported file address grammar');
  return ['// Generated from the pinned file address parser and builders.',
    'pub const PREFIX: &str = ' + JSON.stringify(prefix) + ';',
    'pub const SESSION: &str = ' + JSON.stringify(scopes[0]) + ';',
    'pub const ABSOLUTE: &str = ' + JSON.stringify(scopes[1]) + ';', ''].join('\n');
}
