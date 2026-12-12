<!-- Port of OutdatedThreads in client-ui-forge/src/client/ReviewThreads.tsx: a file's outdated threads as one foldable section. -->
<script>
  import clsx from 'clsx';
  import { IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ThreadCard from './ThreadCard.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  let { threads, actions, t } = $props();
  // The section is folded after the jump with this revision, or -1 before any jump, or null while unfolded.
  let folded = $state(null);
  const jump = $derived(actions.focused);
  const open = $derived(folded === null || (jump !== null && jump.revision !== folded && threads.some(thread => thread.id === jump.id)));
</script>
{#if threads.length !== 0}<section class={css.outdated} data-forge-outdated-threads=""><div class={css.outdatedHeader}><span>{t('thread.outdatedSection', { count: threads.length })}</span><span class={css.spacer}></span><button type="button" class={css.link} aria-expanded={open} onclick={() => { folded = open ? jump?.revision ?? -1 : null; }}>{t(open ? 'thread.collapse' : 'thread.expand')}<IconChevronDownOutlineRegular size={12} className={clsx(!open && css.turned)} /></button></div>{#if open}{#each threads as thread (thread.id)}<ThreadCard {thread} place={{ kind: 'outdated' }} {actions} {t} />{/each}{/if}</section>{/if}
