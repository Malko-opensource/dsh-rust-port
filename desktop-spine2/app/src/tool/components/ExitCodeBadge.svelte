<!-- Port of ExitCodeBadge (packages/client/ui-tool/src/client/tool/components/ExitCodeBadge.tsx): inline exit status
     for a settled command, a neutral capsule with a failure dot and the localized exit code or terminating signal. -->
<script>
  import Tag from '../../primitives/Tag.svelte';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/components/ExitCodeBadge.module.css';
  let {label} = $props();
</script>
{#snippet body()}<span class={css.dot} aria-hidden="true"></span>{label}{/snippet}
<Tag tone="neutral" className={css.badge} children={body} />
