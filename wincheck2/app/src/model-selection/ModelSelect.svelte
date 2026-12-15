<!-- Port of packages/client/ui-model-selection/src/client/ModelSelect.tsx.
     ModelSelect: the composer's named model seat (`conversation.input.model`).
     Two-level selection per figma 496:26454's MenuDropdown: the root menu is
     the Model / Effort row pair (label + current value + a right chevron),
     each drilling into its own list — the provider-grouped model list over
     the shared directory, and the effort levels. The trigger (313:14108's
     ToggleButton) shows both: model name + effort in the caption tone.
     Model catalogs above four entries show search, which retains focus while
     ↑/↓ cycle the highlighted result; Enter and Tab accept it. Smaller model
     catalogs, root panes, and effort panes move focus between rows. Escape and Shift+Tab leave a drilled pane first and otherwise close
     back to the trigger. A drilled pane focuses the current effort or model
     search field. Provider headings paint their background only while pinned
     by scrolling. Clearing a query restores the full list and search focus.
     Selecting restores trigger focus without a ring until the trigger loses focus
     or the menu reopens. Mobile devices restore button focus when opening or
     drilling; model search takes focus only after explicit user input.
     Model names match a case-insensitive ordered subsequence
     within each provider group, ranked by
     prefix, alignment score, then catalog order. Returning to the root pane
     hands focus back to the cell that opened it. Data and submission ride the
     same per-session ModelDirectory as the /model popup; exact-model reasoning
     metadata and the selected effort come from the Host rather than a
     client-owned vocabulary. A rejected selection announces through the shared
     transient Toast anchored to the composer card; the in-menu strip with
     Retry remains the catalog-load surface. While the directory's pending
     selection is unsettled, the trigger shows a spinner in place of its
     chevron, and each row whose value that selection carries shows one in place
     of its check mark.

     React → Svelte: useSyncExternalStore → snapshot(); useMemo → $derived, one per memo and per store field a memo
     names, so a memo recomputes on the original's dependencies only; refs → bind:this / attachments; useId →
     $props.id(). Layout effects are declared before passive ones (React runs every layout effect of a commit first).
     The menu is portaled with the Portal the seat receives (useDocumentPortal); React delivers the portal's key,
     focus-out and mousedown events to the root's handlers through the component tree, so the menu surface carries the
     same handlers. The portal mounts its children one update after it opens: effects that need the menu (focus,
     scroll) wait for its element and run once it is there, as React's run after the commit that rendered it.
     React's onBlur is focusout (it bubbles); onClick runs for the primary button only (primaryClick). The empty text
     after MenuSurface guards the block's end: MenuSurface moves its last node (the backing) to <body>. -->
