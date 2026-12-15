<!-- Port of ToolCallBranch (packages/client/ui-tool/src/client/tool/ToolCallTree.tsx:188-253): one call's rows — its
     dispatched view and its sub-calls, under a header row when the call runs a program. -->
<script>
  import clsx from 'clsx';
  import ToolCall from './ToolCall.svelte';
  import SubCallList from './SubCallList.svelte';
  import ProgramCallBranch from './ProgramCallBranch.svelte';
  import {callName, toolCallPhase} from './call-phase.js';
  import {classifyTool} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/ToolCallTree.module.css';
  let {renderSlot, block, cwd, home, openFile, renderFallback, inspectCall, loadImage, useDisclosure, t} = $props();
  const call = $derived(toolCallPhase(block));
  const callId = $derived(block.callId);
  const toolName = $derived(callName(call));
</script>
{#snippet view()}<ToolCall {renderSlot} {callId} {toolName} {call} {openFile} {renderFallback} {cwd} {home} {inspectCall} {useDisclosure} {loadImage} />{/snippet}
{#snippet subCallRows()}<SubCallList {renderSlot} subCalls={block.subCalls} {cwd} {home} {openFile} {renderFallback} {inspectCall} {useDisclosure}
  {loadImage} {t} />{/snippet}
{#snippet programBody()}<div class={clsx(css.nested, css.rows)}>{@render view()}{#if block.subCalls.length > 0}{@render subCallRows()}{/if}</div>{/snippet}
<div class={css.callRow} data-chat-anchor-key={`call:${callId}`} data-chat-call-id={callId}>{#if classifyTool(toolName) === 'code'}<ProgramCallBranch
  {toolName} {block} {useDisclosure} {t} {renderSlot} {openFile} {renderFallback} {cwd} {home} {inspectCall} {loadImage} children={programBody} />{:else}{@render view()}{#if block.subCalls.length > 0}<div
  class={css.nested}>{@render subCallRows()}</div>{/if}{/if}</div>
