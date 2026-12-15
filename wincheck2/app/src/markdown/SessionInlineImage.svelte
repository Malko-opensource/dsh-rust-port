<script>
  import {sessionImageResource} from './session-image-resource.svelte.js';
  import Mounted from './Mounted.svelte';
  import css from '../ported/packages/client/ui-primitives/src/client/markdown/MarkdownText.module.css';

  let {factory,props,namespace} = $props();
  let visible = $state(false);
  let decodeFailed = $state(false);
  const image = sessionImageResource(() => props.src, () => visible && !decodeFailed);
  function onSourceError() { decodeFailed = true; }
  const result = $derived(image());

  function observe(node) {
    if (typeof IntersectionObserver === 'undefined') {
      visible = true;
      return;
    }
    const observer = new IntersectionObserver(entries => {
      if (entries.some(entry => entry.isIntersecting)) {
        observer.disconnect();
        visible = true;
      }
    });
    observer.observe(node);
    return {destroy:() => observer.disconnect()};
  }
</script>

{#if result?.url && !decodeFailed}
  {#key result.url}
    <Mounted {factory} {namespace} props={{...props,src:result.url,original:result.blob,onSourceError}}/>
  {/key}
{:else if result || decodeFailed}
  <span class={css.imageAlt}>{props.preview ? props.preview.labels.failed + ' · ' : ''}{props.alt || props.destination}</span>
{:else}
  <span class={[css.imageAlt, 'pending']} aria-busy="true" use:observe>{props.alt}</span>
{/if}

<style>
  .pending:empty { display: inline-block; min-width: 1px; min-height: 1px; }
</style>
