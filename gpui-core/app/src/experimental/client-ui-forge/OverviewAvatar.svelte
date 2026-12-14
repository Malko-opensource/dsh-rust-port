<!-- Port of Avatar in client-ui-forge/src/client/ChangeRequestOverview.tsx: a reviewer's image, or their first letter. -->
<script>
  import overview from '../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  let { url, login, size = 20 } = $props();
  let broken = $state(false);
</script>
<!-- Lazy images inside the panel's scroller never load in Chromium, so avatars load eagerly. -->
{#if url === null || broken}<span class={overview.avatar} style:width="{size}px" style:height="{size}px" aria-hidden="true">{login.replace(/^[^a-z0-9]*/i, '').slice(0, 1).toUpperCase()}</span>{:else}<img class={overview.avatar} style:width="{size}px" style:height="{size}px" src={url} alt="" loading="eager" onerror={() => { broken = true; }} />{/if}
