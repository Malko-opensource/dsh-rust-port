// Page half of packages/experimental/webworker-runtime/src/package-assets.ts (packageAssetResolver) with the
// parseTar reader of src/storage/tar.ts it needs. The Worker half (packPackageAssets, packTar) stays with the
// runtime port; only what the page's WorkerTunnel.packageAssets() calls is carried here.
/**
 * Uncompressed ustar archive: the VFS image format. One fetch delivers the
 * whole tree, and the reader hands out subarray views into the fetched buffer,
 * so mounting copies nothing and no inflate step runs inside the worker.
 *
 * Hand-rolled on purpose: both sides need synchronous in-memory operation and
 * the reader ships inside the worker bundle, where the streaming tar packages
 * would drag Node stream shims back in. The subset is plain ustar — regular
 * files and directories, names up to 255 bytes via the name-prefix split — and
 * anything outside it fails loud on either side.
 * @module @deepseek-ai/dsh-experimental-webworker-runtime/src/storage/tar
 */
const decoder = new TextDecoder();
const BLOCK = 512;
/** @returns The NUL-terminated string in one header field. */
function readField(header, offset, length) {
    let end = offset;
    while (end < offset + length && header[end] !== 0)
        end += 1;
    return decoder.decode(header.subarray(offset, end));
}
/**
 * Parse an uncompressed ustar archive.
 *
 * File bytes are subarray views into `archive`, not copies; callers own the
 * aliasing. Entry kinds outside the written subset (links, PAX extensions)
 * fail loud instead of being skipped.
 * @param archive - Archive bytes.
 * @returns Entries in archive order.
 */
export function parseTar(archive) {
    const entries = [];
    let offset = 0;
    while (offset + BLOCK <= archive.length) {
        const header = archive.subarray(offset, offset + BLOCK);
        if (header.every(byte => byte === 0))
            break;
        const short = readField(header, 0, 100);
        const prefix = readField(header, 345, 155);
        const name = prefix === '' ? short : `${prefix}/${short}`;
        const size = Number.parseInt(readField(header, 124, 12).trim() || '0', 8);
        const mode = Number.parseInt(readField(header, 100, 8).trim() || '0', 8) & 0o777;
        const typeflag = header[156];
        const directory = typeflag === 0x35 || name.endsWith('/');
        if (typeflag !== 0x30 && typeflag !== 0 && typeflag !== 0x35) {
            throw new Error(`vfs tar: unsupported entry type ${String.fromCharCode(typeflag ?? 0)} for "${name}"`);
        }
        const dataStart = offset + BLOCK;
        entries.push({ name, bytes: archive.subarray(dataStart, dataStart + size), directory, mode });
        offset = dataStart + Math.ceil(size / BLOCK) * BLOCK;
    }
    return entries;
}

/* jscpd:ignore-start -- the Worker cannot import client-modules' assets.ts, which loads node:crypto;
 * package-assets.spec pins this copy to PACKAGE_ASSET_MEDIA_TYPES. */
/** Media type of each asset extension the Client build emits. */
const ASSET_MEDIA_TYPES = new Map([
  ['.svg', 'image/svg+xml'],
  ['.png', 'image/png'],
  ['.webp', 'image/webp'],
  ['.jpg', 'image/jpeg'],
  ['.jpeg', 'image/jpeg'],
  ['.woff2', 'font/woff2'],
  ['.woff', 'font/woff'],
  ['.ttf', 'font/ttf'],
  ['.otf', 'font/otf'],
])
/* jscpd:ignore-end */

/**
 * Map each archived package asset to a Blob URL kept for the page's lifetime.
 * @param archive - Archive from {@link packPackageAssets}.
 * @returns The synchronous resolver behind `require.asset`: the Blob URL of a
 * reference the image holds, otherwise the reference itself, which then fails as an unserved image.
 */
export function packageAssetResolver(archive) {
  const urls = new Map()
  for (const entry of parseTar(archive)) {
    const [, name, path] = /^plugins\/((?:@[^/]+\/)?[^/]+)\/assets\/(.+)$/u.exec(entry.name) ?? []
    if (name === undefined || path === undefined) continue
    // The same per-segment encoding the Client build writes into each reference.
    const encoded = path.split('/')
      .map(segment => encodeURIComponent(segment).replace(/[!'()*]/gu, char => `%${char.charCodeAt(0).toString(16).toUpperCase()}`))
    const reference = `plugins/${name}/assets/${encoded.join('/')}`
    const extension = path.slice(path.lastIndexOf('.')).toLowerCase()
    // A copy detaches the Blob from the archive buffer the entry views.
    urls.set(reference, URL.createObjectURL(new Blob([new Uint8Array(entry.bytes)], { type: ASSET_MEDIA_TYPES.get(extension) ?? '' })))
  }
  return reference => urls.get(reference) ?? reference
}
