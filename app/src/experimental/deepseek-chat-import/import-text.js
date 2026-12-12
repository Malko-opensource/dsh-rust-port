// Pure helpers of ImportSessions.tsx: plural keys, progress copy, progress bar attributes and failure explanations.
import { fileSizeText } from '../../ported/packages/client/ui-primitives/src/client/file-size.ts';

/** Pick the `.one` or `.other` form of a summary line. */
export function plural(key, count) {
  return count === 1 ? `${key}.one` : `${key}.other`;
}

export function runningText(progress, t) {
  switch (progress.phase) {
    case 'uploading': return t('dialog.uploading', { percent: String(Math.floor(progress.fraction * 100)) });
    case 'reading': return t('dialog.importing');
    case 'importing': return t('dialog.importingCount', { done: String(progress.done), total: String(progress.total) });
  }
}

/** ProgressBar: upload fraction, indeterminate while the Host reads the archive, then Sessions written of the target. */
export function progressAttributes(progress) {
  return progress.phase === 'uploading'
    ? { value: progress.fraction, max: 1 }
    : progress.phase === 'importing' ? { value: progress.done, max: progress.total } : {};
}

export function failureText(outcome, t) {
  switch (outcome.reason) {
    case 'too-large': return outcome.limit === undefined
      // The Host names the exact limit it rejected, which is not the pre-check one.
      ? outcome.message
      : t('error.too-large', { limit: fileSizeText(outcome.limit) });
    case 'unreadable-archive': return t('error.unreadable-archive');
    case 'missing-manifest': return t('error.missing-manifest');
    case 'missing-index': return t('error.missing-index');
    case 'unsupported-version': return t('error.unsupported-version');
    case 'no-conversations': return t('error.no-conversations');
    case 'workspace-not-found': return t('error.workspace-not-found');
    case 'busy': return t('error.busy');
    case 'upload-failed': return t('error.upload-failed', { message: outcome.message });
    case 'unknown': return t('error.unknown', { message: outcome.message });
  }
}
