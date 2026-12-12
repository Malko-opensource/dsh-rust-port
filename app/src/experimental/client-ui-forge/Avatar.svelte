<!-- Port of Avatar in client-ui-forge/src/client/ReviewThreads.tsx: an author's avatar, or the login's first letter. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  let { author, size = 20 } = $props();
  let failed = $state(false);
  const login = $derived(author?.login ?? '?');
</script>
<span class={css.avatar} style:width="{size}px" style:height="{size}px" style:font-size="{Math.round(size * 0.45)}px" aria-hidden="true">{#if author?.avatarUrl != null && !failed}<img src={author.avatarUrl} alt="" width={size} height={size} referrerpolicy="no-referrer" onerror={() => { failed = true; }} />{:else}{login.slice(0, 1).toUpperCase()}{/if}</span>
