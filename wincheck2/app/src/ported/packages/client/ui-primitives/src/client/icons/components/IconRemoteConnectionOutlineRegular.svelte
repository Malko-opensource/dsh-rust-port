<script>
  import { ICON_ARTWORK, iconSymbolId } from '../artwork.ts';
  let { size, className } = $props();
  const glyph = "remote-connection-outline";
  const artwork = $derived(ICON_ARTWORK[glyph]);
  const height = $derived(size === undefined ? artwork.size : size);
  const aspect = $derived(artwork.aspect ?? [1, 1]);
  const id = $derived(iconSymbolId(glyph, "regular"));
</script>
<svg width={(height * aspect[0]) / aspect[1]} {height} class={className} data-icon={id} aria-hidden="true">
  <use href={"#" + id}></use>
</svg>