<script>
  import clsx from 'clsx';
  import {mount, unmount, untrack} from 'svelte';
  import OwnerDocumentEvents from './OwnerDocumentEvents.svelte';
  import ForwardSlot from '../ForwardSlot.svelte';
  import MenuSurface from '../primitives/MenuSurface.svelte';
  import Input from '../primitives/Input.svelte';
  import StateDot from '../primitives/StateDot.svelte';
  import Tag from '../primitives/Tag.svelte';
  import Toast from '../primitives/Toast.svelte';
  import {nativeControlProps, primaryClick} from '../primitives/control-dom.js';
  import {MenuGroup, observeStickyMenuGroups} from '../projected-ui/packages/client/ui-primitives/src/client/MenuGroup/index.js';
  import {
    IconCheckOutlineRegular, IconChevronDownOutlineRegular, IconChevronRightOutlineRegular, IconCloseFillRegular,
    IconDataOutlineRegular, IconWarningOutlineRegular,
  } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {snapshot} from '../sidebar-snapshot.js';
  import {TextSearchIndex} from '../TextSearchIndex.ts';
  import {orderModelProviders} from './provider-order.js';
  import css from '../ported/packages/client/ui-model-selection/src/client/ModelSelect.module.css';

  const ROOT_PANE = {kind:'root'};
  const MODEL_PANE = {kind:'model'};
  const EFFORT_PANE = {kind:'effort'};
  const ROWS = 'button[role="menuitem"]:not([disabled]), button[role="menuitemradio"]:not([disabled]), button[role="switch"]:not([disabled])';

  /**
   * Render the composer model seat.
   * Props: owner share (locked) + injected face (shared directory store/verbs) + the standard locale seat.
   */
  let {locked, available, directory, load, select, resolveText, t, renderSlot, useMobile, useDocumentPortal} = $props();

  const state = $derived(snapshot(directory));
  const stateGroups = $derived(state.groups);
  const current = $derived(state.current);
  const mobile = $derived(useMobile());
  const Portal = $derived(useDocumentPortal());
  let open = $state(false);
  let pane = $state.raw(ROOT_PANE);
  let query = $state('');
  let highlightedIndex = $state(null);
  let selectionFocus = $state(false);
  // The in-menu error strip serves catalog loads (its Retry re-runs the
  // load); a rejected SELECTION announces through the transient toast
  // instead, so the strip renders only while the latest failure-capable
  // action was a load.
  const lastAction = {current:'load'};
  let toast = $state.raw(null);
  let toastSeq = 0;
  let root = $state(null);
  let trigger = $state(null);
  let search = $state(null);
  let menu = $state(null);
  // React (createPortal) delivers the menu's events wherever the portal renders. Svelte delegates bubbling events
  // (click, keydown, mousedown, focusout...) to the mount target and to this window's document, so a menu portaled onto
  // a page of another window (useDocumentPortal over createDocumentPortal(page), model-select.client.spec.tsx:602)
  // would reach neither: its portal layer becomes a delegation root of its own while it lives there.
  $effect(() => {
    const layer = menu?.parentNode;
    if (layer == null || menu.ownerDocument === document) return;
    const events = mount(OwnerDocumentEvents, {target: layer, anchor: menu});
    return () => { void unmount(events); };
  });
  let groupsViewport = $state(null);
  const itemRefs = [];
  const id = $props.id();
  const anchorStyle = {'--dsh-model-anchor':`--dsh-model-${id.replace(/[^\w-]/g, '')}`};

  const accountProviderName = $derived(t('provider.account'));
  const groups = $derived(orderModelProviders(stateGroups).map(group => ({
    ...group,
    provider: {
      id: group.id,
      name: group.id === 'deepseek-account' ? accountProviderName : group.name,
    },
  })));
  const choices = $derived(groups.flatMap(group =>
    group.models.map(model => ({
      group,
      model,
      selection: {
        provider: group.id,
        model: model.id,
        ...model.reasoning?.defaultEffort === undefined
          ? {}
          : {reasoningEffort: model.reasoning.defaultEffort},
      },
    }))));
  const showSearch = $derived(choices.length > 4);
  const groupIndexes = $derived(groups.map(group => ({
    group, index: new TextSearchIndex(group.models, model => ({fuzzy: [model.name, model.id], substring: [model.description]})),
  })));
  const filteredGroups = $derived(groupIndexes.map(({group, index}) => ({
    ...group, models: index.search(showSearch ? query : ''),
  })).filter(group => group.models.length > 0));
  const visibleModels = $derived(filteredGroups.flatMap(group => group.models.map(model => ({
    provider: group.id, model: model.id,
  }))));
  /** The rendered model rows with their flat index (the original counts `modelIndex` across groups while rendering). */
  const indexedGroups = $derived.by(() => {
    let modelIndex = 0;
    return filteredGroups.map(group => ({group, models: group.models.map(model => ({model, index: modelIndex++}))}));
  });
  const currentVisibleIndex = $derived(visibleModels.findIndex(model =>
    model.provider === current?.provider && model.model === current.model));
  const activeModelIndex = $derived(Math.min(highlightedIndex ?? Math.max(0, currentVisibleIndex), visibleModels.length - 1));
  const selectedIndex = $derived(current === null
    ? -1
    : choices.findIndex(c => c.selection.provider === current?.provider && c.selection.model === current.model));
  const currentChoice = $derived(choices[selectedIndex]);
  const reasoning = $derived(currentChoice?.model.reasoning);
  const effectiveEffort = $derived(current?.reasoningEffort ?? reasoning?.defaultEffort);
  const effortLabel = $derived(currentChoice === undefined
    ? undefined
    : reasoning === undefined
      ? state.retainedEffort
      : effectiveEffort === undefined
        ? t('effort.providerDefault')
        : reasoning.efforts.find(level => level.id === effectiveEffort)?.name ?? effectiveEffort);
  const effortChoices = $derived(reasoning === undefined
    ? []
    : [
      ...reasoning.defaultEffort === undefined
        ? [{key: 'provider-default', effort: undefined, label: t('effort.providerDefault')}]
        : [],
      ...reasoning.efforts.map(effort => ({
        key: `effort:${effort.id}`,
        effort: effort.id,
        label: effort.name,
      })),
    ]);
  const pending = $derived(state.pending);
  const busy = $derived(pending !== null);

  const reload = () => {
    lastAction.current = 'load';
    load();
  };

  /** A row's ref (the original's itemRef()): the row at `at` while it is mounted. */
  const itemRef = at => node => {
    itemRefs[at] = node;
    return () => { if (itemRefs[at] === node) itemRefs[at] = null; };
  };
  /** Whether the open menu has mounted (always true while closed): menu effects run once it is there. */
  const menuReady = $derived(!open || menu !== null);

  // Layout effects (React runs them before the commit's passive effects).
  $effect(() => {
    if (!showSearch) untrack(() => {
      query = '';
      highlightedIndex = null;
    });
  });

  $effect(() => {
    void open; void pane; void activeModelIndex; void visibleModels;
    if (!menuReady) return;
    untrack(() => {
      if (open && pane.kind === 'model' && activeModelIndex >= 0) {
        itemRefs[activeModelIndex]?.scrollIntoView({block: 'nearest'});
      }
    });
  });

  // Passive effects.
  $effect(() => {
    if (!open) return;
    const closeOutside = (event) => {
      // The portaled card is outside the trigger subtree; check both.
      if (root?.contains(event.target) === true) return;
      if (menu?.contains(event.target) === true) return;
      open = false;
    };
    // WebKit touch taps on non-clickable areas dispatch pointerdown without mousedown.
    document.addEventListener('pointerdown', closeOutside);
    document.addEventListener('mousedown', closeOutside);
    return () => {
      document.removeEventListener('pointerdown', closeOutside);
      document.removeEventListener('mousedown', closeOutside);
    };
  });

  // Pane switches unmount the focused row; restore focus inside the menu so
  // keyboard navigation remains available.
  let paneFocus = null;
  let previousShowSearch = untrack(() => showSearch);
  $effect(() => {
    void open; void pane; void showSearch; void mobile;
    if (!menuReady) return;
    untrack(() => {
      const changedSearchMode = previousShowSearch !== showSearch;
      previousShowSearch = showSearch;
      const intent = paneFocus ?? (changedSearchMode && pane.kind === 'model' ? 'drill' : null);
      paneFocus = null;
      if (!open || intent === null) return;
      if (intent === 'drill') {
        if (pane.kind === 'detail') {
          // A detail pane places its own initial focus (autoFocus commits before
          // this effect); otherwise the surface keeps the menu's keys reachable.
          if (menu?.contains(document.activeElement) !== true) (menu ?? trigger)?.focus();
          return;
        }
        if (pane.kind === 'model' && showSearch && !mobile) {
          search?.focus();
          return;
        }
        // The checked row is the value in use; a pane without one opens on its
        // first row.
        const checked = menu?.querySelector('[role="menuitemradio"][aria-checked="true"]:not([disabled])');
        const target = checked ?? itemRefs.find(item => item != null && !item.disabled);
        // Rows a selection in flight disabled cannot take the keyboard; the
        // trigger does, so the card's keys still reach the menu.
        (target ?? trigger)?.focus();
        return;
      }
      const cell = intent.kind === 'detail'
        ? Array.from(menu?.querySelectorAll('[data-model-menu-pane]') ?? [])
          .find(button => button.dataset.modelMenuPane === intent.pane.key)
        : itemRefs[intent.kind === 'effort' ? 1 : 0];
      (cell !== null && cell !== undefined && !cell.disabled ? cell : trigger)?.focus();
    });
  });

  $effect(() => {
    void available; void open; void pane; void filteredGroups;
    const viewport = groupsViewport;
    if (viewport === null) return;
    return untrack(() => observeStickyMenuGroups(viewport));
  });

  function show() {
    selectionFocus = false;
    trigger?.focus();
    query = '';
    highlightedIndex = null;
    if (currentChoice === undefined) paneFocus = 'drill';
    pane = currentChoice === undefined ? MODEL_PANE : ROOT_PANE;
    open = true;
    reload();
  }

  function changeQuery(next) {
    query = next;
    highlightedIndex = 0;
  }

  function close(restoreFocus = false) {
    open = false;
    pane = ROOT_PANE;
    if (restoreFocus) queueMicrotask(() => { trigger?.focus(); });
  }

  function closeAfterSelection() {
    selectionFocus = true;
    close(true);
  }

  function drill(next) {
    query = '';
    highlightedIndex = null;
    paneFocus = 'drill';
    pane = next;
  }

  /** Leave a drilled pane for the root one, handing the keyboard back to its cell. */
  function back(from) {
    paneFocus = from;
    pane = ROOT_PANE;
  }

  const controls = $derived({
    locked: locked || busy,
    dismiss: () => {
      close();
      trigger?.focus();
    },
    reportFailure: (message) => { toast = {seq: ++toastSeq, text: message}; },
  });

  function moveFocus(offset) {
    const items = Array.from(menu?.querySelectorAll(ROWS) ?? []);
    if (items.length === 0) return;
    const active = items.findIndex(item => item === document.activeElement);
    // Focus outside the rows (the trigger, which keeps it while the menu
    // opens) enters at the end the step comes from: the first row forward,
    // the last row backward.
    const next = active === -1
      ? (offset > 0 ? 0 : items.length - 1)
      : (active + offset + items.length) % items.length;
    items[next]?.focus();
  }

  function onRootKeyDown(event) {
    if (event.isComposing) return;
    if (event.key === 'Escape' && open) {
      event.preventDefault();
      // Escape backs out of a drilled pane first, then closes.
      if (pane.kind === 'detail' || (pane.kind !== 'root' && currentChoice !== undefined)) back(pane);
      else close(true);
      return;
    }
    if (!open) return;
    if (pane.kind === 'detail' && event.key === 'Tab') {
      event.preventDefault();
      close(true);
      return;
    }
    if (pane.kind === 'model' && showSearch && (event.key === 'ArrowDown' || event.key === 'ArrowUp')) {
      event.preventDefault();
      if (!busy && visibleModels.length > 0) {
        const direction = event.key === 'ArrowDown' ? 1 : -1;
        highlightedIndex = (activeModelIndex + direction + visibleModels.length) % visibleModels.length;
        search?.focus();
      }
      return;
    }
    // The search field is the model pane's only text input.
    if (pane.kind === 'model' && showSearch && event.target === search
      && (event.key === 'Enter' || (event.key === 'Tab' && !event.shiftKey))) {
      if (event.key === 'Tab' && visibleModels.length === 0) return;
      event.preventDefault();
      const highlighted = visibleModels[activeModelIndex];
      if (!busy && highlighted !== undefined) choose(highlighted);
      return;
    }
    // Tab settles like Enter and Shift+Tab leaves like Escape, so the menu's
    // keys mean what they mean in the composer. Both are consumed: the card
    // keeps the browser's focus traversal out while it is open.
    if (event.key === 'Tab') {
      if (event.shiftKey) {
        event.preventDefault();
        if (pane.kind !== 'root' && currentChoice !== undefined) back(pane);
        else close(true);
        return;
      }
      // Settling activates the row the keyboard is on; with focus still on the
      // trigger, Tab enters the menu at the value in use instead. Any other
      // control inside the card (a retry button) keeps the browser's traversal,
      // so the keystroke stays unconsumed there.
      const focused = document.activeElement;
      const rows = Array.from(menu?.querySelectorAll(ROWS) ?? []);
      const row = rows.find(item => item === focused);
      if (row !== undefined) {
        event.preventDefault();
        row.click();
        return;
      }
      if (focused !== trigger) return;
      event.preventDefault();
      if (pane.kind === 'model' && showSearch) {
        highlightedIndex = null;
        search?.focus();
        return;
      }
      const checked = menu?.querySelector('[role="menuitemradio"][aria-checked="true"]:not([disabled])');
      (checked ?? rows.find(item => !item.disabled))?.focus();
      return;
    }
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      moveFocus(event.key === 'ArrowDown' ? 1 : -1);
    }
  }

  function onBlur(event) {
    // Clicking explanation text can clear focus without leaving its page.
    if (pane.kind === 'detail' && event.relatedTarget === null) return;
    if (root?.contains(event.relatedTarget) === true
      || menu?.contains(event.relatedTarget) === true) return;
    close();
  }

  function onMouseDown(event) {
    // WebKit blurs a focused row before click unless the button's mousedown
    // keeps focus. Pressing non-focusable card content (a provider heading,
    // padding, status text) would move focus to the body and close the card
    // through onBlur; other focusable controls, which plugin options may
    // render, keep their default focus, and a detail pane keeps the default
    // so its prose stays selectable.
    // A text target has no `closest`, so it matches neither test.
    const target = event.target;
    if (target.closest?.('button') != null
      || (pane.kind !== 'detail' && menu?.contains(event.target) === true
        && target.closest?.('a[href], input, select, textarea, [role="button"], [contenteditable], [tabindex]') === null)
    ) event.preventDefault();
  }

  /**
   * The root's handler for an event inside the portaled menu, which React delivers to the root through the component
   * tree. A portal that renders in place (inside the root) already bubbles the event to the root's own listener.
   */
  const fromPortal = handler => (event) => {
    if (root?.contains(event.currentTarget) === true) return;
    handler(event);
  };

  function settleSelection(result) {
    if (result === undefined) return;
    if (result.ok) {
      if (root !== null) closeAfterSelection();
      return;
    }
    const {error} = result;
    toastSeq += 1;
    toast = {
      seq: toastSeq,
      text: error.code === 'session/writer-held'
        ? t('error.sessionInUse')
        : t('error.action', {message: `${error.code}: ${error.message}`}),
    };
  }

  function submit(selection) {
    lastAction.current = 'select';
    // Disabled option rows cannot retain focus while a selection is pending.
    selectionFocus = true;
    trigger?.focus();
    void select(selection).then(settleSelection);
  }

  function choose(selection) {
    if (current?.provider === selection.provider && current.model === selection.model) {
      closeAfterSelection();
      return;
    }
    submit(selection);
  }

  function chooseEffort(effort) {
    if (current === null) return;
    if (effectiveEffort === effort) {
      closeAfterSelection();
      return;
    }
    const selection = {
      provider: current.provider,
      model: current.model,
      ...effort === undefined ? {} : {reasoningEffort: effort},
    };
    submit(selection);
  }

  const waiting = $derived(currentChoice === undefined && state.status === 'loading');
  const modelLabel = $derived(waiting
    ? t('trigger.loading')
    : currentChoice?.model.name
      ?? t('trigger.fallback'));
  const triggerLabel = $derived(effortLabel === undefined ? modelLabel : `${modelLabel} · ${effortLabel}`);
  const triggerAria = $derived(waiting
    ? t('trigger.loading')
    : currentChoice === undefined
      ? t('trigger.selectAria')
      : effortLabel === undefined
        ? t('trigger.aria', {model: modelLabel})
        : t('trigger.ariaEffort', {model: modelLabel, effort: effortLabel}));
  const anchor = nativeControlProps({style: anchorStyle}).style;
