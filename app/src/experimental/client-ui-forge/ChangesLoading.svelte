<!-- Port of client-ui-forge/src/client/ChangesLoading.tsx: the changes view's body while it reads. -->
<script module>
  const CODE_WIDTHS = [62, 48, 74, 35, 81, 56, 44, 69, 28, 52, 77, 39];
  const FILES = [{ path: 46, lines: 7, sides: 2 }, { path: 34, lines: 4, sides: 1 }, { path: 52, lines: 0, sides: 1 }, { path: 28, lines: 0, sides: 1 }];
</script>
<script>
  import clsx from 'clsx';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesLoading.module.css';
  let { split, t } = $props();
</script>
{#snippet column(lines, offset)}<div class={css.column}>{#each Array.from({ length: lines }, (_, i) => i) as index (index)}<div class={css.line}><span class={clsx(css.fill, css.number)}></span><span class={clsx(css.fill, css.code)} style:width={CODE_WIDTHS[(index + offset) % CODE_WIDTHS.length] + '%'}></span></div>{/each}</div>{/snippet}
<div class={css.status} role="status">{t('diff.loading')}</div><div aria-hidden="true" data-forge-changes-skeleton="">{#each FILES as file, index (index)}{@const columns = split && file.sides === 2}<div class={clsx(css.file, file.lines === 0 && css.folded)}><div class={css.header}><span class={clsx(css.fill, css.icon)}></span><span class={clsx(css.fill, css.path)} style:width={file.path + '%'}></span><span class={clsx(css.fill, css.counts)}></span><span class={clsx(css.fill, css.box)}></span></div>{#if file.lines > 0}<div class={clsx(css.lines, columns && css.split)}>{@render column(file.lines, index * 5)}{#if columns}{@render column(file.lines, index * 5 + 4)}{/if}</div>{/if}</div>{/each}</div>
