<!-- Port of packages/client/ui-commands/src/client/PopupSelectView.tsx.
     Official popupSelect shell: renders one session's PopupSelectController
     store into the conversation.input.overlay anchor. Unlike the slash menu
     (combobox — textarea keeps focus), this shell focuses its search input on
     desktop; phones and tablets require explicit search focus. Typing filters
     the loaded options locally, Enter and Tab accept the filtered highlight,
     ↑↓ walk it (wrapping, scrolled into view), and Escape and Shift+Tab dismiss back to the composer.
     ←→ keep the search input's native caret. Any pointer interaction outside the
     box dismisses (the click's own target takes focus). Closed state renders
     nothing; the overlay slot stays mounted. The card height clamps to the space
     above the composer.
     React → Svelte: useSyncExternalStore → snapshot(); useMemo → $derived; effects → $effect in the original order;
     refs → bind:element / bind:this. The search input is controlled as React controls it (controlledEdit writes the
     store's value back after onChange); the row click runs for the primary button only (primaryClick), as React's
     onClick does. The empty text after MenuSurface is a guard, not content: MenuSurface (app/src/primitives) moves its
     last fragment node (the backing) to <body>, so a block ending on it removes every following sibling on teardown
     (block anchors included) and the card could not come back after a cancelled confirmation. -->
<script>
  import clsx from 'clsx';
  import MenuSurface from '../primitives/MenuSurface.svelte';
  import RiskConfirmation from '../primitives/RiskConfirmation.svelte';
  import {useAnchoredMaxHeight} from '../primitives/hooks.svelte.js';
  import {controlledEdit, primaryClick} from '../primitives/control-dom.js';
  import {MenuGroup, observeStickyMenuGroups} from '../projected-ui/packages/client/ui-primitives/src/client/MenuGroup/index.js';
  import {IconCheckOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {isMobileDevice} from '../ported/packages/client/ui-primitives/src/client/focus.ts';
  import {snapshot} from '../sidebar-snapshot.js';
  import {filterOptions} from './popup.js';
  import {groupOptions} from './option-groups.js';
  import css from '../ported/packages/client/ui-commands/src/client/PopupSelectView.module.css';

  /** @type {{popup: any, t: (key: string, params?: Record<string, unknown>) => string}} */
  let {popup, t} = $props();

  /** Design cap on the card height (same MenuDropdown family as the slash menu). */
  const MAX_HEIGHT = 320;

  const state = $derived(snapshot(popup.state));
  // The store fields the original's hook dependency lists name, each derived on its own so an effect or memo re-runs
  // only when that field changes (React compares dependency values, not the whole snapshot).
  const open = $derived(state.open);
  const status = $derived(state.status);
  const confirming = $derived(state.confirming);
  const options = $derived(state.options);
  const searchText = $derived(state.search);
  let card = $state(null);
  let search = $state(null);
  let viewport = $state(null);
  const cardRef = {get current() { return card; }};
  const rows = $derived(filterOptions(options, searchText));
  const groups = $derived(groupOptions(rows));
  /** Rows with their flat option index (the original counts `optionIndex` across groups while rendering). */
  const indexedGroups = $derived.by(() => {
    let optionIndex = 0;
    return groups.map(({group, rows: groupRows}) => ({group, rows:groupRows.map(option => ({option, index:optionIndex++}))}));
  });
  $effect(() => {
    void open; void status; void confirming; void groups;
    if (viewport === null) return;
    return observeStickyMenuGroups(viewport);
  });
  // The card is bottom-anchored above the composer; clamp the design cap to
  // the space above it, re-measured on every store update.
  const maxHeight = useAnchoredMaxHeight(cardRef, MAX_HEIGHT, () => state);
  const active = $derived(open ? state.active : null);

  // The search input keeps focus while arrows move a virtual highlight, so
  // the browser never scrolls the active row into view — do it here.
  $effect(() => {
    void rows; void confirming;
    if (active === null) return;
    card?.querySelector('[aria-selected="true"]')?.scrollIntoView({block:'nearest'});
  });

  // Any outside pointer interaction dismisses —
  // capture phase so a click landing anywhere else (textarea included)
  // closes the shell before its own handlers run; that click's target then
  // takes focus naturally, so no focusComposer here.
  $effect(() => {
    if (!open || confirming !== null) return;
    const owner = popup;
    const onPointerDown = (ev) => {
      if (card !== null && card.contains(ev.target)) return;
      owner.dismiss();
    };
    document.addEventListener('pointerdown', onPointerDown, true);
    return () => { document.removeEventListener('pointerdown', onPointerDown, true); };
  });

  // Focus the search input after it mounts (separate effect so the ref is populated).
  $effect(() => {
    if (!open || confirming !== null) return;
    if (isMobileDevice()) return;
    search?.focus();
  });

  const confirmation = $derived(state.confirming?.confirmation);
  const emptyLabel = $derived(state.searchLabels === null
    ? t('status.empty')
    : state.options.length === 0 ? state.searchLabels.empty : state.searchLabels.noResults);

  /**
   * The controlled `value={state.search}`: the property follows the store, and the value attribute mirrors it as
   * React's value-attribute syncing writes it.
   */
  function controlledValue(node) {
    const value = searchText;
    if (node.value !== value) node.value = value;
    if (node.getAttribute('value') !== value) node.setAttribute('value', value);
  }

  function onKeyDown(ev) {
    // ArrowLeft/ArrowRight fall through on purpose: the search input keeps
    // its native caret movement.
    switch (ev.key) {
      case 'ArrowDown':
        ev.preventDefault();
        popup.move(1);
        return;
      case 'ArrowUp':
        ev.preventDefault();
        popup.move(-1);
        return;
      case 'Enter':
        ev.preventDefault();
        void popup.select(state.active);
        return;
      // Tab settles like Enter and Shift+Tab dismisses like Escape, so the
      // card's keys mean what they mean in the composer. Both must be consumed:
      // the shell HOLDS focus, and native traversal would leave an open card
      // whose search input lost focus.
      case 'Tab':
        // With nothing to settle — still loading, failed, or filtered empty —
        // the keystroke stays the browser's, which is how the error strip's
        // retry button remains reachable.
        if (!ev.shiftKey && (state.status !== 'ready' || rows.length === 0)) return;
        ev.preventDefault();
        if (ev.shiftKey) popup.dismiss({focusComposer:true});
        else void popup.select(state.active);
        return;
      case 'Escape':
        ev.preventDefault();
        popup.dismiss({focusComposer:true});
        return;
      default:
    }
  }
</script>

{#snippet renderOption(option, index)}<!-- svelte-ignore a11y_interactive_supports_focus, a11y_click_events_have_key_events (the original row has neither: the search input keeps focus and owns the keys) --><div
    role="option"
    aria-selected={index === state.active}
    aria-label={option.badge === undefined ? undefined : `${option.label} ${option.badge}`}
    class={clsx(css.row, index === state.active && css.rowActive)}
    onclick={primaryClick(() => { void popup.select(index); })}
    onmouseenter={() => { popup.highlight(index); }}
  ><span class={css.label}><span class={css.labelText}>{option.label}</span>{#if option.badge !== undefined}<sup
    class={css.badge}>{option.badge}</sup>{/if}</span>{#if option.detail !== undefined}<span
    class={css.detail}>{option.detail}</span>{/if}{#if option.active === true}<span
    class={css.check}><IconCheckOutlineRegular /></span>{/if}</div>{/snippet}

{#if state.open}
  {#if state.confirming === null}<MenuSurface
      bind:element={card}
      className={css.card}
      style={{maxHeight:maxHeight.current}}
      aria-label={t('overlay.aria', {command:String(state.command)})}
      {onKeyDown}
    ><input
      bind:this={search}
      class={css.search}
      type="text"
      placeholder={state.searchLabels?.placeholder ?? t('search.placeholder')}
      aria-label={t('search.aria')}
      {@attach controlledValue}
      readonly={state.submitting}
      oninput={(ev) => controlledEdit(ev, () => { popup.setSearch(ev.currentTarget.value); }, () => popup.state.getSnapshot().search, 'value')}
    />{#if state.error !== null}<div class={css.error} role="alert"><span class={css.errorText}>{state.error}</span>{#if state.status === 'failed'}<button
      type="button" class={css.retry} onclick={primaryClick(() => { popup.retry(); })}>{t('retry')}</button>{/if}</div>{/if}{#if state.status === 'pending'}<div
      class={css.status}>{t('status.loading')}</div>{/if}{#if state.submitting}<div
      class={css.status}>{t('status.applying')}</div>{/if}{#if state.status === 'ready' && rows.length === 0}<div
      class={css.status}>{emptyLabel}</div>{/if}{#if state.status === 'ready'}<div
      bind:this={viewport} role="listbox" aria-label={t('listbox.aria', {command:String(state.command)})} class={css.viewport}
    >{#each indexedGroups as {group, rows: groupRows} (group === undefined ? 'ungrouped' : `group:${group.name}`)}{#if group === undefined}{#each groupRows as {option, index} (option.id)}{@render renderOption(option, index)}{/each}{:else}<MenuGroup
      label={group.label}>{#each groupRows as {option, index} (option.id)}{@render renderOption(option, index)}{/each}</MenuGroup>{/if}{/each}</div>{/if}</MenuSurface>{''}{/if}{#if confirmation !== undefined}<RiskConfirmation
    open
    title={confirmation.title}
    description={confirmation.description}
    acknowledgeLabel={confirmation.acknowledgeLabel}
    cancelLabel={confirmation.cancelLabel}
    closeLabel={t('close')}
    confirmLabel={confirmation.confirmLabel}
    acknowledged={state.acknowledged}
    onAcknowledgedChange={(value) => { popup.acknowledge(value); }}
    onCancel={() => { popup.cancelConfirmation(); }}
    onConfirm={() => { void popup.confirm(); }}
  />{/if}
{/if}
