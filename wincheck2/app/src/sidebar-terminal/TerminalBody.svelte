<!-- Port of packages/client/ui-sidebar-terminal/src/client/terminal.tsx (TerminalBody) @ 841f76d: sidebar terminal screen
     and connection recovery. The xterm screen is TerminalScreen.svelte, mounted only while the view has terminal info. -->
<script>
  import Button from '../primitives/Button.svelte';
  import { IconPlusOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-sidebar-terminal/src/client/terminal.module.css';
  import TerminalScreen from './TerminalScreen.svelte';
  import ModelMount from './ModelMount.svelte';

  let { useTabInfo, useTerminal, useTheme, view, t } = $props();
  const tab = $derived(useTabInfo().tab);
  const theme = $derived(useTheme(value => value));
  const model = $derived(view(tab.id));
  const state = $derived(useTerminal(tab.id));
  const error = $derived(state === undefined || state.phase === 'disconnected' ? undefined
    : state.issue === undefined ? state.error ?? state.info?.error : t(state.issue));
  const status = $derived.by(() => {
    if (state === undefined) return undefined;
    if (state.phase === 'idle' || state.phase === 'loading') return t('loading');
    if (state.phase === 'creating' || state.phase === 'connecting' || state.phase === 'disconnected') return t(state.phase);
    if (state.info?.state === 'exited') return t('exited', { code: String(state.info.exitCode ?? '—') });
    if (state.info?.state === 'failed') return t('unavailable');
    if (state.phase === 'closed') return t('closed');
    return undefined;
  });
  const ended = $derived(state?.info?.state === 'exited' || state?.phase === 'closed');
  const retry = $derived(!ended && (state?.phase === 'failed' || state?.phase === 'disconnected'));
  const readOnly = $derived(state?.phase === 'connected' && state.info?.state === 'running' && !state.writable);
  function openNew() { tab.actions.openTab('terminal', { replaceTab: true }); }
</script>

{#snippet actionIcon()}<span class={css.actionIcon} aria-hidden="true"><IconPlusOutlineRegular /></span>{/snippet}
{#snippet newTerminal()}<Button variant="primary" size={state.issue === 'missingTerminal' ? 'md' : 'sm'} icon={actionIcon}
  onClick={openNew}>{t('new')}</Button>{/snippet}
{#if state !== undefined}{#if state.issue === 'missingTerminal'}<section class={css.root} data-sidebar-terminal="true"><div
  class={css.empty}><svg width="36" height="36" viewBox="0 0 28 28" fill="none" aria-hidden="true"><rect x="3" y="5" width="22"
  height="19" rx="3" fill="#17191d" /><path d="m8 10 4 4-4 4M15 18h5" stroke="#fff" stroke-width="1.7" stroke-linecap="round"
  stroke-linejoin="round" /></svg><p class={css.emptyMessage} role="alert">{t('missingTerminal')}</p>{@render newTerminal()}</div></section
>{:else}<section class={css.root} data-sidebar-terminal="true">{#if status !== undefined || retry || readOnly}<div class={css.status}
  role="status">{#if status !== undefined}{status}{/if}{#if readOnly}{t('readonly')} <Button variant="outline" size="sm"
  onClick={() => { model.connect(); }}>{t('control')}</Button>{/if}{#if retry}{#if state.info === undefined}<Button variant="outline"
  size="sm" onClick={() => { void model.refresh(); }}>{t(state.phase === 'disconnected' ? 'reconnect' : 'retry')}</Button
  >{:else}<Button variant="outline" size="sm" onClick={() => { model.connect(); }}>{t('reconnect')}</Button>{/if}{/if}{#if ended}{@render
  newTerminal()}{/if}</div>{/if}{#if state.info !== undefined}<TerminalScreen {state} {model} visible={tab.visible} label={t('title')}
  {theme} />{/if}{#if error !== undefined}<p class={css.error} role="alert">{t('failed', { message: error })}</p>{/if}</section>{/if}{/if}<ModelMount {model} />
