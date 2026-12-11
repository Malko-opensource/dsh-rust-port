<script>
  import css from './ported/packages/client/ui-sidebar-right/src/client/tabs/guide/GuideBody.module.css';
  import CubeGlyph from './CubeGlyph.svelte';
  import ShortcutKeys from './primitives/ShortcutKeys.svelte';
  let {entry,described,onPick,shortcut} = $props();
  const Icon = $derived(entry.icon ?? CubeGlyph);
  const description = $derived(described ? entry.description?.() : undefined);
</script>
<button type="button" class={css.entry} data-sidebar-right-guide-entry={entry.kind} aria-keyshortcuts={shortcut?.aria} onclick={() => { onPick(entry) }}><span class={css.entryIcon}><Icon size={description === undefined ? 22 : 26} className={entry.icon === undefined ? css.placeholderInk : undefined}></Icon></span><span class={css.entryText}><span class={css.entryTitle}>{entry.title()}</span>{#if description !== undefined}<span class={css.entryDescription}>{description}</span>{/if}</span>{#if shortcut !== undefined && shortcut.keys.length > 0}<ShortcutKeys keys={shortcut.keys}></ShortcutKeys>{/if}</button>
