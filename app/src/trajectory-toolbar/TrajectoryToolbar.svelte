<script>
  import {flushSync} from "svelte";
  import {IconSearchOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
  import css from "../ported/packages/client/ui-trajectory/src/client/TrajectoryToolbar.module.css";
  import {primaryClick} from "../primitives/control-dom.js";
  let { actualDuration, onActualDurationChange, actualTime, onActualTimeChange, allTurnsCollapsed, onToggleAllTurns, allAssistantsCollapsed, onToggleAllAssistants, allSubCallsCollapsed, onToggleAllSubCalls, searchQuery, onSearchQueryChange, t, } = $props();
  function controlledInput(read, notify) {
    function change(event) {
      const field = event.currentTarget;
      if (field.value === read()) return;
      try { notify(event); } finally {
        flushSync();
        const current = read();
        if (field.value !== current) field.value = current;
      }
    }
    return {oninput:change, onchange:change};
  }
</script>
<div class={css.root} role={"toolbar"} aria-label={t('toolbar.aria')}><div class={css.inner}><div class={css.actions}><button type={"button"} class={css.toggle} aria-label={t('toolbar.useActualDuration')} aria-pressed={actualDuration} title={actualDuration ? t('toolbar.useEqualWidth') : t('toolbar.useActualDuration')} onclick={primaryClick(() => { onActualDurationChange(!actualDuration); })}><svg class={css.toggleIcon} viewBox={"0 0 16 16"} fill={"none"} aria-hidden={"true"}><circle cx={"8"} cy={"8"} r={"5.25"}></circle><path d={"M8 4.75V8l2.25 1.5"}></path></svg>{t('toolbar.duration')}</button><button type={"button"} class={css.control} role={"switch"} aria-checked={actualTime} hidden={true} onclick={primaryClick(() => { onActualTimeChange(!actualTime); })}><span>{t('toolbar.actualTime')}</span><span class={css.controlTrack} data-on={actualTime || undefined} aria-hidden={"true"}><span class={css.controlThumb}></span></span></button><button type={"button"} class={css.action} aria-label={allTurnsCollapsed ? t('toolbar.expandTurns') : t('toolbar.collapseTurns')} aria-pressed={allTurnsCollapsed} title={allTurnsCollapsed ? t('toolbar.expandTurns') : t('toolbar.collapseTurns')} onclick={primaryClick(onToggleAllTurns)}><span class={css.actionIcon} aria-hidden={"true"}>{#if allTurnsCollapsed}{'⊞'}{:else}{'⊟'}{/if}</span>{t('toolbar.turns')}</button><button type={"button"} class={css.action} aria-label={allAssistantsCollapsed ? t('toolbar.expandCalls') : t('toolbar.collapseCalls')} aria-pressed={allAssistantsCollapsed} title={allAssistantsCollapsed ? t('toolbar.expandCalls') : t('toolbar.collapseCalls')} onclick={primaryClick(onToggleAllAssistants)}><span class={css.actionIcon} aria-hidden={"true"}>{#if allAssistantsCollapsed}{'⊞'}{:else}{'⊟'}{/if}</span>{t('toolbar.calls')}</button><button type={"button"} class={css.action} aria-label={allSubCallsCollapsed ? t('toolbar.expandSubCalls') : t('toolbar.collapseSubCalls')} aria-pressed={allSubCallsCollapsed} title={allSubCallsCollapsed ? t('toolbar.expandSubCalls') : t('toolbar.collapseSubCalls')} onclick={primaryClick(onToggleAllSubCalls)}><span class={css.actionIcon} aria-hidden={"true"}>{#if allSubCallsCollapsed}{'⊞'}{:else}{'⊟'}{/if}</span>{t('toolbar.subCalls')}</button></div><div class={css.search}><IconSearchOutlineRegular size={11} className={css.searchIcon}></IconSearchOutlineRegular><input type={"search"} class={css.searchInput} aria-label={t('toolbar.search')} placeholder={t('toolbar.searchPlaceholder')} value={searchQuery} {...controlledInput(() => searchQuery, (event) => { onSearchQueryChange(event.currentTarget.value); })} /></div></div></div>
