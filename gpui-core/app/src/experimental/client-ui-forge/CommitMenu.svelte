<!-- Port of client-ui-forge/src/client/CommitMenu.tsx: the changes header's commit picker (all, one, or a Shift run). -->
<script module>
  /** Characters of a commit object name the picker shows. */
  const SHORT = 7;
  /** Name the shown commits on the trigger. */
  export function commitsLabel(chosen, t) {
    if (chosen === null) return t('commits.all');
    if (chosen.from === chosen.to) return chosen.from.slice(0, SHORT);
    return t('commits.range', { from: chosen.from.slice(0, SHORT), to: chosen.to.slice(0, SHORT) });
  }
</script>
<script>
  import clsx from 'clsx';
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconCheckOutlineRegular, IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { rangeStart } from './commit-range.js';
  import { formatAgo } from './format.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/CommitMenu.module.css';
  let { chosen, visible, list, kept, version, choose, t } = $props();
  let open = $state(false);
  let attempt = $state(0);
  let rejected = $state(false);
  let listing = $state.raw(null);
  // Plain fields stand for the original's refs: read and written outside rendering.
  let shift = false;
  let anchorSha = untrack(() => chosen?.from ?? null);
  let loaded = null;
  const shown = $derived(visible && open);
  const key = $derived(`${version}\n${String(attempt)}`);
  const current = $derived(listing?.key === key ? listing.result : null);
  // The list is read once per version, which also tells whether the source has commits to pick, and again on a retry.
  $effect(() => {
    const readKey = key, read = list;
    if (!visible || loaded === readKey) return;
    return untrack(() => {
      const controller = new AbortController();
      void read(controller.signal).then((result) => {
        if (controller.signal.aborted) return;
        loaded = readKey;
        listing = { key: readKey, result };
      });
      return () => { controller.abort(); };
    });
  });
  const commits = $derived(current?.ok === true && current.value !== null ? current.value : null);
  const close = () => {
    open = false;
    rejected = false;
  };
  const pick = (sha) => {
    if (sha === null || commits === null) {
      close();
      anchorSha = null;
      if (chosen !== null) choose(null);
      return;
    }
    const order = commits.commits.map(commit => commit.sha);
    // One commit shown alone starts the run, also when the view's owner chose it and not a click here.
    const held = chosen !== null && chosen.from === chosen.to ? chosen.from : anchorSha;
    const start = shift && held !== null && order.includes(held) ? held : sha;
    const [from, to] = order.indexOf(start) <= order.indexOf(sha) ? [start, sha] : [sha, start];
    // Two ends cannot name a run that leaves the first-parent line, so the menu stays open and says why.
    if (rangeStart(commits.commits, { from, to }) === 'not-linear') {
      rejected = true;
      return;
    }
    close();
    if (!shift || start === sha) anchorSha = sha;
    if (from !== chosen?.from || to !== chosen.to) choose({ from, to });
  };
  const inChosen = (index) => {
    if (chosen === null || commits === null) return false;
    const order = commits.commits.map(commit => commit.sha);
    return index >= order.indexOf(chosen.from) && index <= order.indexOf(chosen.to) && order.includes(chosen.from);
  };
  const label = $derived(commitsLabel(chosen, t));
</script>
{#snippet anchor()}<Tooltip label={t('commits.aria', { commits: label })} side="bottom" portal delayMs={500}>{#snippet children(attach, events)}<button type="button" class={clsx(css.trigger, chosen !== null && css.chosen)} aria-haspopup="menu" aria-expanded={shown} aria-label={t('commits.aria', { commits: label })} data-forge-commits={chosen === null ? '' : `${chosen.from}..${chosen.to}`} use:attach {...events({ onclick: () => { open = !open; rejected = false; } })}><span class={css.triggerName}>{label}</span><IconChevronDownOutlineRegular size={12} /></button>{/snippet}</Tooltip>{/snippet}
{#snippet body()}{#if current === null}<div class={css.status} role="status"><StateDot state="ongoing" />{t('commits.loading')}</div>{:else if !current.ok || commits === null}<div class={css.status} role="status"><span>{t('commits.failed')}</span><Button size="sm" variant="outline" onClick={() => { attempt += 1; }}>{t('retry')}</Button></div>{:else}{@const now = Date.now()}<MenuItemButton current={chosen === null} onSelect={() => { pick(null); }}>{#snippet children()}<span class={css.option}><span class={css.allTitle}>{t('commits.all')}</span><span class={css.meta}>{t('commits.count', { count: commits.commits.length })}</span>{#if chosen === null}<IconCheckOutlineRegular size={14} className={css.check} />{/if}</span>{/snippet}</MenuItemButton>{#if commits.commits.length > 0}<div class={css.label} role="presentation">{t('commits.shiftHint')}</div>{/if}{#each commits.commits as commit, index (commit.sha)}{@const selected = inChosen(index)}<MenuItemButton current={selected} onSelect={() => { pick(commit.sha); }}>{#snippet children()}<span class={css.option} data-forge-commit={commit.sha}><span class={css.sha}>{commit.sha.slice(0, SHORT)}</span><span class={css.title}>{commit.title}</span><span class={css.meta}>{formatAgo(commit.authoredAt, now, t) ?? ''}</span><span class={clsx(css.check, !selected && css.unchecked)}><IconCheckOutlineRegular size={14} /></span></span>{/snippet}</MenuItemButton>{/each}{#if commits.truncated}<div class={css.note}>{t(kept === 'oldest' ? 'commits.truncatedOldest' : 'commits.truncatedNewest', { count: commits.commits.length })}</div>{/if}{/if}{/snippet}
<!-- Rows report activation without the event, so the modifier is read while the click or key travels to them (capture). -->
{#snippet rows()}<div class={css.rows} data-forge-commit-menu="" onclickcapture={(event) => { shift = event.shiftKey; }} onkeydowncapture={(event) => { shift = event.shiftKey; }}>{@render body()}</div>{#if rejected}<div class={css.rejected} role="status">{t('commits.notLinear')}</div>{/if}{/snippet}
{#if !(current?.ok === true && current.value === null)}<Menu open={shown} portal dense align="end" className={css.anchor} listClassName={css.menu} onClose={close} {anchor} children={rows} />{/if}
