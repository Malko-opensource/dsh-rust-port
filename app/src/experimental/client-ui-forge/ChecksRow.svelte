<!-- Port of ChecksRow in client-ui-forge/src/client/ChangeRequestOverview.tsx: the checks outcome with its grouped menu. -->
<script>
  import clsx from 'clsx';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import { IconRefreshOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { checkCounts } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import CheckGlyph from './CheckGlyph.svelte';
  import ChecksReadStatus from './ChecksReadStatus.svelte';
  import RowParts from './RowParts.svelte';
  import { checkGroups, checksValue, checkTime, createBusy, createCompleteChecks, rerunOf } from './overview.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  import overview from '../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  let { entry, snapshot, openLink, readChecks, rerunChecks, t } = $props();
  let open = $state(false);
  let quiet = $state(false);
  const busy = createBusy();
  const complete = createCompleteChecks(() => snapshot, () => open, () => readChecks);
  const displayed = $derived(complete.displayed);
  const counts = $derived(checkCounts(displayed.checks));
  const rerun = $derived(rerunOf(displayed, rerunChecks));
  const quietCount = $derived(counts.passed + counts.other);
  const rollup = $derived(displayed.checksRollup === 'none' ? 'neutral' : displayed.checksRollup);
  const close = () => {
    open = false;
    quiet = false;
  };
</script>
{#snippet neutralGlyph()}<CheckGlyph state="neutral" />{/snippet}
{#snippet rollupGlyph()}<CheckGlyph state={rollup} />{/snippet}
{#snippet refreshIcon()}<IconRefreshOutlineRegular size={14} />{/snippet}
{#snippet quietGlyph()}<CheckGlyph state={counts.passed > 0 ? 'success' : 'skipped'} size={14} />{/snippet}
{#snippet stateGlyph(state)}<CheckGlyph {state} size={14} />{/snippet}
{#snippet rows(kind)}{#each checkGroups(displayed.checks, kind) as { group, label, checks } (group)}<div role="group" aria-label={t(label)} data-forge-check-group={group}><div class={overview.menuLabel} role="presentation">{`${t(label)} · ${checks.length}`}</div><!-- The list is replaced as a whole with each snapshot, and check names can repeat. -->{#each checks as check, index (index)}{@const link = check.url}<MenuItemButton icon={(anchor) => stateGlyph(anchor, () => check.state)} disabled={link === null} onSelect={link === null ? close : () => { close(); openLink(link); }}>{#snippet children()}<span class={overview.check} data-forge-check-item={check.state}><span class={css.ellipsis}>{check.name}</span><span class={overview.checkTime}>{checkTime(check, t)}</span></span>{/snippet}</MenuItemButton>{/each}</div>{/each}{/snippet}
{#snippet anchor()}<button type="button" class={clsx(css.row, css.rowButton)} aria-haspopup="menu" aria-expanded={open} data-forge-checks="" onclick={() => { if (open) close(); else open = true; }}><RowParts label={t('change.row.checks')} icon={rollupGlyph} value={checksValue(displayed, t)} opens tone={!displayed.checksTruncated && counts.failed > 0 ? 'error' : undefined} /></button>{/snippet}
{#snippet body()}{#if rerun !== undefined}<MenuItemButton icon={refreshIcon} disabled={busy.busy} onSelect={() => { close(); busy.run(() => rerun(entry, { headSha: snapshot.headSha })); }}>{t('checks.rerunFailed')}</MenuItemButton>{/if}{@render rows('attention')}{#if quiet}{@render rows('quiet')}{:else if quietCount > 0}<MenuItemButton separatorBefore={counts.failed + counts.running + counts.cancelled > 0} icon={quietGlyph} onSelect={() => { quiet = true; }}>{t('checks.showQuiet', { count: quietCount })}</MenuItemButton>{/if}<ChecksReadStatus read={complete.read} retry={complete.retry} {t} />{/snippet}
{#if displayed.checks.length === 0 && !displayed.checksTruncated}<div class={css.row}><RowParts label={t('change.row.checks')} icon={neutralGlyph} value={t('change.ci.none')} opens={false} /></div>{:else}<Menu {open} onClose={close} portal dense align="end" className={overview.rowAnchor} listClassName={overview.menu} {anchor} children={body} />{/if}
