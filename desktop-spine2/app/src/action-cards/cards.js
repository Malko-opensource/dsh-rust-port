// Port of the plain logic of packages/client/ui-action-cards/src/client/Card.tsx @ 841f76d: the fence language, the
// card a Turn shows, its recorded decision and the width-weighted fold of FoldedText.

/** Language of the answer blocks that offer cards; the Host reads each card from its block. */
export const ACTION_CARD_FENCE = 'action-card';

/** Graphemes drawn about twice as wide as a Latin letter: CJK scripts, CJK punctuation and fullwidth forms. */
const WIDE_GRAPHEME = /^[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}　-〿＀-｠￠-￦]/u;
/** Preview budget in Latin-letter widths, about two card lines at desktop width. */
const FOLD_WIDTH = 260;

/**
 * Fold omitted text without measuring layout; a wide grapheme counts twice so Chinese and English fold near the
 * same line. The full text is never altered.
 * @param {string} text - the full text.
 * @returns {string | undefined} the preview, or undefined when nothing is omitted.
 */
export function foldPreview(text) {
  const compact = text.replace(/\s+/g, ' ').trim();
  const characters = Array.from(new Intl.Segmenter(undefined, { granularity: 'grapheme' }).segment(compact), part => part.segment);
  let width = 0;
  for (const [index, character] of characters.entries()) {
    width += WIDE_GRAPHEME.test(character) ? 2 : 1;
    if (width > FOLD_WIDTH) return characters.slice(0, index).join('').trimEnd() + '…';
  }
  return undefined;
}

/** The projection admits at most one card per turn; should several exist, the lowest card id is shown. */
export function proposalOf(view, turn) {
  let found;
  for (const proposal of Object.values(view?.proposals ?? {})) {
    if (proposal.turn === turn && (found === undefined || proposal.cardId < found.cardId)) found = proposal;
  }
  return found;
}

/** The latest recorded decision of a card; an id naming an inherited object member reads none. */
export function decisionOf(view, cardId) {
  return view !== undefined && Object.hasOwn(view.decisions, cardId) ? view.decisions[cardId] : undefined;
}
