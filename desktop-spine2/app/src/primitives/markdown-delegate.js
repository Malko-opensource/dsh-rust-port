import { getContext } from 'svelte';
import { markdownDelegate } from '../markdown/delegate.js';
const fields = ['openExternalLink', 'openFile', 'fileImages', 'getTriggerProps', 'renderCode'];
/**
 * useMarkdownDelegate: the delegate of the nearest MarkdownDelegateProvider, or an empty delegate outside one.
 * Call during component initialization. The result is a reactive accessor: each field reads the provider's current
 * value (React re-renders consumers on a context change), so call delegate.openFile(...) at use time and do not
 * destructure it at init. renderCode is the provider's snippet: {@render delegate.renderCode(fence)}.
 */
export function useMarkdownDelegate() {
  const read = getContext(markdownDelegate);
  const accessor = {};
  for (const field of fields) {
    const source = field === 'renderCode' ? 'renderCodeSnippet' : field;
    Object.defineProperty(accessor, field, { enumerable: true, get: () => read?.()?.[source] });
  }
  return Object.freeze(accessor);
}
