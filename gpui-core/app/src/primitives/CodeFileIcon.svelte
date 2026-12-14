<script>
  import { CODE_FILE_ARTWORK, CODE_FILE_ICON_ID_TOKEN } from '../ported/packages/client/ui-primitives/src/client/code-file-icon-artwork.ts';
  let { type, size = 20, className } = $props();
  const id = $props.id();
  const instanceId = 'dsh-code-icon-' + id.replace(/[^\w-]/g, '');
  const artwork = $derived(CODE_FILE_ARTWORK[type].replaceAll(CODE_FILE_ICON_ID_TOKEN, instanceId));
</script>

<svg width={size} height={size} class={className} viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">{@html artwork}</svg>
