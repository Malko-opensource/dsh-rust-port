<script>
  import { ICON_ARTWORK, iconSymbolId } from '../artwork.ts';
  let { size, className, compact = false } = $props();
  const glyph = $derived(compact ? 'apps-add-compact-outline' : 'apps-add-outline');
  const artwork = $derived(ICON_ARTWORK[glyph]);
  const height = $derived(size === undefined ? artwork.size : size);
  const aspect = $derived(artwork.aspect ?? [1, 1]);
  const id = $derived(iconSymbolId(glyph, "regular"));
</script>
<svg width={(height * aspect[0]) / aspect[1]} {height} class={className} data-icon={id} aria-hidden="true">
  <use href={"#" + id}></use>
</svg>
