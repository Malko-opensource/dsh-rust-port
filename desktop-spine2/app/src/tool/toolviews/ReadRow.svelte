<!-- Port of ReadRow (packages/client/ui-tool/src/client/tool/toolviews/read-row.tsx:17-24): lets users expand a completed
     read result and open its reported path at the line the call started from. -->
<script>
  import ReadFamilyRow from './ReadFamilyRow.svelte';
  import {readCallLine, readCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/read-card-model.js';
  let props = $props();
  const getTriggerProps = $derived(props.useContextMenu().getTriggerProps);
  const card = $derived({read:readCardModel(props.block, props.cwd, props.home), filePathLine:readCallLine(props.block)});
</script>
<ReadFamilyRow {props} {card} {getTriggerProps} />
