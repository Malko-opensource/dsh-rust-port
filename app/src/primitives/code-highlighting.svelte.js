// Svelte form of code-highlighting.ts: the language selector re-exports and useCodeHighlighter.
import {createSubscriber} from 'svelte/reactivity';
import {grammarLoadCount,highlightLines,subscribeGrammarLoaded} from '../markdown/generated/highlight.js';
export {CODE_HIGHLIGHT_EXTENSIONS,languageForPath} from '../markdown/generated/code-language.js';

const loaded=createSubscriber(update=>subscribeGrammarLoaded(update));

/**
 * Bind the shared lazy highlighter to one language and refresh after its grammar loads.
 * React returned a fresh callback when the language or the grammar load count changed; here the hook returns a
 * {current} getter whose value is a new highlighter on either change, so reading `highlighter.current` inside
 * markup or $derived re-runs after a grammar loads.
 * @param language - getter (or fixed value) of the grammar hint selected from the source filename.
 * @returns {current: (code: string) => HighlightSpan[][] | undefined}; unknown and loading grammars give undefined.
 */
export function useCodeHighlighter(language) {
  const read=()=>typeof language==='function'?language():language;
  const highlighter=$derived.by(()=>{
    loaded();
    void grammarLoadCount();
    const lang=read();
    return code=>highlightLines(code,lang);
  });
  return {get current(){return highlighter;}};
}
