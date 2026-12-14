<!-- Port of packages/client/ui-shortcuts/src/client/Editor.tsx: inline physical-key recording and revision-aware command
     editing. A released physical combination is saved against the configuration the user reviewed; failures retain the
     draft and allow another recording. -->
<script>
  import { primaryClick } from '../../primitives/control-dom.js';
  import clsx from 'clsx';
  import { untrack } from 'svelte';
  import ShortcutKeys from '../../primitives/ShortcutKeys.svelte';
  import { focusWithoutRing } from '../../ported/packages/client/ui-primitives/src/client/focus.ts';
  import { observeComposition } from '../../ported/packages/client/ui-primitives/src/client/keyboard-composition.ts';
  import { shortcutFailure, shortcutReadFailure } from '../../client-modules/packages/client/ui-shortcuts/src/client/feedback.js';
  import css from '../../ported/packages/client/ui-shortcuts/src/client/Reference.module.css';

  let props = $props();
  const descriptionId = $props.id();
  // One value per prop: a bridged or re-rendered owner passes new prop objects, and the recording effect re-runs only
  // when one of its inputs changes, as the original's dependency list does.
  const config = $derived(props.useConfig(value => value));
  const catalog = $derived(props.useCatalog(value => value));
  const fixed = $derived(props.useFixedCatalog(value => value));
  const describeBinding = $derived(props.describeBinding);
  const recording = $derived(props.recording);
  const t = $derived(props.t);
  const targetId = $derived(props.target.id);
  const runtime = $derived(props.runtime);
  const platform = $derived(props.platform);
  let revision = $state.raw(untrack(() => config.revision));
  let candidate = $state.raw(null);
  let captured = $state(false);
  let busy = $state(false);
  let nativeReady = $state(untrack(() => props.runtime === 'web'));
  let message = $state('');
  let retry = $state.raw(null);
  let recorder = $state(null);
  let mounted = true;
  let writing = false;
  // The recording effect installs reset before the recorder is enabled.
  let restart = () => {};
  const desktopChords = $derived(runtime === 'desktop' && (platform === 'macos' || platform === 'windows'));
  const stale = $derived(revision !== config.revision);
  const report = (text) => { message = text; props.onError(text); };
  async function save(operation, reviewedRevision = revision) {
    if (writing) return;
    writing = true;
    busy = true;
    const result = await props.edit(operation, reviewedRevision);
    if (!mounted) return;
    writing = false;
    busy = false;
    if (result.status === 'saved') props.onSaved();
    else { retry = operation.type === 'set' ? operation.binding : null; report(shortcutFailure(result, [...catalog, ...fixed], t, runtime)); }
  }
  function capture(binding, id) {
    candidate = binding; captured = true; retry = null;
    const described = describeBinding(binding);
    const conflicts = described.conflicts.filter(value => value !== id)
      .map(value => [...catalog, ...fixed].find(row => row.id === value)?.label ?? value);
    if (described.issue !== null) {
      report(t(described.issue));
      return;
    }
    if (conflicts.length > 0) { report(t('conflict', { commands: conflicts.join(', ') })); return; }
    if (stale) { retry = binding; report(t('stale')); return; }
    if (config.status !== 'ready') { report(config.status === 'loading' ? t('not-ready') : shortcutReadFailure(config, runtime, t)); return; }
    void save({ type: 'set', id, binding });
  }
  $effect(() => () => { mounted = false; });
  $effect(() => {
    const deps = { describeBinding, recording, t, targetId, runtime, platform, desktopChords };
    return untrack(() => listen(deps));
  });
  function listen({ describeBinding, recording, t, targetId, runtime, platform, desktopChords }) {
    let disposed = false;
    void recording(true).then(() => { if (!disposed) nativeReady = true; }, () => { if (!disposed) report(t('native-failed')); });
    const composition = observeComposition(document);
    let pending = null;
    let dead = false;
    let blocked = false;
    const held = new Set();
    const reset = () => { pending = null; held.clear(); blocked = false; dead = false; };
    restart = reset;
    const down = (event) => {
      if (composition.guards(event) || event.getModifierState('AltGraph')) { if (desktopChords) reset(); return; }
      if ((!desktopChords || document.activeElement !== recorder) && event.key === 'Escape' && !event.ctrlKey && !event.altKey && !event.metaKey && !event.shiftKey) {
        event.preventDefault(); event.stopPropagation();
        if (!event.repeat && !writing) props.onClose();
        return;
      }
      const commandDeadKey = runtime === 'web' && platform === 'macos' && document.activeElement === recorder
        && event.code === 'KeyN' && event.metaKey && event.altKey && !event.ctrlKey && !event.shiftKey;
      if (event.key === 'Dead' && !commandDeadKey) { if (desktopChords) reset(); dead = true; return; }
      if (dead) { dead = false; return; }
      const modifiers = ['control', 'alt', 'shift', 'meta'].filter(value => ({ control: event.ctrlKey,
        alt: event.altKey, shift: event.shiftKey, meta: event.metaKey })[value]);
      const recordTab = desktopChords || (platform === 'macos' || platform === 'windows') && modifiers.length >= 3;
      if (document.activeElement !== recorder || (event.key === 'Tab' && !recordTab)) return;
      event.preventDefault(); event.stopPropagation();
      if (writing || event.repeat) return;
      if (/^(Control|Alt|Shift|Meta)(Left|Right)$/u.test(event.code)) {
        if (desktopChords && pending !== null) { reset(); candidate = null; captured = false; }
        return;
      }
      if (desktopChords) {
        held.add(event.code);
        if (blocked) return;
        if (held.size > 2) {
          blocked = true; pending = null; report(t('too-many-keys')); return;
        }
      }
      try {
        const codes = [event.code, ...desktopChords ? [...held].filter(value => value !== event.code) : []];
        pending = describeBinding({ code: codes[0], ...(codes[1] === undefined ? {} : { secondCode: codes[1] }), modifiers }).binding;
        candidate = pending; captured = desktopChords; message = ''; retry = null;
      } catch (_error) { blocked = desktopChords; pending = null; report(t('unsupported-key')); }
    };
    const up = (event) => {
      held.delete(event.code);
      if (desktopChords && document.activeElement === recorder) { event.preventDefault(); event.stopPropagation(); }
      const binding = pending !== null && (pending.code === event.code || pending.secondCode === event.code
        || pending.modifiers.some(modifier => modifier === event.code.replace(/(Left|Right)$/u, '').toLowerCase())) ? pending : null;
      if (binding !== null) { pending = null; blocked = desktopChords; }
      // macOS can omit the character keyup while Command is held.
      if (desktopChords && (held.size === 0 || platform === 'macos' && /^Meta(Left|Right)$/u.test(event.code))) { held.clear(); blocked = false; }
      if (binding === null) return;
      capture(binding, targetId);
    };
    const blur = () => { reset(); if (desktopChords) { candidate = null; captured = false; } };
    const focus = () => { if (document.activeElement !== recorder) blur(); };
    document.addEventListener('keydown', down, true);
    document.addEventListener('keyup', up, true);
    window.addEventListener('blur', blur);
    if (desktopChords) {
      document.addEventListener('focusin', focus, true);
      document.addEventListener('compositionstart', blur, true);
    }
    return () => {
      disposed = true;
      composition.dispose();
      document.removeEventListener('keydown', down, true);
      document.removeEventListener('keyup', up, true);
      window.removeEventListener('blur', blur);
      document.removeEventListener('focusin', focus, true);
      document.removeEventListener('compositionstart', blur, true);
      void recording(false).catch(() => { /* The owning window may already be closed. */ });
    };
  }
  $effect(() => {
    const element = recorder;
    if (nativeReady && element !== null) untrack(() => { focusWithoutRing(element); });
  });
  const readonly = $derived(busy || stale || config.status !== 'ready');
  const help = $derived(desktopChords ? '' : t(runtime === 'web'
    ? platform === 'windows' ? 'windows-web-help' : platform === 'macos' ? 'macos-web-help' : 'web-help' : 'record-help'));
