// The swaps of the ui-file-actions spec runs: each original module a spec reaches is replaced by its port (vi.mock
// factories call these). With FILE_ACTIONS_ORIGINAL=1 every factory returns the original module instead, which runs the
// same files as the baseline.
const PORT = '../../../app/src/experimental/ui-file-actions/';
export const baseline = process.env.FILE_ACTIONS_ORIGINAL === '1';

export const ports = {
  'index.ts': () => import(/* @vite-ignore */ PORT + 'register.js'),
  'context-menus.tsx': () => import(/* @vite-ignore */ PORT + 'context-menus.js'),
  'files.ts': () => import('../../../app/src/client-modules/packages/client/ui-file-actions/src/client/files.js'),
  'locales.ts': () => import('../../../app/src/ported/packages/client/ui-file-actions/src/client/locales.ts'),
};

/** The vi.mock factory of an original module: its port, or itself for the baseline. */
export const swap = (path, importOriginal) => baseline ? importOriginal() : ports[path](importOriginal);
