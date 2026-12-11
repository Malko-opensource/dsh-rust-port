<script>
import { IconLoadingOutlineRegular } from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { IconChevronDownOutlineRegular } from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../../ported/packages/client/ui-settings-general/src/client/DesktopChannelRow.module.css";
import Menu from "../../primitives/Menu.svelte";
let { useChannel, select, t } = $props();
let { state, failed, pending } = $derived(useChannel(value => value));
let open = $state.raw(false);
function setOpen(next) { open = typeof next === "function" ? next(open) : next; }
let visible = $derived(state?.unlocked === true || pending !== undefined || failed || state?.error !== undefined);
let busy = $derived(pending !== undefined || state?.changing === true);
let channel = $derived(pending ?? state?.channel);
</script>
{#if !(!visible)}<div class={css.row} role={"group"} aria-label={t('desktop.channel.title')}><div class={css.rowText}><div class={css.title}>{t('desktop.channel.title')}</div><div class={css.description}>{t('desktop.channel.description')}</div>{#snippet conditional0(left)}{#if left}<div role={"alert"}>{t(failed ? 'desktop.channel.readError' : 'desktop.channel.error')}</div>{:else if typeof left==="number" || typeof left==="bigint"}{left}{/if}{/snippet}{@render conditional0(failed || state?.error !== undefined)}</div><Menu open={open} onClose={() => { setOpen(false); }} portal={true} align={"end"} selectedId={channel ?? ''} items={[{ id: 'stable', label: t('desktop.channel.stable') }, { id: 'nightly', label: t('desktop.channel.nightly') }]} onSelect={(id) => {
            setOpen(false);
            void select(id);
        }}>{#snippet anchor()}<button type={"button"} class={css.selector} disabled={busy || state === undefined} aria-busy={busy} aria-label={t('desktop.channel.title')} aria-haspopup={"menu"} aria-expanded={open} onclick={() => { setOpen(!open); }}>{#if channel === undefined || channel === null}{t('desktop.channel.unavailable')}{:else}{t(channel === 'stable' ? 'desktop.channel.stable' : 'desktop.channel.nightly')}{/if}{#if busy}<IconLoadingOutlineRegular className={css.spinner}></IconLoadingOutlineRegular>{:else}<IconChevronDownOutlineRegular className={css.chevron}></IconChevronDownOutlineRegular>{/if}</button>{/snippet}</Menu></div>{/if}
