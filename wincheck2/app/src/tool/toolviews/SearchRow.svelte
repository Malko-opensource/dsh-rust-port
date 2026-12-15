<!-- Port of SearchRow (packages/client/ui-tool/src/client/tool/toolviews/search-row.tsx:18-42): lets users expand grep or
     glob results and recover capped searches. -->
<script module>
  const SEARCH_TITLE_KEYS = {grep:'tool.title.grep', glob:'tool.title.glob'};
</script>
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {IconSearchOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {searchCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/search-card-model.js';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {toolName, block, inspect, useDisclosure, t} = $props();
  const model = $derived(toolRowModel(toolName, block));
  const search = $derived(searchCardModel(block));
</script>
{#snippet icon()}<IconSearchOutlineRegular size={14} />{/snippet}
<!-- ToolRow ignores output when a structured card is present; otherwise it preserves the generic fallback for errors
     and legacy results. -->
<ToolRow {useDisclosure} {t} variant={model.variant} {toolName} {icon}
  title={t(toolName === 'grep' ? SEARCH_TITLE_KEYS.grep : toolName === 'glob' ? SEARCH_TITLE_KEYS.glob : model.titleKey)} summary={model.summary}
  output={model.output} errorSummary={model.errorSummary} {search} state={model.state} {inspect} />
