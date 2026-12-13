<script>
  import { onDestroy } from 'svelte';
  import { ICON_SYMBOLS } from './ported/packages/client/ui-primitives/src/client/icons/artwork.ts';
  let { icons = {} } = $props();
  const ns = 'http://www.w3.org/2000/svg';
  const dropped = new Set(['width','height','xmlns','class','aria-hidden']);
  const rendered = new Map();
  let sprite;

  $effect(() => {
    if (!sprite) {
      sprite = document.createElementNS(ns, 'svg');
      sprite.setAttribute('aria-hidden','true');
      sprite.setAttribute('data-dsh-icon-sprite','');
      sprite.style.cssText = 'position: absolute; width: 0; height: 0; overflow: hidden';
      document.body.prepend(sprite);
    }
    for (const [id, fallback] of Object.entries(ICON_SYMBOLS)) {
      const markup = icons[id] ?? fallback;
      const previous = rendered.get(id);
      if (previous?.markup === markup) continue;
      const doc = new DOMParser().parseFromString(markup, 'image/svg+xml').documentElement;
      const symbol = document.createElementNS(ns, 'symbol');
      for (const { name, value } of doc.attributes) if (!dropped.has(name)) symbol.setAttribute(name, value);
      symbol.id = id;
      symbol.append(...[...doc.childNodes].map(node => document.importNode(node, true)));
      if (previous) previous.symbol.replaceWith(symbol);
      else sprite.append(symbol);
      rendered.set(id, { markup, symbol });
    }
  });
  onDestroy(() => { sprite?.remove(); rendered.clear(); });
</script>
