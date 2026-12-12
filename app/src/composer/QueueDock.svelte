<!-- Port of QueueDock (packages/client/ui-conversation/src/client/queue/QueueDock.tsx:106-391): the
     `conversation.input.dock` entry 'queue' (order 20). One item renders directly; several default to a collapsible count
     header; an empty queue renders nothing. Local queued submissions show sending status and disabled actions until
     their Host queue rows arrive. Rows read the `inbox` projection and the Session snapshot; the queue operations,
     notices and image loader are the entry's injected face (QueueDock.tsx:403-412). The row preview renders the
     `conversation.user.text` Factory; without a slot environment (the product composer outside the slot system) or
     without that Factory, the preview is the collapsed, trimmed plain text the Factory's facts ask for. -->
<script>
  import {getContext} from 'svelte';
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import InlineEditor from '../primitives/InlineEditor.svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import FileTypeIcon from '../primitives/FileTypeIcon.svelte';
  import {slotEnvironment} from '../slot-elements.js';
  import {fileSizeText} from '../ported/packages/client/ui-primitives/src/client/file-size.ts';
  import {
    IconCheckOutlineRegular, IconChevronDownOutlineRegular, IconChevronUpOutlineRegular, IconCloseOutlineRegular,
    IconEditOutlineRegular, IconQueueOutlineRegular, IconSendOutlineRegular, IconTrashOutlineRegular,
  } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-conversation/src/client/queue/QueueDock.module.css';

  let {useSession, useProjection, updateQueue, notify, loadImage, renderFactorySlot, t} = $props();
  const environment = getContext(slotEnvironment);
  const EMPTY_QUEUE = [];
  const QUEUE_TEXT_FACTS = {collapseWhitespace:true, trimWhitespace:true};
  const listId = $props.id();

  function extractTextContent(content) {
    return content.filter(block => block.type === 'text').map(block => block.text).join('');
  }
  function textOf(content) {
    if (!content.every(block => block.type === 'text')) return null;
    return extractTextContent(content);
  }
  function queueAttachments(content) {
    const attachments = [];
    for (const block of content) {
      if (block.type === 'image' && block.attachment !== undefined) attachments.push({type:'image', attachment:block.attachment});
      if (block.type === 'file' && block.attachment !== undefined) attachments.push({type:'file', attachment:block.attachment});
    }
    return attachments;
  }
  const plain = text => text.replace(/\s+/g, ' ').trim();

  const inbox = $derived(useProjection('inbox'));
  const pendingSubmissions = $derived(useSession(s => s.pendingSubmissions));
  const queue = $derived.by(() => {
    const rows = inbox?.['next-turn'] ?? EMPTY_QUEUE;
    const inChat = new Set(pendingSubmissions.filter(item => item.placement === 'transcript').map(item => item.requestId));
    return inChat.size === 0 ? rows : rows.filter(({source}) => (
      source?.kind !== 'user' || !(source && 'rpcId' in source) || !inChat.has(source.rpcId)));
  });
  const pendingQueue = $derived.by(() => {
    const admitted = new Set(queue.flatMap(({source}) => source?.kind === 'user' && 'rpcId' in source ? [source.rpcId] : []));
    return pendingSubmissions.filter(submission => submission.placement === 'queued' && !admitted.has(submission.requestId));
  });
  const rowCount = $derived(queue.length + pendingQueue.length);
  const running = $derived(useSession(s => s.running));
  const queueMutable = $derived(useSession(s => s.subagent === null || s.subagent.address.mode === 'continuable'));
  let editing = $state.raw(null);
  let busy = $state.raw(null);
  let collapsed = $state(true);

  $effect(() => {
    if (rowCount === 0 && !collapsed) collapsed = true;
    if (editing !== null && (!queueMutable || !queue.some(row => row.id === editing.id))) editing = null;
  });

  const interactionActive = $derived(queueMutable && (editing !== null || busy !== null));
  const expanded = $derived(!collapsed || interactionActive);
  const listVisible = $derived(rowCount === 1 || expanded);

  async function applyAction(itemId, action, failure) {
    busy = itemId;
    try {
      await updateQueue(itemId, action);
      return true;
    } catch {
      notify('error', failure);
      return false;
    } finally {
      if (busy === itemId) busy = null;
    }
  }

  async function saveEdit() {
    if (editing === null || editing.text.trim() === '') return;
    if (await applyAction(editing.id, {kind:'edit', content:[{type:'text', text:editing.text}]}, t('queue.editFailed'))) editing = null;
  }
</script>

