<!-- Port of Comment in client-ui-forge/src/client/ReviewThreads.tsx: one comment of a thread, with its edit and delete forms. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import MarkdownText from '../../primitives/MarkdownText.svelte';
  import Tag from '../../primitives/Tag.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import Avatar from './Avatar.svelte';
  import CardMenu from './CardMenu.svelte';
  import DeleteConfirm from './DeleteConfirm.svelte';
  import TextForm from './TextForm.svelte';
  import { formatAgo } from './format.js';
  import { createWriting } from './thread-writing.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  let { comment, last, actions, labels, now, drafting, t } = $props();
  let mode = $state('view');
  $effect(() => {
    const id = comment.id, editing = mode === 'edit', report = drafting;
    report(id, editing);
    return () => { report(id, false); };
  });
  const writing = createWriting(() => t);
  const writes = $derived(actions.writes);
  const login = $derived(comment.author?.login ?? null);
  const editable = $derived(writes !== null && comment.viewerCanEdit);
  const deletable = $derived(writes !== null && comment.viewerCanDelete);
  const menuLabel = $derived(t('thread.commentActions', { author: login ?? t('thread.deletedAuthor') }));
  const send = async (write) => {
    if (writes !== null && await writing.run(() => writes.write(write))) mode = 'view';
  };
</script>
{#snippet save(text, blank)}<Button size="sm" variant="primary" disabled={writing.busy || blank || text === comment.body} onClick={() => { void send({ kind: 'edit-comment', comment: comment.id, body: text }); }}>{t(writing.busy ? 'thread.saving' : 'thread.save')}</Button>{/snippet}
<div class={css.comment} data-forge-thread-comment={comment.id}><Avatar author={comment.author} /><div class={css.commentMain}><div class={css.commentHeader}><span class={css.login}>{login ?? t('thread.deletedAuthor')}</span><Tooltip label={comment.createdAt} side="bottom" portal delayMs={500}>{#snippet children(attach, events)}<span class={css.time} use:attach {...events({})}>{formatAgo(comment.createdAt, now, t) ?? comment.createdAt}</span>{/snippet}</Tooltip>{#if login !== null && login === actions.author}<Tag tone="outline">{t('thread.author')}</Tag>{/if}{#if comment.author?.bot === true}<Tag tone="outline">{t('thread.bot')}</Tag>{/if}{#if comment.pending}<Tag tone="warning">{t('review.pending')}</Tag>{/if}{#if (editable || deletable) && mode === 'view'}<span class={css.spacer}></span><CardMenu label={menuLabel} select={(id) => { mode = id === 'edit' ? 'edit' : 'delete'; }} items={[...editable ? [{ id: 'edit', label: t('review.edit') }] : [], ...deletable ? [{ id: 'delete', label: t('review.remove') }] : []]} />{/if}</div>{#if mode === 'edit'}<TextForm label={t('thread.editAria')} initial={comment.body} busy={writing.busy} error={writing.error} cancel={{ label: t('review.cancel'), run: () => { mode = 'view'; } }} children={save} />{:else}<!-- Raw HTML renders nothing, as GitHub hides comments and unknown tags, and never enters the DOM. --><div class={css.body}><MarkdownText text={comment.body} {labels} variant="body" omitHtml /></div>{/if}{#if mode === 'delete'}<DeleteConfirm question={t(last ? 'thread.deleteLast' : 'thread.deleteConfirm')} confirmLabel={t(writing.busy ? 'thread.deleting' : 'review.remove')} disabled={writing.busy} error={writing.error} cancel={() => { mode = 'view'; }} confirm={() => { void send({ kind: 'delete-comment', comment: comment.id }); }} {t} />{/if}</div></div>
