<!-- Port of client-ui-office-frame-forwarding/src/client/primitives/FileToolbar.tsx: one icon action of the file toolbar; `icon` is a snippet or text, as a ReactNode is. -->
<script>
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { nativeControlProps } from '../../primitives/control-dom.js';
  import css from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/primitives/FileToolbar.module.css';
  let { icon, label, shortcutKeys, ...attributes } = $props();
  // nativeControlProps withholds the mouse handlers React DOM does not call on a disabled button.
  const own = $derived(nativeControlProps(attributes));
  // The tooltip's anchor events call the consumer's focus and blur handlers (from focusin and focusout), once per
  // transition as the original's cloned handlers do; the button's own spread leaves them out, or each would run twice.
  const native = $derived.by(() => {
    const out = Object.create(null);
    for (const key of Reflect.ownKeys(own)) if (typeof key !== 'string' || !/^on(focus|blur|focusin|focusout)$/.test(key)) out[key] = own[key];
    return out;
  });
</script>
<Tooltip {label} {shortcutKeys} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button {...native} {...events(own)} use:attach type="button" class={css.button} aria-label={label}>{#if typeof icon === 'function'}{@render icon()}{:else if typeof icon === 'string' || typeof icon === 'number' || typeof icon === 'bigint'}{icon}{/if}</button>{/snippet}</Tooltip>
