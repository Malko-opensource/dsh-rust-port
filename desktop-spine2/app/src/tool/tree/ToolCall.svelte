<!-- Port of ToolCall (packages/client/ui-tool/src/client/tool/ToolCallTree.tsx:22-56): one atomic call dispatched through
     the Tool-owned keyed slot `tool.call.toolview` by its wire name; an Auto-denied settled call and an unclaimed name
     render the fallback (`renderFallback`, a snippet taking the owner). -->
<script>
  import ForwardSlot from '../../ForwardSlot.svelte';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {renderSlot, callId, toolName, call, openFile, renderFallback, cwd, home, inspectCall, loadImage, useDisclosure} = $props();
  const owner = $derived({
    callId,
    toolName,
    ...call,
    openFile,
    cwd,
    home,
    loadImage,
    useDisclosure,
    inspect:inspectCall === undefined ? undefined : () => { inspectCall(callId); },
  });
  const autoReviewDenied = $derived(call.phase === 'result' && toolRowModel(toolName, call.block).autoReviewDenial !== null);
</script>
{#snippet fallback()}{@render renderFallback(owner)}{/snippet}
{#if autoReviewDenied}{@render fallback()}{:else}<ForwardSlot request={renderSlot('tool.call.toolview', owner, {entryKey:toolName, fallback})} />{/if}
