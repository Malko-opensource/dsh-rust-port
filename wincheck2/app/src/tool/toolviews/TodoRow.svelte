<!-- Port of TodoRow (packages/client/ui-tool/src/client/tool/toolviews/todo-row.tsx:21-80): summarizes a plan update
     without presenting a cancelled call as completed. The summary is split at the ellipsis boundary: its text
     truncates, while the parallel-active count (the suffix) must not. -->
<script module>
  import {planSummary} from '../../ported/packages/client/ui-tool/src/client/tool/toolviews/plan-summary.ts';
  function isItem(value) {
    return typeof value === 'object' && value !== null;
  }
  function summarize(argsRaw, t) {
    if (argsRaw === null) return null;
    let parsed;
    try {
      parsed = JSON.parse(argsRaw);
    } catch {
      // Mid-stream truncation or malformed model JSON: fall back to the generic summary.
      return null;
    }
    // Valid JSON with invalid todo fields (null root, non-array todos, null items — a rejected tool/call retains such
    // args verbatim): same generic fallback.
    if (typeof parsed !== 'object' || parsed === null) return null;
    const todos = parsed.todos;
    if (!Array.isArray(todos) || !todos.every(isItem)) return null;
    const {done, total, activeContent, activeExtra} = planSummary(todos);
    const head = t('todo.completed', {done, total});
    return {text:activeContent === null ? head : `${head} · ${activeContent}`, extra:activeExtra};
  }
</script>
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {IconChecklistOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {todoDiffModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/todo-diff-model.js';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {toolName, block, inspect, useDisclosure, useTodoHistory, useSession, t} = $props();
  const baseline = $derived(useTodoHistory(snapshot => snapshot?.get(block.callId)));
  const hasMore = $derived(useSession(snapshot => snapshot.hasMore));
  const diff = $derived(todoDiffModel(block, baseline, hasMore, t));
  const model = $derived(toolRowModel(toolName, block));
  const summary = $derived(summarize(model.bodyRaw, t) ?? {text:model.summary, extra:0});
</script>
{#snippet icon()}<IconChecklistOutlineRegular />{/snippet}
<ToolRow {useDisclosure} {t} variant={model.variant} {toolName} {icon} title={t(model.titleKey)} summary={summary.text}
  summarySuffix={[diff?.summary, summary.extra > 0 ? `+${summary.extra}` : null].filter(part => part !== null && part !== undefined).join(' · ') || null}
  bodyRaw={model.bodyRaw} output={model.output} details={diff?.details} errorSummary={model.errorSummary} state={model.state} {inspect} />
