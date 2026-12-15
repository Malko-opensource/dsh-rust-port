<!-- Port of packages/client/ui-sidebar-terminal/src/client/TerminalTitle.tsx @ 841f76d: live terminal names in docked and
     floating tab chrome, editable in place on double-click. -->
<script>
  import { untrack } from 'svelte';
  import { IconApiOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import Tag from '../primitives/Tag.svelte';
  import css from '../ported/packages/client/ui-sidebar-terminal/src/client/TerminalTitle.module.css';

  let { useTabInfo, useTerminal, view, t } = $props();
  const tab = $derived(useTabInfo().tab);
  const title = $derived(useTerminal(tab.id, state => state?.info?.title ?? state?.title) ?? tab.title);
  const agentControl = $derived(useTerminal(tab.id, state => state?.info?.origin === 'agent' && state.info.control === 'agent'));
  const sandboxMode = $derived(useTerminal(tab.id, state => state?.info?.origin === 'agent' ? state.info.sandboxMode : undefined));
  const sandboxHint = $derived(sandboxMode === 'read-only' ? t('badge.readOnlyHint') : sandboxMode === 'workspace-write' ? t('badge.workspaceWriteHint') : undefined);
  let editing = $state(false);
  let input = $state();
  let label = $state();
  let cancelled = false;
  $effect(() => {
    if (editing) return;
    // Dockkit captures the pointer on its drag handle, which receives the double-click.
    const chip = label?.closest('[data-dockkit-tab], [data-dockkit-float-grip]');
    const rename = (event) => {
      event.stopPropagation();
      cancelled = false;
      editing = true;
    };
    chip?.addEventListener('dblclick', rename);
    return () => { chip?.removeEventListener('dblclick', rename); };
  });
  $effect(() => {
    if (!editing) return;
    input?.focus();
    input?.select();
  });
  function onblur(event) {
    editing = false;
    const next = event.currentTarget.value.trim();
    if (!cancelled && next !== '' && next !== title) void view(tab.id).rename(next);
  }
  function onkeydown(event) {
    event.stopPropagation();
    // Some IMEs report composition only through keyCode 229.
    if (event.isComposing || event.keyCode === 229) return;
    if (event.key === 'Escape') {
      cancelled = true;
      event.currentTarget.blur();
    } else if (event.key === 'Enter') event.currentTarget.blur();
  }
  const stop = event => { event.stopPropagation(); };
  // React mounts an uncontrolled input by writing its value from defaultValue, which marks the field dirty: a later
  // defaultValue (a host title arriving mid-edit) then updates only the default, and Enter sends the text the edit
  // started with. Svelte's defaultValue alone leaves the field clean, so its value would follow the new title.
  function startValue(node) { node.value = untrack(() => title); }
</script>

<!-- The badge precedes the name because the tab's close button covers the end of the title. One badge at a time:
     Agent control first, then the sandbox of a taken-over terminal. -->
<IconApiOutlineRegular size={16} />{#if agentControl}<span class={css.badge} title={sandboxHint === undefined ? t('badge.agentHint') : `${t('badge.agentHint')} ${sandboxHint}`}><Tag tone="info">{t('badge.agent')}</Tag></span>{:else if sandboxHint !== undefined}<span class={css.badge} title={sandboxHint}><Tag tone="neutral">{t('badge.sandbox')}</Tag></span>{/if}{#if editing}<input bind:this={input} class={css.name} defaultValue={title} {@attach startValue} maxlength={120} aria-label={t('rename')}
  onpointerdown={stop} onclick={stop} ondblclick={stop} {onblur} {onkeydown} />{:else}<span bind:this={label} class={css.title}>{title}</span>{/if}