{#snippet preview(text)}{#if renderFactorySlot && environment}{#snippet fallback()}{plain(text)}{/snippet}<FactoryOutlet
  request={renderFactorySlot('conversation.user.text', {text, facts:QUEUE_TEXT_FACTS, interactive:false, ellipsis:true})} {fallback}
  />{:else}{plain(text)}{/if}{/snippet}
{#snippet queueFile(attachment, label)}<span class={css.file} aria-label={label} title={attachment.name}><span class={css.fileIcon}
  aria-hidden="true"><FileTypeIcon path={attachment.name} size={16} /></span><span class={css.fileName}>{attachment.name}</span><span
  class={css.fileSize}>{fileSizeText(attachment.bytes)}</span></span>{/snippet}
{#snippet action(label, disabled, onclick, icon, title, tooltipDisabled = false)}<Tooltip portal {label} side="bottom" delayMs={500}
  disabled={tooltipDisabled}>{#snippet children(attach, events)}<button type="button" class={css.action} aria-label={label} {title} {disabled}
  use:attach {...events({onclick})}>{@render icon()}</button>{/snippet}</Tooltip>{/snippet}
{#snippet edit()}<IconEditOutlineRegular size={14} />{/snippet}
{#snippet trash()}<IconTrashOutlineRegular size={14} />{/snippet}
{#snippet steer()}<IconSendOutlineRegular />{/snippet}
{#snippet check()}<IconCheckOutlineRegular size={14} />{/snippet}
{#snippet close()}<IconCloseOutlineRegular size={14} />{/snippet}
{#snippet lead()}<span class={css.lead} aria-hidden="true"><IconQueueOutlineRegular /></span>{/snippet}

{#if rowCount !== 0}<div class={css.dock} data-queue-dock=""><div class={css.panel}>{#if rowCount > 1}<button type="button" class={css.header}
  aria-controls={listId} aria-expanded={expanded} disabled={interactionActive} onclick={() => { collapsed = !collapsed; }}>{@render lead()}<span
  class={css.count}>{t('queue.count', {n:rowCount})}</span>{#if !listVisible && pendingQueue.length > 0}<span class={css.status}
  role="status">{t('queue.sending')}</span>{/if}<span class={css.chevron} aria-hidden="true">{#if expanded}<IconChevronDownOutlineRegular
  />{:else}<IconChevronUpOutlineRegular />{/if}</span></button>{/if}<ul id={listId} class={css.list} hidden={!listVisible}>{#if listVisible}{#each queue as row (row.id)}{@const attachments = queueAttachments(row.content)}{@const text = textOf(row.content)}<li
  class={css.row}>{#if rowCount === 1}{@render lead()}{/if}{#if editing?.id === row.id}<InlineEditor value={editing.text} label={t('queue.edit')}
  onChange={value => { editing = {id:row.id, text:value}; }} onSave={() => { void saveEdit(); }} onCancel={() => { editing = null; }}
  />{:else}{#if attachments.length > 0}<span class={css.attachments}>{#each attachments as item, index (item.type === 'image' ? item.attachment.attachmentId + ':' + index : item.attachment.attachmentId + ':' + item.attachment.name + ':' + index)}{#if item.type === 'image'}{#await loadImage(item.attachment)}<span
  class={css.thumb} aria-hidden="true"></span>{:then url}<img class={css.thumb} src={url} alt={t('queue.image')} />{:catch}<span class={css.thumb}
  aria-hidden="true"></span>{/await}{:else}{@render queueFile(item.attachment, t('queue.file', {name:item.attachment.name}))}{/if}{/each}</span>{/if}<span
  class={css.preview}>{@render preview(extractTextContent(row.content))}</span>{/if}{#if queueMutable}<div class={css.actions}>{#if editing?.id === row.id}{@render action(t('queue.save'), busy !== null || editing.text.trim() === '', () => { void saveEdit(); }, check)}{@render action(t('queue.cancelEdit'), busy !== null, () => { editing = null; }, close)}{:else}{@render action(t('queue.edit'), busy !== null || text === null, () => { if (text !== null) editing = {id:row.id, text}; },
  edit, text === null ? t('queue.edit.unsupported') : undefined, text === null)}{@render action(t('queue.remove'), busy !== null, () => { void applyAction(row.id, {kind:'remove'}, t('queue.removeFailed')); }, trash)}{@render action(t('queue.steer'), busy !== null || !running, () => { void applyAction(row.id, {kind:'steer'}, t('queue.steerFailed')); },
  steer, running ? undefined : t('queue.steer.unavailable'), !running)}{/if}</div>{/if}</li>{/each}{#each pendingQueue as submission (submission.requestId)}<li
  class={`${css.row} ${css.pendingRow}`} data-submission-echo="">{#if rowCount === 1}{@render lead()}{/if}{#if submission.attachments.length > 0}<span
  class={css.attachments}>{#each submission.attachments as attachment, index}{#if attachment.type === 'image'}<img class={css.thumb}
  src={attachment.value.previewUrl} alt={t('queue.image')} />{:else}{@render queueFile(attachment.value, t('queue.file', {name:attachment.value.name}))}{/if}{/each}</span>{/if}<span
  class={css.preview}>{@render preview(submission.text)}</span><span class={css.status} role="status">{t('queue.sending')}</span>{#if queueMutable}<div
  class={css.actions}><button type="button" class={css.action} aria-label={t('queue.edit')} title={t('queue.sending')} disabled><IconEditOutlineRegular
  size={14} /></button><button type="button" class={css.action} aria-label={t('queue.remove')} title={t('queue.sending')} disabled><IconTrashOutlineRegular
  size={14} /></button><button type="button" class={css.action} aria-label={t('queue.steer')} title={t('queue.sending')} disabled><IconSendOutlineRegular
  /></button></div>{/if}</li>{/each}{/if}</ul></div></div>{/if}
