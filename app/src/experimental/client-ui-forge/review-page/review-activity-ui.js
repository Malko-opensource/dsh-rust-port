// Port of the module-level helpers of client-ui-forge/src/client/review-page/ReviewActivity.tsx.

/** Stands for the actor's name in a translated sentence, so each locale keeps its word order around the name. */
export const ACTOR = '\u0000';

/** Characters of a commit's object name a row shows. */
export const SHORT_SHA = 7;

/**
 * The glyph, tone, and sentence key of a submitted review's decision.
 * @param {'approved' | 'changes-requested' | 'commented' | 'dismissed'} verdict
 */
export function verdictLine(verdict, t) {
  const actor = { actor: ACTOR };
  switch (verdict) {
    case 'approved': return { glyph: 'check', tone: 'success', text: t('reviewPage.activity.approved', actor) };
    case 'changes-requested': return { glyph: 'edit', tone: 'error', text: t('reviewPage.activity.changesRequested', actor) };
    case 'commented': return { glyph: 'eye', tone: undefined, text: t('reviewPage.activity.commented', actor) };
    case 'dismissed': return { glyph: 'dismissed', tone: undefined, text: t('reviewPage.activity.dismissed', actor) };
    default: throw new Error(`Unexpected ReviewVerdict: ${String(verdict)}`);
  }
}

/**
 * The glyph and sentence of an activity item drawn as one line (every kind but comments, reviews, and commits).
 * @returns {{ glyph: string, text: string }}
 */
export function eventLine(item, t) {
  const actor = { actor: ACTOR };
  switch (item.kind) {
    case 'merged': return { glyph: 'merged', text: t('reviewPage.activity.merged', actor) };
    case 'closed': return { glyph: 'closed', text: t('reviewPage.activity.closed', actor) };
    case 'reopened': return { glyph: 'open', text: t('reviewPage.activity.reopened', actor) };
    case 'ready-for-review': return { glyph: 'eye', text: t('reviewPage.activity.readyForReview', actor) };
    case 'converted-to-draft': return { glyph: 'draft', text: t('reviewPage.activity.convertedToDraft', actor) };
    case 'force-pushed': return { glyph: 'branch', text: t('reviewPage.activity.forcePushed', actor) };
    case 'auto-merge-enabled': return { glyph: 'check', text: t('reviewPage.activity.autoMergeEnabled', actor) };
    case 'auto-merge-disabled': return { glyph: 'clock', text: t('reviewPage.activity.autoMergeDisabled', actor) };
    case 'review-requested': return { glyph: 'user', text: item.reviewer === null
      ? t('reviewPage.activity.reviewRequestedUnnamed', actor)
      : t('reviewPage.activity.reviewRequested', { actor: ACTOR, reviewer: item.reviewer }) };
    case 'renamed': return { glyph: 'edit', text: t('reviewPage.activity.renamed', { actor: ACTOR, from: item.from, to: item.to }) };
    case 'other': return { glyph: 'clock', text: `${ACTOR} ${item.text}` };
    default: throw new Error(`Unexpected ChangeRequestActivityItem.kind: ${String(item.kind)}`);
  }
}

/**
 * The keys that send a comment, as the shortcut reference labels them: Command with Enter on Apple platforms, Control
 * with Enter elsewhere. The desktop shell names the platform on the document; a browser names it itself.
 */
export function sendKeys() {
  const platform = document.documentElement.dataset['platform'] ?? navigator.platform;
  return /darwin|mac|iphone|ipad/iu.test(platform) ? ['⌘', 'Enter'] : ['Ctrl', '+', 'Enter'];
}
