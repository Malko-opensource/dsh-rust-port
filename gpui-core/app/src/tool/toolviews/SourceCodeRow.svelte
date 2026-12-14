<!-- Port of SourceCodeRow (packages/client/ui-tool/src/client/tool/toolviews/source-code-row.tsx:12-29): a program call's
     source code and output; the program call's header row shows its description. -->
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {IconCodeOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {formatResultImage, toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {toolName, block, inspect, useDisclosure, t} = $props();
  const model = $derived(toolRowModel(toolName, block, undefined, undefined, image => formatResultImage(image, t)));
</script>
{#snippet icon()}<IconCodeOutlineRegular size={14} />{/snippet}
<ToolRow {useDisclosure} {t} variant={model.variant} {toolName} {icon} title={t(model.titleKey)} summary="" bodyRaw={model.bodyRaw}
  output={model.output} errorSummary={model.errorSummary} state={model.state} {inspect} />
