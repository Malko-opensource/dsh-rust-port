<script>
  import {onDestroy} from 'svelte';
  import * as locales from '../ported/packages/client/ui-conversation/src/client/locales.ts';
  import css from '../ported/packages/client/ui-conversation/src/client/queue/QueueDock.module.css';
  import FileTypeIcon from '../primitives/FileTypeIcon.svelte';
  import {IconQueueOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';

  let {rows, running, language, loadImage, updateQueue} = $props();
  const words = $derived(locales[language] ?? locales.en);
  const listId = 'queue-' + crypto.randomUUID();
  const t = (key, values) => (words[key] ?? locales.en[key] ?? key)
    .replace(/\{(\w+)\}/g, (token, name) => values && name in values ? String(values[name]) : token);
  let collapsed = $state(true);
  let editing = $state();
  let busy = $state();
  let error = $state('');
  let alive = true;
  onDestroy(() => { alive = false; });

  const visible = $derived(rows.length === 1 || !collapsed);
  $effect(() => {
    if (editing && !rows.some(row => row.id === editing.id)) editing = undefined;
  });

  function plainText(content) {
    return content.filter(block => block.type === 'text').map(block => block.text).join('\n');
  }

  async function apply(id, action) {
    if (busy !== undefined) return;
    busy = id;
    error = '';
    try {
      const result = await updateQueue(id, action);
      if (!alive) return;
      if (!result.ok) {
        error = t('queue.' + action.kind + 'Failed');
        return;
      }
      if (editing?.id === id) editing = undefined;
    } catch {
      if (alive) error = t('queue.' + action.kind + 'Failed');
    } finally {
      if (alive) busy = undefined;
    }
  }

  function save() {
    if (!editing) return;
    const text = editing.text.trim();
    if (text) void apply(editing.id, {kind:'edit', content:[{type:'text', text}]});
  }

  function editKey(event) {
    if (event.isComposing) return;
    if (event.key === 'Escape' && busy === undefined) {
      event.preventDefault();
      editing = undefined;
    } else if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      save();
    }
  }
</script>

{#if rows.length || error}
  <div class={css.dock} data-queue-dock>
    <div class={css.panel}>
      {#if rows.length > 1}
        <button class={css.header} type="button" aria-expanded={visible} aria-controls={listId}
          onclick={() => { collapsed = !collapsed; }}>
          <span class={css.lead} aria-hidden="true"><IconQueueOutlineRegular /></span>
          <span class={css.count}>{t('queue.count', {n:rows.length})}</span>
          <span class={css.chevron} aria-hidden="true">{visible ? '▴' : '▾'}</span>
        </button>
      {/if}
      <ul id={listId} class={css.list} hidden={!visible}>
        {#each rows as row (row.id)}
          {@const content = row.content ?? []}
          {@const editAllowed = content.every(block => block.type === 'text')}
          <li class={css.row}>
            {#if rows.length === 1}
              <span class={css.lead} aria-hidden="true"><IconQueueOutlineRegular /></span>
            {/if}
            {#if editing?.id === row.id}
              <textarea aria-label={t('queue.edit')} class={css.preview} rows="2" bind:value={editing.text}
                readonly={busy !== undefined} onkeydown={editKey}></textarea>
            {:else}
              {#if content.some(block => block.type === 'image' || block.type === 'file')}
                <span class={css.attachments}>
                  {#each content as block}
                    {#if block.type === 'image' && block.attachment}
                      {#await loadImage?.(block.attachment) then source}
                        {#if source}<img class={css.thumb} src={source} alt={t('queue.image')} />
                        {:else}<span class={css.thumb} aria-hidden="true"></span>{/if}
                      {:catch}<span class={css.thumb} aria-hidden="true"></span>{/await}
                    {:else if block.type === 'file' && block.attachment}
                      <span class={css.file} aria-label={t('queue.file', {name:block.attachment.name})} title={block.attachment.name}>
                        <span class={css.fileIcon} aria-hidden="true"><FileTypeIcon path={block.attachment.name} size={16} /></span>
                        <span class={css.fileName}>{block.attachment.name}</span>
                      </span>
                    {/if}
                  {/each}
                </span>
              {/if}
              <span class={css.preview}>{plainText(content).replace(/\s+/g, ' ').trim()}</span>
            {/if}
            <div class={css.actions}>
              {#if editing?.id === row.id}
                <button class={css.action} type="button" aria-label={t('queue.save')} title={t('queue.save')}
                  disabled={busy !== undefined || !editing.text.trim()} onclick={save}>✓</button>
                <button class={css.action} type="button" aria-label={t('queue.cancelEdit')} title={t('queue.cancelEdit')}
                  disabled={busy !== undefined} onclick={() => { editing = undefined; }}>×</button>
              {:else}
                <button class={css.action} type="button" aria-label={t('queue.edit')}
                  title={t(editAllowed ? 'queue.edit' : 'queue.edit.unsupported')} disabled={busy !== undefined || !editAllowed}
                  onclick={() => { error = ''; editing = {id:row.id, text:plainText(content)}; }}>✎</button>
                <button class={css.action} type="button" aria-label={t('queue.remove')} title={t('queue.remove')}
                  disabled={busy !== undefined} onclick={() => void apply(row.id,{kind:'remove'})}>×</button>
                <button class={css.action} type="button" aria-label={t('queue.steer')}
                  title={t(running ? 'queue.steer' : 'queue.steer.unavailable')} disabled={busy !== undefined || !running}
                  onclick={() => void apply(row.id,{kind:'steer'})}>↑</button>
              {/if}
            </div>
          </li>
        {/each}
      </ul>
      {#if error}<p role="alert">{error}</p>{/if}
    </div>
  </div>
{/if}

<style>
  textarea { font:inherit; color:inherit; background:transparent; }
</style>
