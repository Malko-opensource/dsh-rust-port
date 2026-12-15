import {isAbsoluteWorkspacePath, sessionFileAddress} from '../ported/packages/util/workspace-path/src/index.ts';
import {relativeFileOf} from '../client-modules/packages/client/ui-sidebar-files/src/client/store.js';
import {imageMediaType} from '../documents/image-media.js';

const providers = new WeakMap();
const sourceKind = Symbol('session image hover');
const extraImageTypes = new Map([['avif','image/avif'], ['tif','image/tiff'], ['tiff','image/tiff'],
  ['heic','image/heic'], ['heif','image/heif']]);

function mediaType(path) {
  return imageMediaType(path) ?? extraImageTypes.get(path.slice(path.lastIndexOf('.')+1).toLowerCase());
}

function localPath(path) {
  return typeof path === 'string' && path !== '' && !/[\u0000-\u001f\u007f]/u.test(path)
    && !/\p{Surrogate}/u.test(path) && !/^[/\\]{2}/u.test(path)
    && !path.replace(/^[a-z]:[/\\]/iu,'').includes(':');
}

// The extra capability is private to the packaged transcript. Other Markdown
// owners keep their public synchronous fileImages.resolve contract.
export function createSessionImageHover({sessionId,directory,ownsLease,workspaceFiles}) {
  if (!localPath(directory) || !isAbsoluteWorkspacePath(directory)) return;

  function relative(path) {
    return localPath(path) ? relativeFileOf(sessionFileAddress(sessionId,path),sessionId,directory) : undefined;
  }
  function admitted(absolute) {
    return typeof absolute === 'string' && isAbsoluteWorkspacePath(absolute) && relative(absolute) !== undefined;
  }
  function current(signal) {
    signal.throwIfAborted();
    if (!ownsLease()) throw Error('Session history closed');
  }
  async function read(path,type,signal) {
    current(signal);
    const files = workspaceFiles();
    if (!files) throw Error('Workspace image service unavailable');
    const stat = await files.stat(sessionId,path,signal);
    current(signal);
    if (!stat.ok || !admitted(stat.value.absolutePath)) throw Error('Image unavailable');
    // Resolve ancestor symlinks/junctions through the host before requesting any
    // bytes. Recheck the canonical name returned with the actual file handle.
    const reply = await files.readBytes(sessionId,stat.value.absolutePath,{},signal);
    current(signal);
    if (!reply.ok) throw reply.error;
    const {absolutePath,data,offset,eof,bytes} = reply.value;
    if (absolutePath !== stat.value.absolutePath || !admitted(absolutePath) || !(data instanceof Uint8Array) ||
      offset !== 0 || eof !== true || data.byteLength !== bytes) throw Error('Incomplete session image');
    return new Blob([data],{type});
  }
  return path => {
    const child = relative(path);
    const type = child === undefined ? undefined : mediaType(child);
    if (typeof type !== 'string' || !type.startsWith('image/') || !ownsLease()) return undefined;
    // Never send a tilde or a drive-relative path for home expansion.
    return {kind:sourceKind, path:'./' + child, type, read};
  };
}

export function attachSessionImageHover(fileImages,source) {
  if (source) providers.set(fileImages,source);
  return fileImages;
}
export const sessionHoverSource = (delegate,path) => providers.get(delegate)?.(path);
export const isSessionHoverSource = source => source?.kind === sourceKind;
