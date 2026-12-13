import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {writeClipboard} from "../ported/packages/client/ui-primitives/src/client/clipboard.ts";
export function useClipboardCopy(read_text) {
let text=$derived(typeof read_text==="function"?read_text():read_text);
let copied = $state.raw(false);
function setCopied(next) { copied = typeof next==="function" ? next(copied) : next; }
const copyPending = popupRef(false);
const copyTimer = popupRef(null);
const copyEpoch = popupRef(0);
$effect(() => {  return untrack(() => () => {
        copyEpoch.current += 1;
        copyPending.current = false;
        if (copyTimer.current !== null)
            clearTimeout(copyTimer.current);
    }); });
let onCopy = $derived(((copied, text) => () => {
        if (copied || copyPending.current)
            return;
        const epoch = copyEpoch.current;
        copyPending.current = true;
        void writeClipboard(text).then((ok) => {
            if (epoch !== copyEpoch.current)
                return;
            copyPending.current = false;
            if (!ok)
                return;
            setCopied(true);
            copyTimer.current = window.setTimeout(() => {
                copyTimer.current = null;
                setCopied(false);
            }, 1000);
        });
    })(copied, text));
return { get copied() { return copied; }, get onCopy() { return onCopy; } };
}
