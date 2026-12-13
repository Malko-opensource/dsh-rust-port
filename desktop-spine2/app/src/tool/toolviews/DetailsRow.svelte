<!-- Port of DetailsRow (packages/client/ui-tool/src/client/tool/toolviews/details-row.tsx:62-99): recorded entities,
     receipts, and report fields presented in the existing expandable row, with structured details or generic
     input/output. -->
<script module>
  import {
    IconAgentPresetOutlineRegular, IconBranchOutlineRegular, IconChecklistOutlineRegular, IconClockOutlineRegular, IconCodeOutlineRegular,
    IconCordisPluginOutlineRegular, IconGoalOutlineRegular, IconSearchOutlineRegular, IconUsersOutlineRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  const LSP_TITLE_KEYS = {
    goToDefinition:'tool.title.findDefinition',
    findReferences:'tool.title.findReferences',
    goToImplementation:'tool.title.findImplementation',
    hover:'tool.title.hoverSymbol',
  };
  /** Agent delegation, discovery, and coordination share the two-person icon. */
  const AGENT_TOOLS = new Set(['subagent', 'subagent_fork', 'list_subagent_models', 'spawn_teammate', 'list_agents', 'send_message',
    'session_send_message', 'interrupt_agent', 'wait_agent']);
  /** The leading icon and its size (undefined: the icon's own default). */
  function detailIcon(toolName) {
    if (AGENT_TOOLS.has(toolName)) return [IconUsersOutlineRegular, 14];
    if (toolName.startsWith('schedule_')) return [IconClockOutlineRegular, 14];
    if (toolName.endsWith('_goal')) return [IconGoalOutlineRegular, 14];
    if (toolName.startsWith('cordis_')) return [IconCordisPluginOutlineRegular, undefined];
    if (toolName.startsWith('terminal_')) return [IconCodeOutlineRegular, 14];
    if (toolName.startsWith('session_') || toolName === 'lsp') return [IconSearchOutlineRegular, 14];
    if (toolName.startsWith('job_') || toolName.startsWith('team_task_')) return [IconChecklistOutlineRegular, undefined];
    if (toolName === 'workflow' || toolName === 'ralph') return [IconBranchOutlineRegular, 14];
    return [IconAgentPresetOutlineRegular, 14];
  }
  /** Read the streamed description directly; old complete calls may use their prompt instead. */
  function subagentSummary(block) {
    const description = block.args.text('description')?.trimStart();
    if (description) return description.split(/\r?\n/u, 1)[0] ?? '';
    if (!('kind' in block) && block.phase === 'preparing') return '';
    return block.args.text('prompt')?.trimStart().split(/\r?\n/u, 1)[0] ?? '';
  }
</script>
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {detailsCardModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/details-card-model.js';
  import {parsedToolCall} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/raw-tool-call.js';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {toolName, block, cwd, home, openFile, inspect, useDisclosure, t} = $props();
  const model = $derived(toolRowModel(toolName, block, cwd, home));
  const taskSummary = $derived(toolName === 'subagent' || toolName === 'subagent_fork' ? subagentSummary(block) : undefined);
  // The original reads document.documentElement.lang on every render (details-row.tsx:56), so a new translator after a
  // language switch reformats dates. The document attribute is not reactive here: read it inside the computation that
  // reruns when `block` or `t` changes.
  const details = $derived.by(() => {
    const locale = document.documentElement.lang;
    const result = detailsCardModel(block, t, locale);
    return result !== null && taskSummary !== undefined ? {...result, summary:taskSummary, expandedSummary:taskSummary} : result;
  });
  const operation = $derived(toolName === 'lsp' ? parsedToolCall(block)?.args.operation : undefined);
  const titleKey = $derived(typeof operation === 'string' && Object.hasOwn(LSP_TITLE_KEYS, operation)
    ? LSP_TITLE_KEYS[operation]
    : toolName === 'cordis_inspect'
      ? parsedToolCall(block)?.args.query === undefined ? 'tool.title.inspectProviders' : 'tool.title.queryRuntime'
      : model.titleKey);
  const isWait = $derived(toolName === 'wait_agent');
  const [Icon, iconSize] = $derived(detailIcon(toolName));
</script>
{#snippet icon()}{#if iconSize === undefined}<Icon />{:else}<Icon size={iconSize} />{/if}{/snippet}
<ToolRow {useDisclosure} {t} variant={model.variant} {toolName} {icon} title={isWait ? details?.summary ?? t(titleKey) : t(titleKey)}
  summary={isWait ? '' : taskSummary ?? details?.summary ?? details?.items[0]?.title ?? details?.empty ?? model.summary} {details}
  bodyRaw={model.bodyRaw} output={model.output} errorSummary={model.errorSummary} state={model.state} {inspect} onOpenFile={openFile} />
