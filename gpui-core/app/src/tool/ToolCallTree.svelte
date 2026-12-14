<!-- Port of ToolCallTree (packages/client/ui-tool/src/client/tool/ToolCallTree.tsx:255-285): the `tool-call` Chat node.
     Renders one root Tool call and its recursive children through the same atomic keyed dispatch
     (`tool.call.toolview`); unclaimed and Auto-denied calls render GenericToolCard. Props: the Chat node owner (`node`,
     `cwd`, `openFile`, `inspectCall`, `loadImage`, `useDisclosure`), the entry's child-slot share (`renderSlot`), its
     locale seat (`t`), the injected `useHostInfo` hook and `resolveFilePath`, the root `useContextMenu` and the Session
     scope's `sessionId`. -->
<script module>
  const selectHome = info => info.home;
</script>
<script>
  import ToolCallBranch from './tree/ToolCallBranch.svelte';
  import GenericToolCard from './toolviews/GenericToolCard.svelte';
  let {renderSlot, node, cwd, openFile, inspectCall, loadImage, useDisclosure, useHostInfo, t, useContextMenu, sessionId, resolveFilePath} = $props();
  const getTriggerProps = $derived(useContextMenu().getTriggerProps);
  const getFileTriggerProps = $derived(path => getTriggerProps(() => ({kind:'file', value:{sessionId, path:resolveFilePath(path)}})));
  const home = $derived(useHostInfo(selectHome));
</script>
{#snippet renderFallback(owner)}<GenericToolCard {...owner} {t} {getFileTriggerProps} />{/snippet}
<ToolCallBranch {renderSlot} block={node.data.root} {cwd} {home} {openFile} {renderFallback} {inspectCall} {useDisclosure} {loadImage} {t} />
