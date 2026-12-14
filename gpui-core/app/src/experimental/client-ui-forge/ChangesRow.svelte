<!-- Port of ChangesRow in client-ui-forge/src/client/ChangeRequestCard.tsx: the changed lines with the unresolved threads. -->
<script>
  import clsx from 'clsx';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconFilesDiffOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import RowParts from './RowParts.svelte';
  import ThreadGlyph from './ThreadGlyph.svelte';
  import { threadCount } from './change-request-card.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { entry, snapshot, name, actions, locale, t } = $props();
  const described = $props.id();
  const threads = $derived(snapshot.unresolvedThreads > 0 || snapshot.threadsTruncated ? threadCount(snapshot, locale) : undefined);
  const threadsText = $derived(threads === undefined ? undefined : t('change.threads', { count: threads }));
  const opens = $derived(actions.viewChanges !== undefined && entry.ref !== null);
</script>
{#snippet filesIcon()}<IconFilesDiffOutlineRegular size={16} />{/snippet}
{#snippet diffSize()}<span class={css.diff}><span class={css.added}>{`+${snapshot.additions.toLocaleString(locale)}`}</span><span class={css.deleted}>{`−${snapshot.deletions.toLocaleString(locale)}`}</span></span>{/snippet}
{#snippet trailing()}<Tooltip label={threadsText} side="top" delayMs={500}>{#snippet children(attach, events)}<span class={css.threads} data-forge-threads={threads} aria-hidden="true" use:attach {...events({})}><ThreadGlyph size={14} />{threads}</span>{/snippet}</Tooltip>{/snippet}
<!-- The count shows only a number, so the threads are named in full for assistive technology. -->
{#snippet parts()}<RowParts label={t('change.row.changes')} icon={filesIcon} value={diffSize} trailing={threadsText === undefined ? undefined : trailing} {opens} />{#if threadsText !== undefined}<span id={described} class={css.visuallyHidden}>{threadsText}</span>{/if}{/snippet}
{#if !opens}<div class={css.row}>{@render parts()}</div>{:else}<button type="button" class={clsx(css.row, css.rowButton)} aria-label={t('change.viewChangesAria', { name, added: snapshot.additions.toLocaleString(locale), deleted: snapshot.deletions.toLocaleString(locale) })} aria-describedby={threadsText === undefined ? undefined : described} onclick={() => { actions.viewChanges(entry); }}>{@render parts()}</button>{/if}
