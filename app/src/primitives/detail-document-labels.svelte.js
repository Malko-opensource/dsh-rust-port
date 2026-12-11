// useDetailDocumentLabels: React memoizes the labels so they keep their identity while the strings stay equal.
// Svelte port: call with a getter (or a plain object) inside component initialization; the returned object
// exposes the current labels through `.current` and keeps the nested `markdown` object reference-stable while
// its strings are equal, matching the two useMemo layers of the original.
function same(a, b, keys) { return a !== undefined && keys.every(key => a[key] === b[key]); }
const markdownKeys = ['copyLabel', 'copiedLabel', 'codeLabel', 'wrapLabel', 'unwrapLabel', 'footnotes'];
const outerKeys = ['title', 'loading', 'retry', 'markdown'];

/** Pure labels builder with the same memo semantics; `previous` is the last result. */
export function detailDocumentLabels(copy, previous) {
  const { title, loading, retry, footnotes } = copy;
  const keys = { copyLabel: copy.copy, copiedLabel: copy.copied, codeLabel: copy.codeBlock, wrapLabel: copy.wrap, unwrapLabel: copy.unwrap, footnotes };
  const previousKeys = previous?.markdown && {
    copyLabel: previous.markdown.code.copyLabel, copiedLabel: previous.markdown.code.copiedLabel,
    codeLabel: previous.markdown.code.toolbarLabels.codeLabel, wrapLabel: previous.markdown.code.toolbarLabels.wrapLabel,
    unwrapLabel: previous.markdown.code.toolbarLabels.unwrapLabel, footnotes: previous.markdown.footnotes,
  };
  const markdown = same(previousKeys, keys, markdownKeys) ? previous.markdown
    : { code: { copyLabel: keys.copyLabel, copiedLabel: keys.copiedLabel, toolbarLabels: { codeLabel: keys.codeLabel, wrapLabel: keys.wrapLabel, unwrapLabel: keys.unwrapLabel } }, footnotes };
  const next = { title, loading, retry, markdown };
  return same(previous, next, outerKeys) ? previous : next;
}

/** @param copy - getter returning the translated strings (or the strings themselves). @returns `{ current }` labels. */
export function useDetailDocumentLabels(copy) {
  const read = typeof copy === 'function' ? copy : () => copy;
  let previous;
  const labels = $derived.by(() => (previous = detailDocumentLabels(read(), previous)));
  return { get current() { return labels; } };
}
