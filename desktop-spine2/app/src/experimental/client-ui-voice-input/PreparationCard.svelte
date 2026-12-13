<!-- Port of PreparationCard (with DownloadProgress and PreparationFailure) in
     client-ui-voice-input/src/client/PreparationCard.tsx: one recognizer's resource readiness and explicit preparation
     controls; a collapsed current-step summary or all Host-owned preparation steps. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import DisclosureRow from '../../primitives/DisclosureRow.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import { IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-voice-input/src/client/VoiceInput.module.css';
  import { providerLabel } from '../../client-modules/packages/experimental/client-ui-voice-input/src/client/guidance.js';

  let { provider, connected, prepare, cancelPreparation, signIn, t } = $props();

  function preparationTone(state) {
    if (state.phase === 'ready' || state.phase === 'standby') return 'done';
    if (state.phase === 'failed') return 'error';
    if (state.phase === 'unprepared' || state.phase === 'cancelled' || state.phase === 'unavailable') return 'idle';
    return 'ongoing';
  }
  function byteText(state) {
    return state.totalBytes === undefined ? t('downloadUnknown', { completed: (state.completedBytes / 1_000_000).toFixed(1) })
      : t('downloadBytes', { completed: (state.completedBytes / 1_000_000).toFixed(1),
        total: (state.totalBytes / 1_000_000).toFixed(1), percent: String(Math.floor(state.completedBytes / state.totalBytes * 100)) });
  }

  const state = $derived(provider.preparation);
  let expanded = $state(false), now = $state(Date.now()), error = $state('');
  let source = $state(''), submitting = $state(false);
  const sources = $derived(provider.downloadSources ?? []);
  const firstSource = $derived(sources[0] ?? '');
  const selectedSource = $derived(sources.includes(source) ? source : sources.length === 1 ? firstSource : '');
  const canPrepare = $derived(['unprepared', 'cancelled', 'failed'].includes(state.phase));
  const current = $derived(state.steps?.find(step => step.status === 'running' || step.status === 'failed' || step.status === 'cancelled'));
  const preparing = $derived(preparationTone(state) === 'ongoing');
  const startedAt = $derived(current?.startedAt ?? ('startedAt' in state ? state.startedAt : undefined));
  $effect(() => {
    if (!preparing || startedAt === undefined) return;
    const timer = setInterval(() => { now = Date.now(); }, 1000);
    return () => { clearInterval(timer); };
  });
  const run = async (action) => {
    error = ''; submitting = true;
    try { await action(); } catch (failure) { error = failure instanceof Error ? failure.message : String(failure); }
    finally { submitting = false; }
  };
  const metric = $derived(state.phase === 'downloading' ? byteText(state)
    : preparing && startedAt !== undefined ? t('elapsed', { seconds: String(Math.max(0, Math.floor((now - startedAt) / 1000))) }) : '');
  const summary = $derived(!connected ? t('reconnecting') : preparing && current ? t(`step.${current.kind}`, { name: provider.name })
    : state.phase === 'downloading' ? t('short.downloading')
      : state.phase === 'failed' ? t('short.failed')
        : state.phase === 'ready' && provider.location === 'cloud' ? t('cloudReady')
          : state.phase === 'unavailable' ? t(`unavailable.${state.reason}`)
            : t(`preparation.${state.phase}`, { name: provider.name }));
  const stepTone = status => status === 'complete' ? 'done' : status === 'running' ? 'ongoing' : status === 'failed' ? 'error' : 'idle';
