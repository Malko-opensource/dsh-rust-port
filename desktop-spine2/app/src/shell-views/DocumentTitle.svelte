<script>
import {untrack} from "svelte";
let { useSessions, usePanelInfo, productTitle }=$props();
let showSessionTitle = $derived(usePanelInfo(info => info.activePanelId === null));
let title = $derived(useSessions((state) => {
        const current = Object.values(state.byId)
            .find(session => (session.retainedBy.mainView ?? 0) > 0)?.id;
        return !showSessionTitle || current === undefined ? undefined : state.byId[current]?.title;
    }));
let hookInput0 = $derived(productTitle);
let hookInput1 = $derived(title);
$effect(() => { void hookInput0; void hookInput1; return untrack(() => {
        document.title = title === undefined ? productTitle : `${title} — ${productTitle}`;
        return () => { document.title = productTitle; };
    }); });

</script>