</script>

<!-- No whitespace between tags: React renders none. -->
{#snippet renderModelLabel(provider, model, placement, selected)}<span data-provider-id={provider.id} data-model-id={model.id}><ForwardSlot request={renderSlot('conversation.input.model.label', {provider, model, placement, selected})}>{#snippet fallback()}{#if model.badge === undefined}{model.name}{:else}<span class={css.badgedName}>{#if placement === 'trigger'}<Tag className={css.badge} tone={model.badge.tone}>{resolveText(model.badge.text)}</Tag>{' '}{/if}<span class={css.badgedNameText}>{model.name}</span>{#if placement !== 'trigger'}{' '}<Tag className={css.badge} tone={model.badge.tone}>{resolveText(model.badge.text)}</Tag>{/if}</span>{/if}{/snippet}</ForwardSlot></span>{/snippet}
{#snippet warningIcon()}<IconWarningOutlineRegular />{/snippet}
{#if available}<!-- svelte-ignore a11y_no_static_element_interactions (the trigger and rows own the keyboard) --><div bind:this={root} class={css.root} onkeydown={onRootKeyDown} onfocusout={onBlur} onmousedown={onMouseDown}><button bind:this={trigger} type="button" class={css.trigger} style={anchor} aria-label={triggerAria} aria-haspopup="menu" aria-expanded={open} aria-controls={open ? `${id}-menu` : undefined} title={triggerLabel} aria-busy={busy} data-selection-focus={selectionFocus ? '' : undefined} onblur={() => { selectionFocus = false; }} disabled={locked} onclick={primaryClick(() => {
  if (open) {
    close(true);
  } else {
    show();
  }
})}><IconDataOutlineRegular className={css.triggerIcon} size={16} /><span class={css.triggerLabel}>{#if currentChoice === undefined}{modelLabel}{:else}{@render renderModelLabel(currentChoice.group.provider, currentChoice.model, 'trigger', true)}{/if}</span>{#if effortLabel !== undefined}<span class={css.triggerEffort}>{effortLabel}</span>{/if}{#if busy}<StateDot state="ongoing" />{:else}<IconChevronDownOutlineRegular className={clsx(css.chevron, open && css.chevronOpen)} />{/if}</button>{#if open}<Portal><MenuSurface bind:element={menu} data-model-menu="" tabIndex={pane.kind === 'detail' ? -1 : undefined} id={`${id}-menu`} className={clsx(css.menu, (pane.kind === 'root' || pane.kind === 'detail') && css.settingsMenu)} style={anchorStyle} role={pane.kind === 'model' || pane.kind === 'detail' ? 'group' : 'menu'} aria-label={pane.kind === 'detail' ? pane.pane.title : t('menu.aria')} aria-busy={state.status === 'loading' || busy} onkeydown={fromPortal(onRootKeyDown)} onfocusout={fromPortal(onBlur)} onmousedown={fromPortal(onMouseDown)}>{#if pane.kind === 'root'}<button {@attach itemRef(0)} type="button" role="menuitem" class={css.cell} onclick={primaryClick(() => { drill(MODEL_PANE); })}><span class={css.cellLabel}>{t('menu.model')}</span><span class={css.cellValue}>{#if currentChoice === undefined}{modelLabel}{:else}{@render renderModelLabel(currentChoice.group.provider, currentChoice.model, 'menu', true)}{/if}</span><IconChevronRightOutlineRegular className={css.cellChevron} /></button>{#if reasoning !== undefined}<button {@attach itemRef(1)} type="button" role="menuitem" class={css.cell} onclick={primaryClick(() => { drill(EFFORT_PANE); })}><span class={css.cellLabel}>{t('menu.effort')}</span><span class={css.cellValue}>{effortLabel}</span><IconChevronRightOutlineRegular className={css.cellChevron} /></button>{/if}<ForwardSlot request={renderSlot('conversation.input.model.options', {...controls, openPane: (next) => { drill({kind: 'detail', pane: next}); }})} />{/if}{#if pane.kind === 'model'}{#if showSearch}<div class={css.searchRow}><Input bind:element={search} className={clsx(css.search, query !== '' && css.searchWithQuery)} type="text" role="searchbox" aria-label={t('search.placeholder')} aria-controls={`${id}-models`} aria-activedescendant={activeModelIndex < 0 ? undefined : `${id}-model-${activeModelIndex}`} placeholder={t('search.placeholder')} value={query} readonly={busy} onChange={(event) => { changeQuery(event.target.value); }} />{#if query !== ''}<button type="button" class={css.searchClear} aria-label={t('search.clear')} disabled={busy} onclick={primaryClick(() => {
  changeQuery('');
  search?.focus();
})}><IconCloseFillRegular /></button>{/if}</div>{/if}{#if state.status === 'loading'}<div class={css.status}>{t('status.loading')}</div>{/if}{#if state.error !== null && lastAction.current === 'load'}<div class={css.error}><span>{t('error.action', {message: state.error})}</span><button type="button" class={css.retry} onclick={primaryClick(reload)}>{t('retry')}</button></div>{/if}{#each state.failures as failure (failure.id)}<div class={css.warning}><span>{t('warning.groupLoad', {name: failure.id === 'deepseek-account' ? t('provider.account') : failure.name, message: failure.message})}</span><button type="button" class={css.retry} onclick={primaryClick(reload)}>{t('retry')}</button></div>{/each}<div bind:this={groupsViewport} id={`${id}-models`} class={clsx(css.groups, 'scrollable')} role="menu" aria-label={t('menu.model')} hidden={filteredGroups.length === 0}>{#each indexedGroups as {group, models} (group.id)}<MenuGroup label={group.provider.name}>{#each models as {model, index} (model.id)}{@const selected = current?.provider === group.id && current.model === model.id}<button {@attach itemRef(index)} type="button" role="menuitemradio" aria-checked={selected} id={`${id}-model-${index}`} tabindex={showSearch ? -1 : 0} onfocus={() => { highlightedIndex = index; }} data-highlighted={index === activeModelIndex ? '' : undefined} class={clsx(css.option, css.modelOption, selected && css.selected, index === activeModelIndex && css.optionActive)} onmousemove={busy || index === activeModelIndex ? undefined : () => {
  if (showSearch) highlightedIndex = index;
  else itemRefs[index]?.focus();
}} title={model.name} disabled={busy} onclick={primaryClick(() => { choose({provider: group.id, model: model.id}); })}><span class={css.optionCopy}><span class={css.modelName}>{@render renderModelLabel(group.provider, model, 'option', selected)}</span></span><span class={css.check}>{#if pending?.provider === group.id && pending.model === model.id}<StateDot state="ongoing" />{:else if selected}<IconCheckOutlineRegular />{/if}</span></button>{/each}</MenuGroup>{/each}</div>{#if state.status === 'ready' && filteredGroups.length === 0}<div class={css.empty} role="status">{t(choices.length === 0 ? 'empty.models' : 'search.empty')}</div>{/if}{/if}{#if pane.kind === 'effort'}{#if state.error !== null && lastAction.current === 'load'}<div class={css.error}><span>{t('error.action', {message: state.error})}</span><button type="button" class={css.retry} onclick={primaryClick(reload)}>{t('action.reload')}</button></div>{/if}<div class={clsx(css.groups, 'scrollable')}>{#if effortChoices.length === 0}<div class={css.empty}>{t('empty.efforts')}</div>{:else}{#each effortChoices as level, index (level.key)}<button {@attach itemRef(index)} type="button" role="menuitemradio" aria-checked={effectiveEffort === level.effort} class={clsx(css.option, effectiveEffort === level.effort && css.selected)} disabled={busy} onclick={primaryClick(() => { chooseEffort(level.effort); })}><span class={css.optionCopy}><span class={css.modelName}>{level.label}</span></span><span class={css.check}>{#if pending !== null && pending.provider === current?.provider && pending.model === current.model && pending.reasoningEffort === level.effort}<StateDot state="ongoing" />{:else if effectiveEffort === level.effort}<IconCheckOutlineRegular />{/if}</span></button>{/each}{/if}</div>{/if}{#if pane.kind === 'detail'}<div class={clsx(css.groups, 'scrollable')}><ForwardSlot request={renderSlot('conversation.input.model.pane', controls, {entryKey: pane.pane.key})} /></div>{/if}</MenuSurface>{''}</Portal>{/if}{#if toast !== null}{#key toast.seq}<Toast text={toast.text} icon={warningIcon} anchor={root?.closest('[data-composer-card]') ?? null} onDone={() => { toast = null; }} />{/key}{/if}</div>{/if}
