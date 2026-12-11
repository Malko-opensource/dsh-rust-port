<script>
  import Modal from '../primitives/Modal.svelte';
  import SegmentedTabs from '../primitives/SegmentedTabs.svelte';
  import JsonBlock from '../primitives/JsonBlock.svelte';
  import RequestTimingView from '../trajectory-cell/RequestTimingView.svelte';
  import timingCss from '../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css';
  import RequestUsagePanel from '../trajectory-cell/RequestUsagePanel.svelte';
  import {requestUsage,trajectoryRequestNumbers} from '../trajectory-cell/request-numbers.js';
  import * as dictionaries from '../client-modules/packages/client/ui-trajectory/src/client/locales.js';
  import * as chatDictionaries from '../ported/packages/client/ui-chat/src/client/locale.ts';

  let {language, selectedRequest: request, trajectory, completeHistory, loading, error, onClose, closeLabel} = $props();
  const id = $props.id();
  let tab = $state('summary');
  const words = $derived(dictionaries[language] ?? dictionaries.en);
  const chatWords = $derived(chatDictionaries[language] ?? chatDictionaries.en);
  const translate = (dictionary, key, params) => dictionary[key].replace(/\{(\w+)\}/g,
    (token, name) => params && name in params ? String(params[name]) : token);
  const t = (key, params) => translate(words, key, params);
  const truncated = total => translate(chatWords, 'json.truncated', {total});
  const elapsed = milliseconds => {
    if (!Number.isFinite(milliseconds)) return t('timing.notRecorded');
    const time = Math.max(0, milliseconds);
    return time < 1000 ? t('unit.milliseconds', {value: Math.round(time)})
      : t('unit.seconds', {value: (time / 1000).toFixed(time < 10000 ? 2 : 1)});
  };
  const tabs = $derived(['summary', 'options', 'usage', 'timing']
    .filter(value => value !== 'options' || request?.requestConfig)
    .map(value => ({value, label: t('tab.' + value), id: id + '-' + value, panelId: id + '-panel-' + value})));
  const active = $derived(tabs.find(item => item.value === tab) ?? tabs[0]);
  const numbered = $derived(trajectory && completeHistory ? trajectoryRequestNumbers(trajectory,t) : []);
  const sessionDetails = $derived(request && numbered.find(item => item.seq === request.startSeq));
  const title = $derived(sessionDetails === undefined ? t('view.trajectory')
    : t(request.purpose === 'compaction' ? 'request.labelCompaction' : 'request.label', {request: sessionDetails.number}));
  const provider = $derived(request?.provider ?? request?.providerMetadata?.provider ?? request?.requestConfig?.provider);
  const model = $derived(request?.model ?? request?.providerMetadata?.model ?? request?.requestConfig?.model);
  const usage = $derived(request?.usage);
  const selectedUsage = $derived(sessionDetails?.usage ?? requestUsage(usage ?? (request?.purpose === 'assistant'
    ? trajectory?.eventNodes.findLast(node => node.kind === 'assistant' && node.turn === request.turn && node.step === request.step)?.usage
    : undefined)));
  const result = $derived(trajectory?.eventNodes.find(node => node.seq === request?.resultSeq && node.kind === 'assistant'));
  const timingRequest = $derived(sessionDetails ?? (request && trajectory
    ? trajectoryRequestNumbers(trajectory,t).find(item => item.seq === request.startSeq) : undefined));
</script>

{#snippet row(label, value)}
  <div><dt>{t(label)}</dt><dd>{value}</dd></div>
{/snippet}

<Modal open={true} {onClose} {closeLabel} {title}>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if loading}<p role="status">{t('status.pending')}</p>{/if}
  {#if request}
    <SegmentedTabs items={tabs} value={active.value} onChange={value => tab = value} label={title}/>
    {#each tabs as item (item.value)}
      <div class="panel" id={item.panelId} role="tabpanel" aria-labelledby={item.id} tabindex="0" hidden={active !== item}>
        {#if active === item}
          {#if item.value === 'summary'}
            <dl>
              {@render row('details.status', t(request.status === 'error' ? 'status.failed'
                : request.status === 'complete' ? 'status.completed' : 'status.pending'))}
              {#if request.purpose === 'compaction'}
                {@render row('details.purpose', t('request.compactionPurpose'))}
              {/if}
              {#if provider !== undefined}{@render row('details.provider', provider)}{/if}
              {#if model !== undefined}{@render row('details.model', model)}{/if}
              {#if result?.blocks}{@render row('details.toolCalls', result.blocks.filter(block => block.kind === 'tool-call').length)}{/if}
              {#if request.error !== undefined}
                {@render row(request.status !== 'error' && request.retry !== undefined ? 'details.lastAttemptError' : 'details.error',
                  request.errorCode === 'AUTH' ? t('details.failure.auth') : request.error)}
              {/if}
              {#if request.retry !== undefined}
                {@render row('details.retry', request.maxRetries === undefined ? request.retry
                  : t('request.retryProgress', {retry: request.retry, maximum: request.maxRetries}))}
              {/if}
              {#if request.retryDelayMs !== undefined}{@render row('details.retryDelay', elapsed(request.retryDelayMs))}{/if}
            </dl>
            {#if timingRequest}
              <section class={timingCss.overviewSection}>
                <h3 class={timingCss.overviewHeading}>
                  <button type="button" class={timingCss.overviewTitle} onclick={() => tab = 'timing'}>{t('tab.timing')}</button>
                </h3>
                <RequestTimingView snapshot={trajectory} request={timingRequest} preview {t}/>
              </section>
            {/if}
          {:else if item.value === 'options'}
            <JsonBlock label={t('options.json')} payload={request.requestConfig} defaultOpen truncatedLabel={truncated}/>
          {:else if item.value === 'usage'}
            <RequestUsagePanel usage={selectedUsage} cumulative={sessionDetails?.cumulativeUsage ?? (completeHistory ? selectedUsage : undefined)} {t}/>
          {:else}
            <RequestTimingView snapshot={trajectory} request={timingRequest} {t}/>
          {/if}
        {/if}
      </div>
    {/each}
  {:else if !loading && !error}
    <p>{t('timing.notRecorded')}</p>
  {/if}
</Modal>

<style>
  .panel { margin-block-start: .75rem; overflow-wrap: anywhere; }
  dl { display: grid; gap: .6rem; margin: 0; }
  dl div { display: grid; grid-template-columns: minmax(6rem, 1fr) 2fr; gap: .75rem; }
  dt { font-weight: 600; }
  dd { margin: 0; white-space: pre-wrap; }
</style>
