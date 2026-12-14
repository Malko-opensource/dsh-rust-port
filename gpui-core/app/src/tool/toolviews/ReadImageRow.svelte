<!-- Port of ReadImageRow (packages/client/ui-tool/src/client/tool/toolviews/read-image-row.tsx:33-41): the read-family
     chrome with the durably committed image as the row's collapsed-by-default card body, rendered through the
     `tool.call.images` slot this entry declares. Claiming the `read_image` key suppresses the generic fallback for every
     read_image result, so a running call, a refusal and a cancelled call settle without an `image` card and the row
     falls back to its text body. -->
<script>
  import ReadFamilyRow from './ReadFamilyRow.svelte';
  import {imageCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/image-card-model.js';
  let props = $props();
  const getTriggerProps = $derived(props.useContextMenu().getTriggerProps);
  const card = $derived({image:imageCardModel(props.block), renderSlot:props.renderSlot, loadImage:props.loadImage});
</script>
<ReadFamilyRow {props} {card} {getTriggerProps} />
