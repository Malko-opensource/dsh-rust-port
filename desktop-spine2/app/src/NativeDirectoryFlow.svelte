<script>
import {untrack} from "svelte";
import {popupRef} from "./primitives/popup-dom.svelte.js";
let props=$props();
let { open, pick } = $derived(props);
const armed = popupRef(false);
const outcome = {get current(){return props;}};
const alive = popupRef(true);
$effect(() => {  return untrack(() => {
        alive.current = true;
        return () => { alive.current = false; };
    }); });
let hookInput0 = $derived(open);
let hookInput1 = $derived(pick);
$effect(() => { void hookInput0; void hookInput1; return untrack(() => {
        if (!open) {
            armed.current = false;
            return;
        }
        if (armed.current)
            return;
        armed.current = true;
        pick().then((path) => {
            if (!alive.current)
                return;
            if (path === null)
                outcome.current.onCancel();
            else
                outcome.current.onPicked(path);
        }, (reason) => {
            if (!alive.current)
                return;
            outcome.current.onError(reason instanceof Error ? reason.message : String(reason));
        });
    }); });

</script>


