<!-- Port of client-ui-office-frame-forwarding/src/client/SheetTabs.tsx: scrollable Office part navigation and its overflow menu. -->
<script module>
  function reveal(button, scroller) {
    const bounds = button.getBoundingClientRect();
    const viewport = scroller.getBoundingClientRect();
    if (bounds.left < viewport.left) scroller.scrollLeft += bounds.left - viewport.left;
    else if (bounds.right > viewport.right) scroller.scrollLeft += bounds.right - viewport.right;
  }
</script>
<script>
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Menu from '../../primitives/Menu.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconFlatListOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/SheetTabs.module.css';
  let { parts, selected, onSelect, label, listLabel, panelId } = $props();
  let root;
  let scroller;
  let tabs;
  let overflow = $state(false);
  let menuOpen = $state(false);
  // Measured once mounted and whenever the parts, the menu, or the selection change.
  $effect(() => {
    void parts; void menuOpen; void selected;
    return untrack(() => {
      const container = root, list = tabs, scroll = scroller;
      const update = () => {
        // Compare against the whole strip so removing the menu cannot reintroduce overflow.
        const overflowing = list.scrollWidth > container.clientWidth;
        overflow = overflowing;
        const active = list.querySelector('[aria-selected="true"]');
        if (!overflowing) {
          if (menuOpen || container.querySelector('[aria-haspopup="menu"]') === document.activeElement) active?.focus({ preventScroll: true });
          menuOpen = false;
        }
        if (active !== null) reveal(active, scroll);
      };
      update();
      const observer = new ResizeObserver(update);
      observer.observe(container);
      observer.observe(list);
      observer.observe(scroll);
      return () => { observer.disconnect(); };
    });
  });
  const onKeyDown = (event, position) => {
    let next;
    switch (event.key) {
      case 'ArrowLeft': next = (position + parts.length - 1) % parts.length; break;
      case 'ArrowRight': next = (position + 1) % parts.length; break;
      case 'Home': next = 0; break;
      case 'End': next = parts.length - 1; break;
      default: return;
    }
    event.preventDefault();
    event.stopPropagation();
    const part = parts[next];
    const button = tabs.querySelectorAll('[role="tab"]').item(next);
    button.focus({ preventScroll: true });
    reveal(button, scroller);
    onSelect(part.index);
  };
</script>
{#snippet listIcon()}<IconFlatListOutlineRegular size={16} />{/snippet}
{#snippet anchor()}<Tooltip label={listLabel} side="top" portal disabled={menuOpen}>{#snippet children(attach, events)}<span class={css.tabAnchor} use:attach {...events({})}><Button className={css.listButton} size="sm" variant="ghost" icon={listIcon} aria-label={listLabel} aria-haspopup="menu" aria-expanded={menuOpen} onClick={() => { menuOpen = !menuOpen; }} /></span>{/snippet}</Tooltip>{/snippet}
<div class={css.navigation} bind:this={root}><div class={css.scroller} bind:this={scroller}><div class={css.tabs} role="tablist" aria-label={label} bind:this={tabs}>{#each parts as part, position (part.index)}<Tooltip label={part.name} side="top" portal delayMs={400}>{#snippet children(attach, events)}<span class={css.tabAnchor} use:attach {...events({})}><Button id={`${panelId}-sheet-${part.index}`} role="tab" aria-selected={part.index === selected} aria-controls={panelId} tabIndex={part.index === selected ? 0 : -1} className={css.tab} size="sm" variant="ghost" onClick={() => { onSelect(part.index); }} onKeyDown={(event) => { onKeyDown(event, position); }}><span class={css.name}>{part.name}</span></Button></span>{/snippet}</Tooltip>{/each}</div></div>{#if overflow}<Menu open={menuOpen} onClose={() => { menuOpen = false; }} onSelect={(id) => { menuOpen = false; onSelect(Number(id)); }} selectedId={String(selected)} items={parts.map(part => ({ id: String(part.index), label: part.name }))} portal side="top" align="end" autoFocus className={css.menu} {anchor} />{/if}</div>
