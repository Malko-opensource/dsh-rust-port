<!-- Port of FileMutationRow (packages/client/ui-tool/src/client/tool/toolviews/file-mutation-row.tsx:33-68): the path and
     decoded input size through preparation, execution, and settlement, with the applied diff available once the call
     settles. -->
<script module>
  const CONTENT_FIELDS = ['content', 'old_string', 'new_string'];
  const KILOBYTE = 1024;
  /** Kilobytes of decoded input at every stage; null before any content field arrives. */
  function contentKilobytes(block) {
    const {args} = block;
    const open = CONTENT_FIELDS.find(key => args.has(key) && !args.complete(key));
    const completed = CONTENT_FIELDS.reduce((total, key) => key !== open && args.complete(key)
      ? total + (args.stringLength(key, {step:KILOBYTE}) ?? 0) : total, 0);
    if (open === undefined) {
      return CONTENT_FIELDS.some(key => args.has(key)) ? Math.ceil(completed / KILOBYTE) : null;
    }
    const chars = completed + (args.stringLength(open, {step:KILOBYTE, offset:completed}) ?? 0);
    return Math.ceil(chars / KILOBYTE);
  }
</script>
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {IconEditOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {diffCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/diff-card-model.js';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {toolName, block, cwd, home, openFile, useContextMenu, sessionId, resolveFilePath, inspect, useDisclosure, t} = $props();
  const getTriggerProps = $derived(useContextMenu().getTriggerProps);
  const model = $derived(toolRowModel(toolName, block, cwd, home));
  const path = $derived(model.filePath);
  const diff = $derived(diffCardModel(block));
  const kilobytes = $derived(contentKilobytes(block));
  const size = $derived(kilobytes === null ? null : t('tool.preparing.content', {kilobytes}));
</script>
{#snippet icon()}<IconEditOutlineRegular size={14} />{/snippet}
<ToolRow fileContextMenuProps={getTriggerProps(path === undefined ? undefined : () => ({kind:'file', value:{sessionId, path:resolveFilePath(path)}}))}
  {useDisclosure} {t} variant={model.variant} {toolName} {icon} title={t(model.titleKey)} summary={model.summary}
  summarySuffix={size !== null && model.summary !== '' ? size : undefined} output={model.output} errorSummary={model.errorSummary} {diff}
  state={model.state} filePath={model.filePath} fileTargets={model.fileTargets}
  fileTargetContextMenuProps={target => getTriggerProps(() => ({kind:'file', value:{sessionId, path:resolveFilePath(target)}}))}
  onOpenFile={openFile} {inspect} />
