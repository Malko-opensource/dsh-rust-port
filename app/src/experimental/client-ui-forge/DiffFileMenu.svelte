<!-- Port of FileMenu in client-ui-forge/src/client/DiffFile.tsx: a file's actions, which live only while their owning tab is
     visible, then the plugin rows `handlers.fileMenu` draws through `forge.changes.file.menu` while the menu is open. -->
<script>
  import ForwardSlot from '../../ForwardSlot.svelte';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import { primaryClick } from '../../primitives/control-dom.js';
  import { IconEllipsisOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  let { name, file, handlers, t } = $props();
  let menuOpen = $state(false);
  const dismiss = () => { menuOpen = false; };
</script>
{#snippet anchor()}<button type="button" class={css.tool} aria-haspopup="menu" aria-expanded={menuOpen} aria-label={t('diff.moreActions', { name })} onclick={primaryClick(() => { menuOpen = !menuOpen; })}><IconEllipsisOutlineRegular /></button>{/snippet}
{#snippet body()}{#each handlers.actions(file) as action (action.label)}<MenuItemButton separatorBefore={action.separated === true} disabled={action.disabled === true} onSelect={() => {
  menuOpen = false;
  action.run();
}}>{t(action.label)}</MenuItemButton>{/each}{#if menuOpen}{@const plugins = handlers.fileMenu(file, dismiss)}<div class={css.menuPlugins}>{#if plugins != null}<ForwardSlot request={plugins} />{/if}</div>{/if}{/snippet}
<Menu open={menuOpen} portal align="end" dense autoFocus onClose={dismiss} {anchor} children={body} />
