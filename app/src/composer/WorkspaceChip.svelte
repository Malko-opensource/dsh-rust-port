<!-- Port of WorkspaceChip (packages/client/ui-conversation/src/client/skeleton/EmptyHero.tsx:38-62): the always
     interactive workspace selector of the blank-session hero; without a label it shows the "Choose workspace" call to
     action with a closed folder. `buttonRef` receives the button element (the picker anchor). -->
<script>
  import {IconChevronDownOutlineRegular, IconFolderCloseRegular, IconFolderOpenRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/HeroShell.module.css';
  let {buttonRef, label, menuOpen = false, onClick, t} = $props();
  let button = $state();
  $effect(() => {
    const target = buttonRef, node = button;
    if (!target || !node) return;
    target.current = node;
    return () => { if (target.current === node) target.current = null; };
  });
</script>
<button bind:this={button} type="button" class={css.workspace} aria-label={t('hero.chooseWorkspace')} aria-haspopup="menu"
  aria-expanded={menuOpen} onclick={onClick}>{#if label === undefined}<IconFolderCloseRegular className={css.folder} size={16}
  />{:else}<IconFolderOpenRegular className={css.folder} size={16} />{/if}<span class={css.workspaceLabel}>{label ?? t('hero.chooseWorkspace')}</span><IconChevronDownOutlineRegular
  className={css.chevron} size={12} /></button>
