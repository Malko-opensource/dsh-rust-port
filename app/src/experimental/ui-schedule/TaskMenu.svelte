<!-- Port of packages/client/ui-schedule/src/client/TaskMenu.tsx: the anchored dropdown menu of the task manager's rule
     rows and task header, the schedule-local copy of the shared Menu with a pinned `header` and the `data-menu-field`
     keyboard handover. `anchor` and `header` are snippets; an entry's `label` and `icon` are text or snippets (a label
     snippet receives the entry's `labelArg`). -->
<script module>
  /** Whether an entry is a group hairline. */
  const isSeparator = entry => 'type' in entry && entry.type === 'separator';
  /** Whether an entry is a non-interactive heading. */
  const isLabel = entry => 'type' in entry && entry.type === 'label';
</script>
<script>
  import { untrack } from 'svelte';
  import clsx from 'clsx';
  import { IconCheckOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { isMobileDevice } from '../../ported/packages/client/ui-primitives/src/client/focus.ts';
  import { useDismissOnOutsidePointer } from '../../primitives/hooks.svelte.js';
  import { createBodyPortal } from '../../primitives/popup-dom.svelte.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskMenu.module.css';
  let { open, anchor, items = [], selectedId, onSelect, onClose, align = 'start', portal = false, header, className, listClassName } = $props();
  const uid = $props.id();
  const anchorName = `--dsh-task-menu-${uid.replace(/[^\w-]/g, '')}`;
  const rootRef = { current: null };
  const listRef = { current: null };
  /** Index the arrow walk last focused, the resume point when focus left the rows. */
  let walkIndex = null;
  /** Whether this open already moved the keyboard into the list. */
  let handedOver = false;
  /** Latest open state and close callback, so the document listeners bind once per open. */
  const dismiss = () => { onClose(); };
  useDismissOnOutsidePointer(rootRef, () => open, dismiss, listRef);

  /** Hand the keyboard back to the anchor's first enabled button. */
  const refocusAnchor = () => {
    rootRef.current?.querySelector('button:not(:disabled)')?.focus();
  };
  /** Post-selection focus, for the paths where the rows unmount with the list. */
  const refocusAfterSelection = () => {
    queueMicrotask(() => {
      if (open) return;
      const active = document.activeElement;
      if (active === null || active === document.body || listRef.current?.contains(active) === true) refocusAnchor();
    });
  };

  // Header fields take focus once per open; mobile fields require an explicit tap.
  $effect(() => {
    const shown = open;
    untrack(() => {
      if (!shown) {
        handedOver = false;
        return;
      }
      if (handedOver || isMobileDevice()) return;
      const list = listRef.current;
      /* v8 ignore next -- the list is rendered in the same update that sets `open`, before this effect runs. */
      if (list === null) return;
      const field = list.querySelector('[data-menu-field]');
      if (field === null) return;
      handedOver = true;
      field.focus();
    });
  });

  $effect(() => {
    if (!open) {
      walkIndex = null;
      return;
    }
    return untrack(() => {
      const onKeyDown = (e) => {
        if (e.defaultPrevented) return;
        const focused = document.activeElement;
        const insideList = listRef.current?.contains(focused) === true;
        const anchored = rootRef.current?.contains(focused) === true || insideList;
        if (e.key === 'Escape') {
          e.preventDefault();
          e.stopPropagation();
          dismiss();
          if (anchored) refocusAnchor();
        }
        if (e.key === 'Tab') {
          const list = listRef.current;
          /* v8 ignore next -- the list is mounted whenever this effect's `open` is true. */
          if (list === null) return;
          if (!anchored) return;
          if (e.shiftKey) {
            e.preventDefault();
            dismiss();
            refocusAnchor();
            return;
          }
          if (insideList) {
            if (focused instanceof Element && focused.getAttribute('role') === 'menuitem') {
              e.preventDefault();
              focused.click();
            }
            return;
          }
          const row = list.querySelector('button:not(:disabled)');
          if (row === null) return;
          e.preventDefault();
          row.focus();
          walkIndex = 0;
          return;
        }
        if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) return;
        if (e.target instanceof HTMLInputElement && (e.key === 'Home' || e.key === 'End')) return;
        const list = listRef.current;
        /* v8 ignore next -- the list is mounted whenever this effect's `open` is true. */
        if (list === null) return;
        if (!anchored) return;
        const buttons = Array.from(list.querySelectorAll('button:not(:disabled)'));
        if (buttons.length === 0) return;
        const index = buttons.indexOf(focused);
        const from = index >= 0 ? index : walkIndex;
        const next = e.key === 'Home' ? 0 : e.key === 'End' ? buttons.length - 1
          : from === null
            ? (e.key === 'ArrowDown' ? 0 : buttons.length - 1)
            : (from + (e.key === 'ArrowDown' ? 1 : -1) + buttons.length) % buttons.length;
        e.preventDefault();
        walkIndex = next;
        buttons[next]?.focus();
      };
      const onWindowBlur = () => {
        if (document.activeElement instanceof HTMLIFrameElement) dismiss();
      };
      document.addEventListener('keydown', onKeyDown, true);
      window.addEventListener('blur', onWindowBlur);
      return () => {
        document.removeEventListener('keydown', onKeyDown, true);
        window.removeEventListener('blur', onWindowBlur);
      };
    });
  });

  const bodyPortal = createBodyPortal();
  const portalAttach = node => bodyPortal(node).destroy;
  /** The click every row activation bubbles to: it stops at the card, and a row's click returns focus after it. */
  const onListClick = (e) => {
    e.stopPropagation();
    /* v8 ignore next -- a click is dispatched from an element target. */
    const row = e.target instanceof Element ? e.target.closest('button[role="menuitem"]') : null;
    if (row !== null) refocusAfterSelection();
  };
</script>
{#snippet value(node, arg)}{#if typeof node === 'function'}{@render node(arg)}{:else}{node}{/if}{/snippet}
{#snippet list()}<div bind:this={listRef.current} class={clsx(css.list, listClassName, css.scrollable, portal && css.portal, align === 'end' && css.alignEnd)} style:position-anchor={portal ? anchorName : undefined} role="menu" onclick={onListClick} {@attach portal ? portalAttach : undefined}>{#if header !== undefined}<div class={css.header} role="presentation">{@render value(header)}</div>{/if}<div class={css.viewport} role="presentation">{#each items as entry (entry.id)}{#if isSeparator(entry)}<div class={css.separator} role="separator"></div>{:else if isLabel(entry)}<div class={css.label} role="presentation">{entry.text}</div>{:else}{@const selected = entry.id === selectedId}<div class={css.itemWrap}><button type="button" role="menuitem" class={clsx(css.item, selected && css.selected, entry.danger === true && css.danger)} disabled={entry.disabled} onclick={() => { onSelect(entry.id); }}>{#if entry.icon !== undefined}<span class={css.itemIcon}>{@render value(entry.icon)}</span>{/if}<span class={css.itemLabel}>{@render value(entry.label, entry.labelArg)}</span>{#if selected}<IconCheckOutlineRegular className={css.check} />{/if}</button></div>{/if}{/each}</div></div>{/snippet}
<span bind:this={rootRef.current} style:anchor-name={anchorName} class={clsx(css.root, className)}>{@render value(anchor)}{#if open}{#key portal}{@render list()}{/key}{/if}</span>
