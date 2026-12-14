<script>
// Port of ViewerModelSeat (viewer-model.tsx): the Session's model and reasoning effort, stated, never selectable.
import { untrack } from 'svelte';
import { snapshot } from '../../sidebar-snapshot.js';
import ViewerSeat from './ViewerSeat.svelte';
let { selection, catalog, t } = $props();

/** Display names and effort names keyed by provider/model route. */
function catalogNames(groups) {
  const models = new Map();
  const efforts = new Map();
  for (const group of groups) {
    for (const model of group.models) {
      const route = `${group.id}/${model.id}`;
      models.set(route, model.name);
      if (model.reasoning !== undefined) efforts.set(route, new Map(model.reasoning.efforts.map(level => [level.id, level.name])));
    }
  }
  return { models, efforts };
}
function catalogReasoning(groups) {
  const reasoning = new Map();
  for (const group of groups) for (const model of group.models) {
    if (model.reasoning !== undefined) reasoning.set(`${group.id}/${model.id}`, model.reasoning);
  }
  return reasoning;
}
function effortLabel(model, names, reasoning) {
  const route = `${model.provider}/${model.model}`;
  const effort = model.reasoningEffort ?? reasoning.get(route)?.defaultEffort;
  if (effort === undefined) return undefined;
  return names.efforts.get(route)?.get(effort) ?? effort;
}

const fold = $derived(selection === undefined ? undefined : snapshot(selection));
let names = $state.raw();
let reasoning = $state.raw();
let fallback = $state.raw();
$effect(() => {
  const read = catalog;
  let cancelled = false;
  void untrack(() => read())
    .then((value) => {
      if (cancelled || value === undefined) return;
      names = catalogNames(value.groups);
      reasoning = catalogReasoning(value.groups);
      fallback = value.default;
    })
    .catch(() => { /* an unreadable catalog leaves the model id stated */ });
  return () => { cancelled = true; };
});
const model = $derived(fold?.next ?? fallback);
const value = $derived.by(() => {
  if (model === undefined) return '';
  const route = `${model.provider}/${model.model}`;
  const effort = names === undefined || reasoning === undefined ? model.reasoningEffort : effortLabel(model, names, reasoning);
  return [names?.models.get(route) ?? model.model, effort].filter(part => part !== undefined).join(' · ');
});
</script>
{#if model !== undefined}<ViewerSeat kind="model" {value} title={t('viewer.model.title')} note={t('viewer.model.locked')} readOnly />{/if}
