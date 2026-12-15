<script>
  import Toast from '../primitives/Toast.svelte';

  let { subscribeSessionExpired, t } = $props();
  let visible = $state(false);
  $effect(() => subscribeSessionExpired(() => { visible = true; }));
</script>

{#if visible}
  <Toast text={t('sessionExpired')} onDone={() => { visible = false; }} />
{/if}
