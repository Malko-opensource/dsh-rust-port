<!-- Port of ProgramCallBranch (packages/client/ui-tool/src/client/tool/ToolCallTree.tsx:141-186): a program call's row
     and, while the program runs and that row is closed, one row for the sub-call it is running or ran last. The row's
     expanded body is `children`. -->
<script>
  import {untrack} from 'svelte';
  import ProgramCallRow from '../components/ProgramCallRow.svelte';
  import CurrentSubCall from './CurrentSubCall.svelte';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {toolName, block, renderSlot, cwd, home, openFile, renderFallback, inspectCall, loadImage, useDisclosure, t, children} = $props();
  const disclosure = untrack(() => useDisclosure());
  const expanded = $derived(disclosure.expanded);
  const toggle = () => disclosure.toggle();
  const state = $derived(toolRowModel(toolName, block).state);
  // The sub-call under a running, closed row: the last one started that has not settled. Between two sub-calls it is
  // the last one started, so the rows below do not shift.
  const currentSubCall = $derived(state === 'running' && !expanded
    ? block.subCalls.findLast(child => !('kind' in child)) ?? block.subCalls.at(-1)
    : undefined);
</script>
<ProgramCallRow {toolName} {block} {expanded} onToggle={toggle} {t} {children} />{#if currentSubCall !== undefined}<CurrentSubCall {renderSlot}
  block={currentSubCall} {openFile} {renderFallback} {cwd} {home} {inspectCall} {useDisclosure} {loadImage} />{/if}
