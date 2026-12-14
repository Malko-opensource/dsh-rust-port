<script>
  import {onMount} from 'svelte';
  import * as locales from '../ported/packages/client/ui-model-selection/src/client/locales.ts';

  let {language, current, readCatalog, selectModel, onSelected} = $props();
  let catalog = $state.raw();
  let loading = $state(true);
  let changing = $state(false);
  let error = $state('');
  let alive = false;
  const words = $derived(locales[language] ?? locales.en);
  const t = (key, values) => (words[key] ?? locales.en[key] ?? key)
    .replace(/\{(\w+)\}/g, (token, name) => values && name in values ? String(values[name]) : token);
  const effective = $derived(current ?? catalog?.default);
  const activeModel = $derived(catalog?.groups.find(group => group.id === effective?.provider)
    ?.models.find(model => model.id === effective?.model));
  const selectionKey = (provider, model) => JSON.stringify([provider, model]);
  const selectedKey = $derived(activeModel ? selectionKey(effective.provider, effective.model) : '');

  async function load() {
    loading = true;
    error = '';
    try {
      const result = await readCatalog();
      if (!alive) return;
      if (!result.ok) throw result.error;
      catalog = result.value;
    } catch (reason) {
      if (alive) error = t('option.loadError', {message:reason?.message ?? String(reason)});
    } finally {
      if (alive) loading = false;
    }
  }

  onMount(() => {
    alive = true;
    void load();
    return () => { alive = false; };
  });

  async function select(choice) {
    if (changing) return;
    changing = true;
    error = '';
    try {
      const result = await selectModel(choice);
      if (!alive) return;
      if (!result.ok) throw result.error;
      onSelected(result.value.selected);
    } catch (reason) {
      if (alive) error = t('error.action', {message:reason?.message ?? String(reason)});
    } finally {
      if (alive) changing = false;
    }
  }

  function chooseModel(event) {
    const key = event.currentTarget.value;
    event.currentTarget.value = selectedKey;
    if (!key) return;
    const [provider, model] = JSON.parse(key);
    if (key !== selectedKey) void select({provider,model});
  }

  function chooseEffort(event) {
    const reasoningEffort = event.currentTarget.value;
    event.currentTarget.value = effective.reasoningEffort ?? '';
    void select({
      provider:effective.provider, model:effective.model,
      ...(reasoningEffort ? {reasoningEffort} : {}),
    });
  }
</script>

{#if loading}
  <small role="status">{t('trigger.loading')}</small>
{:else if catalog}
  {#if catalog.groups.length}
    <select aria-label={t('trigger.selectAria')} value={selectedKey} disabled={changing} onchange={chooseModel}>
      <option value="" disabled>{t('trigger.fallback')}</option>
      {#each catalog.groups as group (group.id)}
        <optgroup label={group.name}>
          {#each group.models as model (model.id)}
            <option value={selectionKey(group.id,model.id)}>{model.name}</option>
          {/each}
        </optgroup>
      {/each}
    </select>
    {#if activeModel?.reasoning?.efforts.length}
      <select aria-label={t('menu.effort')} value={effective.reasoningEffort ?? ''} disabled={changing} onchange={chooseEffort}>
        <option value="">{t('effort.providerDefault')}</option>
        {#each activeModel.reasoning.efforts as effort (effort.id)}
          <option value={effort.id}>{effort.name}</option>
        {/each}
      </select>
    {/if}
  {:else}
    <small>{t('empty.models')}</small>
  {/if}
{/if}
{#if error}
  <small role="alert">{error}</small>
  {#if !catalog && !loading}<button type="button" onclick={() => void load()}>{t('action.reload')}</button>{/if}
{/if}
