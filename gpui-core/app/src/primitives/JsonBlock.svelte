<script>
import { primaryClick } from './control-dom.js';
  import { untrack } from 'svelte';
  import css from '../ported/packages/client/ui-primitives/src/client/markdown/JsonBlock.module.css';
  let { label, payload, defaultOpen = false, truncatedLabel } = $props();
  let open = $state(untrack(() => defaultOpen));
  const body = $derived.by(() => {
    if (!open) return '';
    let text;
    try {
      text = JSON.stringify(payload, null, 2) ?? String(payload);
    } catch {
      text = String(payload);
    }
    return text.length > 20_000 ? text.slice(0, 20_000) + '\n' + truncatedLabel(text.length) : text;
  });
</script>
<div class={css.root}><button type="button" class={css.toggle} onclick={primaryClick(() => open = !open)}>{open ? '▾' : '▸'} {label}</button>{#if open}<pre class={css.body}>{body}</pre>{/if}</div>