</script>

<div class={css.inlineEditor} role="group" aria-label={props.target.label} data-shortcut-modal="shortcut-edit" aria-busy={busy}><div class={css.inlineControls}><button type="button" class={css.inlineAction} disabled={readonly} onclick={primaryClick(() => { void save({ type: 'reset', id: props.target.id }); })}>{t('reset')}</button>{#if props.target.binding !== null}<button type="button" class={css.inlineAction} disabled={readonly} onclick={primaryClick(() => { void save({ type: 'set', id: props.target.id, binding: null }); })}>{t('clear')}</button>{/if}<button bind:this={recorder} type="button" class={clsx(css.recorder, message && css.invalid)} disabled={!nativeReady} aria-disabled={busy || !nativeReady} onblur={() => { restart(); }} aria-label={t('record')} aria-invalid={message !== ''} aria-describedby={descriptionId} onclick={primaryClick(() => { if (!writing) { restart(); captured = false; message = ''; retry = null; } })}>{#if captured && message === ''}<ShortcutKeys keys={describeBinding(candidate).keys} className={css.recorded} />{:else}{t('record')}{/if}</button></div><span id={descriptionId} class={css.srOnly}>{message || help}</span>{#if stale}<div class={css.review}><span>{t('stale')}</span><button type="button" class={css.inlineAction} disabled={busy} onclick={primaryClick(() => { revision = config.revision; message = ''; })}>{t('review')}</button></div>{/if}{#if retry !== null && !stale}<button type="button" class={css.inlineAction} disabled={readonly} onclick={primaryClick(() => { capture(retry, props.target.id); })}>{t('retry-save')}</button>{/if}</div>
