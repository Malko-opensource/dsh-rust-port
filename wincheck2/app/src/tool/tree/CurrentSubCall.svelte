<!-- Port of CurrentSubCall (packages/client/ui-tool/src/client/tool/ToolCallTree.tsx:58-74): the row of one sub-call
     shown under its collapsed, running program call. The row is inert, so it neither opens nor takes focus and
     assistive technology skips it; its container is one row high whatever the dispatched view renders. -->
<script>
  import clsx from 'clsx';
  import ToolCall from './ToolCall.svelte';
  import {callName, toolCallPhase} from './call-phase.js';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/ToolCallTree.module.css';
  let {block, ...dispatch} = $props();
  const call = $derived(toolCallPhase(block));
</script>
<div class={clsx(css.nested, css.currentSubCall)} data-current-subcall={block.callId} inert><ToolCall {...dispatch} callId={block.callId}
  toolName={callName(call)} {call} /></div>
