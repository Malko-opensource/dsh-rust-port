<!-- Port of RowParts in client-ui-forge/src/client/ChangeRequestOverview.tsx: the cells of one fact row. -->
<script>
  import { IconChevronRightOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  // icon, value, and trailing are snippets or text.
  let { label, icon, value, tone, trailing, opens } = $props();
</script>
{#snippet part(node)}{#if typeof node === 'function'}{@render node()}{:else if node != null}{node}{/if}{/snippet}
<span class={css.rowIcon}>{@render part(icon)}</span><span class={css.rowValue} data-tone={tone}>{#if label !== undefined}<span class={css.visuallyHidden}>{label}</span>{/if}<span class={css.ellipsis}>{@render part(value)}</span></span>{#if trailing !== undefined}<span class={css.rowTrailing}>{@render part(trailing)}</span>{/if}{#if opens}<IconChevronRightOutlineRegular size={12} className={css.rowChevron} />{/if}
