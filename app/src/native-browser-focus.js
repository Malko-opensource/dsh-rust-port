// WebView2 reports native focus on a different window from the Svelte document.
// A shared sequence orders callbacks from different per-tab IPC channels.
export const nativeBrowserFocusEvent = 'desktop-browser-focused';
const documents = new WeakMap();
function available(element) {
  return element?.isConnected && !element.closest('[hidden], [inert]');
}
export function observeNativeFocus(element, lease, change) {
  const doc = element.ownerDocument;
  const current = documents.get(doc) ?? {sequence:0n};
  const sequence = BigInt(change.sequence);
  if (sequence <= current.sequence) return;
  current.sequence = sequence;
  const gained = change.focused && available(element);
  if (gained) {
    current.element = element;
    current.lease = lease;
  } else if (change.focused || current.element === element) {
    current.element = undefined;
    current.lease = undefined;
  }
  documents.set(doc,current);
  if (gained) element.dispatchEvent(new doc.defaultView.Event(nativeBrowserFocusEvent));
}
export function forgetNativeFocus(element) {
  const current = documents.get(element.ownerDocument);
  if (current?.element === element) {
    current.element = undefined;
    current.lease = undefined;
  }
}
export function focusedNativeBrowser(window, lease) {
  const current = documents.get(window.document);
  return current?.lease === lease && available(current?.element) ? current.element : null;
}


// A controller's focus notices and shortcut packets share one ordered IPC channel.
const inputListeners = new WeakMap();
export function subscribeNativeBrowserKeys(window, listen) {
  const doc = window.document;
  const callbacks = inputListeners.get(doc) ?? new Set();
  callbacks.add(listen);
  inputListeners.set(doc, callbacks);
  return () => { callbacks.delete(listen); if (!callbacks.size) inputListeners.delete(doc); };
}
export function observeNativeInput(element, lease, change) {
  if (change.kind !== 'webview') { observeNativeFocus(element, lease, change); return; }
  const doc = element.ownerDocument;
  if (change.frameName !== lease || focusedNativeBrowser(doc.defaultView, lease) !== element) return;
  for (const notify of inputListeners.get(doc) ?? []) notify(change);
}
