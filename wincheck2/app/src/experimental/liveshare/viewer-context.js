// Port of packages/experimental/liveshare/src/client/viewer-context.ts: the viewer page's own read of the share
// it presents (owner, build and relay facts; capabilities and status facts published to their stores).
import { createSnapshotStore } from '../../ported/packages/client/store/src/index.ts';
import { publishViewerCapabilities } from '../../ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts';
import { noteViewerStatusFacts } from '../../ported/packages/experimental/liveshare/src/client/viewer-status.ts';
import { forgetOwnerDisplay, rememberOwnerDisplay } from './owner-display.js';
import { VIEWER_READ_TIMEOUT_MS } from './shared.js';

/** The facts known so far; absent fields stay unstated. */
export const viewerContextFacts = createSnapshotStore({});

/** Which read of this share is the current one; only the newest read may publish. */
let readGeneration = 0;

/** Forget the previous page's read and facts for the page that takes over. */
export function resetViewerContext() {
  readGeneration += 1;
  viewerContextFacts.set({});
  forgetOwnerDisplay();
}

async function readJson(url, signal) {
  try {
    const deadline = AbortSignal.timeout(VIEWER_READ_TIMEOUT_MS);
    const response = await fetch(url, {
      credentials: 'same-origin',
      headers: { accept: 'application/json' },
      signal: signal === undefined ? deadline : AbortSignal.any([signal, deadline]),
    });
    if (!response.ok) return { kind: 'refused', status: response.status };
    const body = await response.json();
    return typeof body === 'object' && body !== null && !Array.isArray(body)
      ? { kind: 'readable', body }
      : { kind: 'unreadable' };
  } catch (_unreadableEndpoint) {
    return { kind: 'unreadable' };
  }
}

function readText(source, key) {
  const value = source?.[key];
  return typeof value === 'string' && value !== '' ? value : undefined;
}

function noteFacts(facts) {
  viewerContextFacts.set({ ...viewerContextFacts.getSnapshot(), ...facts });
}

/** Read the share and optional build facts under one generation. */
export async function readViewerContext(basePath, shareId, signal) {
  const generation = ++readGeneration;
  const current = () => generation === readGeneration && signal?.aborted !== true;
  const share = readJson(`${basePath}/__liveshare/context?shareId=${encodeURIComponent(shareId)}`, signal)
    .then((result) => {
      if (!current()) return;
      const answer = result.kind === 'readable' ? result.body : undefined;
      const rawCapabilities = answer?.['capabilities'];
      const capabilities = typeof rawCapabilities === 'object' && rawCapabilities !== null && !Array.isArray(rawCapabilities)
        ? rawCapabilities : undefined;
      const readable = capabilities !== undefined;
      publishViewerCapabilities(readable ? answer : undefined);
      noteViewerStatusFacts({
        ...(typeof capabilities?.['online'] === 'boolean' ? { ownerOnline: capabilities['online'] } : {}),
        unconfirmed: !readable,
        ...(readable ? {
          reason: readText(capabilities, 'sessionModeReason'),
          feedFailed: false,
          unauthenticated: false,
          notFound: false,
          unreachable: false,
        } : {}),
        ...(result.kind === 'refused' && result.status === 404 ? { notFound: true } : {}),
        ...(result.kind === 'refused' && result.status === 401 ? { unauthenticated: true } : {}),
        ...(result.kind === 'unreadable' ? { unreachable: true } : {}),
      });
      const owner = readText(answer, 'ownerDisplayName') ?? readText(capabilities, 'ownerDisplayName');
      const ownerSubjectId = readText(answer, 'ownerSubjectId');
      const dshVersion = readText(answer, 'dshVersion');
      const rawViewer = typeof answer?.['viewer'] === 'object' && answer['viewer'] !== null
        && !Array.isArray(answer['viewer']) ? answer['viewer'] : undefined;
      const viewerSubjectId = readText(rawViewer, 'subjectId');
      const viewerDisplayName = readText(rawViewer, 'displayName');
      noteFacts({
        ...(owner === undefined ? {} : { owner }),
        ...(ownerSubjectId === undefined ? {} : { ownerSubjectId }),
        ...(dshVersion === undefined ? {} : { dshVersion }),
        ...(viewerSubjectId === undefined ? {} : { viewerSubjectId }),
        ...(viewerDisplayName === undefined ? {} : { viewerDisplayName }),
      });
      if (viewerSubjectId !== undefined && viewerDisplayName !== undefined) {
        rememberOwnerDisplay({ subjectId: viewerSubjectId, displayName: viewerDisplayName });
      }
    });
  const build = readJson(`${basePath}/health`, signal).then((result) => {
    if (!current() || result.kind !== 'readable') return;
    const relay = readText(result.body, 'release_id') ?? readText(result.body, 'git_sha');
    if (relay !== undefined) noteFacts({ relay });
  });
  await Promise.all([share, build]);
}
