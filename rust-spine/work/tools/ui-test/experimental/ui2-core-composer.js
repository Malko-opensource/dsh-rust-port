// Drives the composer's Lexical editor the way the original specs do (input-scenarios.client.spec.tsx: the shell's
// editor takes the text, gestures are key events on the contenteditable).
import {flushSync} from 'svelte';
import {$createParagraphNode, $createTextNode, $getRoot} from 'lexical';

/** The composer's contenteditable (DraftEditor) inside a scope. */
export const composerInput = (scope = document) => scope.querySelector('[data-composer-card] [data-composer-input]');
/** The Lexical editor bound to a contenteditable (setRootElement marks the element). */
export const editorOf = element => element?.__lexicalEditor;
/** The editor's document text. */
export const textOf = element => editorOf(element)?.getEditorState().read(() => $getRoot().getTextContent()) ?? '';
/**
 * Replace the document with plain text and put the caret at its end (each line a paragraph), as typing it does.
 * @param element - the composer's contenteditable.
 * @param text - the new text.
 */
export function typeIn(element, text) {
  const editor = editorOf(element);
  if (editor === undefined) throw new Error('composer: no editor is bound to the element');
  flushSync(() => {
    editor.update(() => {
      const root = $getRoot();
      root.clear();
      for (const line of text.split('\n')) root.append($createParagraphNode().append(...(line === '' ? [] : [$createTextNode(line)])));
      root.selectEnd();
    }, {discrete:true});
  });
}
/**
 * Press a key on the contenteditable.
 * @returns the event (defaultPrevented tells whether the keymap took it).
 */
export function pressIn(element, key, init = {}) {
  const event = new KeyboardEvent('keydown', {key, bubbles:true, cancelable:true, ...init});
  flushSync(() => element.dispatchEvent(event));
  return event;
}
