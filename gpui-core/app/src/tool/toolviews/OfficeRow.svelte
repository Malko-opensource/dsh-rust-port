<!-- Port of OfficeRow (packages/client/ui-tool/src/client/tool/toolviews/office-row.tsx:24-56): an Office call with
     input-path navigation and its result text. Links target the input, not the temporary output; rendered page images
     reach the model but are not displayed. -->
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {IconBrowseOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {extractTextContent} from '../../transcript-prompts/text.js';
  import {officeRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/office-card-model.js';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {toolName, block, cwd, home, openFile, resolveFilePath, sessionId, inspect, useDisclosure, useContextMenu, t} = $props();
  const getTriggerProps = $derived(useContextMenu().getTriggerProps);
  const office = $derived(officeRowModel(toolName, block, cwd, home));
  const row = $derived(toolRowModel(toolName, block, cwd, home));
  // Image blocks flatten to JSON attachment references, so a settled result with only images shows no body.
  const output = $derived('kind' in block ? extractTextContent(block.content, {separator:'\n'}) || null : row.output);
  const path = $derived(office.filePath);
</script>
{#snippet icon()}<IconBrowseOutlineRegular size={14} />{/snippet}
<ToolRow fileContextMenuProps={getTriggerProps(path === undefined ? undefined : () => ({kind:'file', value:{sessionId, path:resolveFilePath(path)}}))}
  {useDisclosure} {t} variant="read" {toolName} {icon} title={t(office.titleKey)} summary={office.summary} bodyRaw={null} {output}
  errorSummary={row.errorSummary} state={row.state} filePath={path} onOpenFile={openFile} {inspect} />
