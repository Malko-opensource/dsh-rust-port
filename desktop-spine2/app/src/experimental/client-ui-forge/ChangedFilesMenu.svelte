<!-- Port of ChangedFilesMenu in client-ui-forge/src/client/ChangedFiles.tsx: the files toolbar entry opening the navigator. -->
<script>
  import Menu from '../../primitives/Menu.svelte';
  import { IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ChangedFiles from './ChangedFiles.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangedFiles.module.css';
  let { visible, loading = false, ...props } = $props();
  let open = $state(false);
</script>
{#snippet anchor()}<button type="button" class={css.trigger} aria-haspopup="menu" aria-expanded={visible && open} disabled={props.files.length === 0} onclick={() => { open = !open; }}><span class={css.triggerLabel}>{loading ? props.t('diff.allFilesLoading') : props.t('diff.allFiles', { count: props.files.length })}</span><IconChevronDownOutlineRegular size={12} className={css.triggerChevron} /></button>{/snippet}
{#snippet body()}<ChangedFiles {...props} menu jump={(path) => { open = false; props.jump(path); }} />{/snippet}
<Menu open={visible && open} portal dense align="start" className={css.anchor} listClassName={css.menu} onClose={() => { open = false; }} {anchor} children={body} />
