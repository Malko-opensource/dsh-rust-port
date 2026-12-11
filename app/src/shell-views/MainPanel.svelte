<script>
import css from "../ported/packages/client/ui-layout/src/client/AppFrame.module.css";
import ForwardSlot from "../ForwardSlot.svelte";
let { usePanelInfo, renderSlot }=$props();
let panelId = $derived(usePanelInfo(info => info.activePanelId));

</script>

<div class={css.mainPanel} data-global-panel={panelId !== null || undefined}><ForwardSlot request={renderSlot('main', {}, {entryKey: panelId ?? 'conversation'})} /></div>
