<!-- Port of readFamilyRow (packages/client/ui-tool/src/client/tool/toolviews/read-family-row.tsx:40-70): the shared
     assembly of the read-family rows (`read`, `read_image`). Both rows are the same single-file card row: the browse
     icon in the shared ToolRow chrome, the args-derived summary as an openable host path, no args body (the path link
     is the only args interaction), and one result-side card as the collapsed-by-default body. `card` is the ToolRow card
     material the row owns (`read` + `filePathLine`, or `image` + `renderSlot` + `loadImage`); `getTriggerProps` the
     ordinary menu bindings supplied by the toolview Slot. -->
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {IconBrowseOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {props, card, getTriggerProps} = $props();
  const {toolName, block, cwd, home, openFile, resolveFilePath, sessionId, inspect, useDisclosure, t} = $derived(props);
  const model = $derived(toolRowModel(toolName, block, cwd, home));
  const path = $derived(model.filePath);
</script>
{#snippet icon()}<IconBrowseOutlineRegular size={14} />{/snippet}
<ToolRow fileContextMenuProps={getTriggerProps(path === undefined ? undefined : () => ({kind:'file', value:{sessionId, path:resolveFilePath(path),
  ...(card.filePathLine === undefined ? {} : {line:card.filePathLine})}}))} {useDisclosure} {t} variant={model.variant} {toolName} {icon}
  title={t(model.titleKey)} summary={model.summary} bodyRaw={null} output={model.output} errorSummary={model.errorSummary} {...card}
  state={model.state} filePath={model.filePath} onOpenFile={openFile} {inspect} />
