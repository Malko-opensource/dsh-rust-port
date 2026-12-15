<script>
  import {sessionImageResource} from './session-image-resource.svelte.js';
  import {ImagePreview} from '../projected-ui/packages/client/ui-primitives/src/client/ImagePreview/index.js';
  import IconLoadingOutlineRegular from '../ported/packages/client/ui-primitives/src/client/icons/components/IconLoadingOutlineRegular.svelte';
  import css from '../ported/packages/client/ui-primitives/src/client/ImagePreview.module.css';

  let {src,alt,loadingLabel,failedLabel} = $props();
  const image = sessionImageResource(() => src);
  const result = $derived(image());
</script>

{#if result?.url}
  <ImagePreview src={result.url} {alt} {loadingLabel} {failedLabel}/>
{:else}
  <span class={css.frame}><span class={css.status} role="status">
    {#if !result}<IconLoadingOutlineRegular size={16}/>{/if}
    <span>{result ? failedLabel : loadingLabel}</span>
  </span></span>
{/if}