</script>
{#snippet downloadProgress()}{#if state.phase === 'downloading' && state.totalBytes !== undefined}<progress class={css.progress} aria-label={t('downloadProgress')} value={state.completedBytes} max={state.totalBytes}></progress>{/if}{/snippet}
{#snippet preparationFailure()}{#if !state.download}<p class={css.preparationError} role="alert">{t('preparationFailed', { message: state.message })}</p>{:else}{@const failure = state.download}<div class={css.downloadFailure} role="alert"><p class={css.preparationError}>{t(`download.${failure.reason}`, { resource: failure.resource, status: String(failure.status) })}</p><p>{t(`downloadAdvice.${failure.reason}`)}</p><small class={css.metric}>{t('downloadSource', { source: failure.source })}</small>{#if failure.code}<small class={css.metric}>{t('downloadCode', { code: failure.code })}</small>{/if}</div>{/if}{/snippet}
{#snippet icon()}<StateDot state={preparationTone(state)} size={16} appearance="step" />{/snippet}
{#snippet collapsedContent()}<span class={css.metric} role="status">{metric}</span>{#if state.steps}<IconChevronDownOutlineRegular />{/if}{/snippet}
<section class={css.preparation} data-speech-provider={provider.id}><strong>{providerLabel(provider, t)}</strong>{#if state.phase === 'unprepared' && provider.location === 'host-local' && provider.setupEstimate}<div class={css.setupEstimate}><p>{t('setup.local')}</p><dl><div><dt>{t('setup.disk')}</dt><dd>{t('setup.diskValue', {
  gb: String(provider.setupEstimate.recommendedDiskBytes / 1_000_000_000),
})}</dd></div><div><dt>{t('setup.memory')}</dt><dd>{t('setup.memoryValue', {
  gb: String(provider.setupEstimate.expectedMemoryBytes / 1_000_000_000),
})}</dd></div><div><dt>{t('setup.time')}</dt><dd>{t('setup.timeValue', {
  min: String(provider.setupEstimate.minimumMinutes), max: String(provider.setupEstimate.maximumMinutes),
})}</dd></div></dl><small>{t('setup.estimateNote')}</small></div>{/if}<DisclosureRow {icon}
  title={expanded ? t('preparationSteps') : summary} open={expanded} expandable={(state.steps?.length ?? 0) > 0} expandOnRowClick previewChevron={false}
  onToggle={() => { expanded = !expanded; }} rowClassName={css.summaryRow} titleClassName={css.summaryTitle}
  {collapsedContent}><ol class={css.steps}>{#each state.steps ?? [] as step (step.kind)}<li data-step={step.kind} data-step-state={step.status}
  aria-label={`${t(`step.${step.kind}`, { name: provider.name })} · ${t(`stepStatus.${step.status}`)}`}><StateDot appearance="step" size={16} state={stepTone(step.status)} /><div class={css.stepBody}><span>{t(`step.${step.kind}`, { name: provider.name })}</span>{#if step.status === 'running'}<div class={css.stepProgress}><span class={css.metric} role="status">{metric}</span>{@render downloadProgress()}{#if state.phase === 'downloading'}<small>{state.resource}</small>{/if}</div>{/if}</div></li>{/each}</ol></DisclosureRow>{#if !expanded}{@render downloadProgress()}{/if}{#if state.phase === 'failed'}{@render preparationFailure()}{/if}{#if canPrepare && sources.length > 0}<div class={css.sourceChoice}><label>{t('sourceChoice')}<select aria-label={t('sourceChoice')} value={selectedSource} disabled={!connected || submitting || sources.length === 1}
  onchange={(event) => { source = event.target.value; }}>{#if sources.length > 1}<option value="">{t('sourceAuto')}</option>{/if}{#each sources as origin (origin)}<option value={origin}>{origin === 'https://huggingface.co' ? t('sourceHuggingFace')
  : origin === 'https://hf-mirror.com' ? t('sourceMirror') : origin}</option>{/each}</select></label><small class={css.metric}>{t(selectedSource === '' ? 'sourceAutoHelp' : 'sourceManualHelp')}</small></div>{/if}<div class={css.preparationActions}>{#if state.phase === 'unavailable' && signIn !== undefined}<Button variant="outline" size="sm" disabled={!connected} onClick={signIn}>{t('signIn')}</Button>{/if}{#if canPrepare}<Button variant="outline" size="sm" disabled={!connected || submitting}
  onClick={() => { void run(() => selectedSource === '' ? prepare(provider.id) : prepare(provider.id, { downloadSource: selectedSource })); }}>{t(state.phase === 'unprepared' ? 'prepare' : 'retryPrepare')}</Button>{/if}{#if preparing && state.phase !== 'waking'}<Button variant="ghost" size="sm" disabled={!connected || submitting || state.phase === 'cancelling'}
  onClick={() => { void run(() => cancelPreparation(provider.id)); }}>{t('cancelPrepare')}</Button>{/if}</div>{#if error}<p class={css.preparationError} role="alert">{t('failed', { message: error })}</p>{/if}</section>
