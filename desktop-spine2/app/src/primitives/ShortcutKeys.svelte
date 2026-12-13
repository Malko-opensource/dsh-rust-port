<script>
  import css from '../ported/packages/client/ui-primitives/src/client/ShortcutKeys.module.css';
  let { keys, variant = 'plain', className } = $props();
</script>

<span class={[css.keys, variant === 'tooltip' && css.tooltip, variant === 'tooltip' && keys.includes('+') && css.joined, className]}>
  {#each keys as key, index (index)}<kbd class={key === '+' ? css.separator : css.key}>{key}</kbd>{/each}
</span>

