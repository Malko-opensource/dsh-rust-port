// Port of exportTree (TreeTransfer.tsx): download the acknowledged plan; no model request or host write is needed.
import { Checkpoint } from './model/checkpoint.ts';

/** The original's bundler inlines process.env.DSH_CLIENT_VERSION; this build pins the same release literal. */
export const CLIENT_VERSION = '0.2.3-alpha.3';

export function exportTree(tree, annotations, sessionId) {
  const text = Checkpoint.fromTree(tree, annotations, Date.now(), sessionId, CLIENT_VERSION).toString();
  const url = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
  try {
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = `${tree.title.replace(/[<>:"/\\|?*\u0000-\u001f]/g, '-').slice(0, 80)}.timeline.json`;
    anchor.click();
  } finally {
    URL.revokeObjectURL(url);
  }
}
