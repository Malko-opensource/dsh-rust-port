<script>
import css from "../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css";
import InspectorCopyButton from "./InspectorCopyButton.svelte";
let {record,t} = $props();
const output = $derived(record.cell.outputDetail);
</script>
{#if output === undefined}{:else}<span class={css.programActions}><InspectorCopyButton text={output} label={t('code.copyOutput')} t={t}></InspectorCopyButton></span>{/if}
