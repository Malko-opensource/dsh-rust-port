<script>
  import {onDestroy, untrack} from 'svelte';
  import {appendTrajectoryPartialLayout, deriveTrajectoryLayout} from '../client-modules/packages/client/ui-trajectory/src/client/layout.js';
  import {trajectoryTimelineFocusIndexes} from '../client-modules/packages/client/ui-trajectory/src/client/timeline.js';
  import {trajectoryRecordId, formatElapsedSeconds} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js';
  import {toAssistantBlocks} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-event-projection.js';
  import {HISTORY_PAGE_NODES, containsCall, lastCellIndex, timelineBlock, partialStructureSignature} from './trajectory-resident-page.js';
  import TrajectoryViewport from './TrajectoryViewport.svelte';
  import {COLLAPSED_SUMMARY_LABEL_KEY, flattenRecords, filterRecords, requestKey, collapseTurnRecords,
    assistantToolCalls, collapseCallRecords, parentRecords} from './trajectory-folds.js';
  import {TrajectorySearchIndex} from './trajectory-search-index.js';
  import {trajectoryPreviewText} from './trajectory-preview.js';
  import * as dictionaries from '../client-modules/packages/client/ui-trajectory/src/client/locales.js';
  import * as chatDictionaries from '../ported/packages/client/ui-chat/src/client/locale.ts';
  import JsonBlock from '../primitives/JsonBlock.svelte';
  import ImageGallery from '../attachments/ImageGallery.svelte';
  import {codeProgram} from '../client-modules/packages/client/ui-trajectory/src/client/code-program.js';
  import ProgramOutputActions from '../trajectory-cell/ProgramOutputActions.svelte';
  import {hasResultTab} from './trajectory-result-controls.js';
  import TrajectoryResult from './TrajectoryResult.svelte';
  import TokenRows from '../trajectory-cell/TokenRows.svelte';
  import tableCss from '../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css';
  import {TrajectoryToolbar} from '../trajectory-toolbar/index.js';
  import TrajectoryTimeline from './TrajectoryTimeline.svelte';

  let {language, snapshot, active, watchToolResult, inspectorVisible = true, callFocus, onCallApplied, busy, hasMore, loadOlder, error, reload, inspectRequest, inspectCompaction, retryLabel, loadImage, imageLabels, fileDrag, getTriggerProps} = $props();
  const words = $derived(dictionaries[language] ?? dictionaries.en);
  const chatWords = $derived(chatDictionaries[language] ?? chatDictionaries.en);
  const t = $derived((key, values) => (words[key] ?? key).replace(/\{(\w+)\}/g,
    (token, name) => values && name in values ? String(values[name]) : token));
  const truncate = total => chatWords['json.truncated'].replace('{total}', String(total));
  const search = new TrajectorySearchIndex();
  let query = $state('');
  let actualDuration = $state(false);
  let actualTime = $state(false);
  let range = $state.raw(null);
  let selectedId = $state();
  const inspectorId = $props.id();
  let detailTab = $state('overview');
  let recentDetailTab = 'overview';
  function activateDetail(tab) {
    recentDetailTab = tab;
    detailTab = tab;
  }
  $effect(() => {
    if (!inspectorVisible) activateDetail('overview');
  });
  let scrollRequest = $state.raw();
  let folded = $state.raw({turn:new Set(), assistant:new Set(), tool:new Set()});
  const mode = $derived(actualDuration ? (actualTime ? 'actual' : 'duration') : (actualTime ? 'time' : 'sequence'));
  const assistantRequests = $derived(new Map(snapshot?.requests.filter(request => request.purpose === 'assistant')
    .map(request => ['assistant\0' + request.turn + '\0' + request.step, request])));
  const requestsBySeq = $derived(new Map(snapshot?.requests.map(request => [request.startSeq, request])));
  const partial = $derived.by(() => {
    const durable = snapshot?.partial ?? null;
    if (!active?.blocks.length) return durable;
    const liveRequest = assistantRequests.get('assistant\0' + active.turn + '\0' + active.step);
    if (liveRequest && liveRequest.status !== 'running') return durable;
    return {
      turn: active.turn, step: active.step, blocks: toAssistantBlocks(active.blocks),
      timing: {
        stepStartTime: liveRequest?.startedAt ?? null,
        firstTokenTime: durable?.turn === active.turn && durable.step === active.step
          ? durable.timing?.firstTokenTime ?? null : null,
      },
    };
  });
  let retired = false;
  onDestroy(() => { retired = true; });
  let tailSeq = $state();
  let nodeLimit = $state(HISTORY_PAGE_NODES);
  const nodes = $derived(snapshot?.eventNodes ?? []);
  const latestSeq = $derived(nodes.at(-1)?.seq);
  const tailIndex = $derived(nodes.findLastIndex(node => node.seq <= (tailSeq ?? latestSeq)));
  const endIndex = $derived(tailIndex < 0 && latestSeq !== undefined ? nodes.length : tailIndex + 1);
  const startIndex = $derived(Math.max(0, endIndex - nodeLimit));
  const windowNodes = $derived(startIndex ? nodes.slice(startIndex) : nodes);
  const firstSeq = $derived(windowNodes[0]?.seq ?? 0);
  const windowRequests = $derived(startIndex
    ? snapshot.requests.filter(request => request.startSeq >= firstSeq || (request.resultSeq ?? -1) >= firstSeq)
    : snapshot?.requests);
  $effect(() => {
    if (latestSeq !== undefined && (tailSeq === undefined || tailIndex < 0)) tailSeq = latestSeq;
  });
  $effect(() => {
    if (!callFocus || !startIndex) return;
    const id = callFocus.callId;
    const at = nodes.findIndex(node => node.kind === 'assistant'
      ? node.blocks.some(block => block.kind === 'tool-call' && block.callId === id)
      : node.kind === 'tool-result' && containsCall([node], id));
    if (at >= 0 && at < startIndex) nodeLimit += startIndex - at;
  });
  async function loadEarlierHistory() {
    if (!startIndex && !await loadOlder?.()) return false;
    if (retired) return false;
    nodeLimit += HISTORY_PAGE_NODES;
    return true;
  }
  const partialTurn = $derived(partial?.turn);
  const partialStep = $derived(partial?.step);
  const finalized = $derived.by(() => {
    if (!snapshot) return {turns:[], lastIndex:0};
    const layout = deriveTrajectoryLayout({
      nodes: windowNodes, eventLocations: snapshot.eventLocations,
      partial: partialTurn === undefined ? null : {turn:partialTurn, step:partialStep, blocks:[]},
      systemPrompts: snapshot.systemPrompts, requests: windowRequests,
      runningCalls: snapshot.runningCalls, callSchemas: snapshot.callSchemas,
    }, t);
    return {turns:layout, lastIndex:lastCellIndex(layout)};
  });
  const turns = $derived(appendTrajectoryPartialLayout(finalized.turns, partial, finalized.lastIndex, t));
  const timelineSignature = $derived(partialStructureSignature(partial));
  const stepStart = $derived(partial?.timing?.stepStartTime);
  const firstToken = $derived(partial?.timing?.firstTokenTime);
  const timelinePartial = $derived.by(() => {
    timelineSignature; partialTurn; partialStep; stepStart; firstToken;
    return untrack(() => partial === null ? null : {
      turn:partial.turn, step:partial.step, blocks:partial.blocks.map(timelineBlock),
      ...(partial.timing === undefined ? {} : {timing:partial.timing}),
    });
  });
  const timelineTurns = $derived(appendTrajectoryPartialLayout(finalized.turns, timelinePartial, finalized.lastIndex, t));
  const records = $derived(flattenRecords(turns));
  const byIndex = $derived(new Map(records.map(record => [record.cell.index, record])));
  const identities = $derived(new Map(records.map(({cell}) => [trajectoryRecordId(cell), cell])));
  const selected = $derived(identities.get(selectedId));
  const resultTab = $derived(selected !== undefined && hasResultTab({cell:selected}));
  const selectedProgram = $derived(resultTab ? codeProgram(selected) : undefined);
  const showingResult = $derived(inspectorVisible && resultTab && detailTab === 'output');
  const relatives = $derived(selected ? parentRecords(records, byIndex.get(selected.index)) : {});
  const selectedCalls = $derived(selected?.kind === 'message'
    ? selected.sourceBlocks?.filter(block => block.type === 'tool-call') ?? [] : []);
  const focused = $derived(range === null ? null : trajectoryTimelineFocusIndexes(timelineTurns, range, mode));
  const matches = $derived.by(() => {
    search.update([turns]);
    const ids = search.search(query);
    if (ids === null) return null;
    return new Set([...ids].map(id => identities.get(id)?.index));
  });
  const request = $derived(selected && (assistantRequests.get(selected.recordId) ??
    (selected.requestOnly || selected.kind === 'compacted' ? requestsBySeq.get(selected.sourceSeq) : undefined)));
  const sourceImages = $derived((selected?.sourceBlocks ?? []).filter(block => block.attachment)
    .map(({attachment}) => ({attachment})));
  const resultImages = $derived((selected?.outputBlocks ?? []).filter(block => block.attachment)
    .map(({attachment}) => ({attachment})));
  const eligible = $derived.by(() => {
    const ids = {turn:new Set(), assistant:new Set(), tool:new Set()};
    for (const turn of turns) {
      const cells = turn.groups.flatMap(group => group.cells);
      if (turn.turn !== null && cells.filter(cell => !cell.requestOnly && cell.kind !== 'system').length > 1)
        ids.turn.add(turn.turn);
      for (const [index, cell] of cells.entries()) {
        const next = cells[index + 1]?.kind;
        if (cell.kind === 'message' && (next === 'tool' || next === 'subtool'))
          ids.assistant.add(trajectoryRecordId(cell));
      }
      for (const group of turn.groups) {
        for (const [index, cell] of group.cells.entries()) {
          if (cell.kind === 'tool' && group.cells[index + 1]?.kind === 'subtool')
            ids.tool.add(trajectoryRecordId(cell));
        }
      }
    }
    return ids;
  });
  const requestGroups = $derived.by(() => {
    const keys = new Set();
    for (const request of snapshot?.requests ?? []) {
      const title = request.purpose === 'compaction'
        ? t('group.compaction', {seq:request.startSeq}) : t('group.step', {step:request.step});
      keys.add(requestKey(request.turn, title));
    }
    for (const node of snapshot?.eventNodes ?? []) {
      if (node.kind === 'assistant' && node.step > 0)
        keys.add(requestKey(node.turn, t('group.step', {step:node.step})));
    }
    return keys;
  });
  const visible = $derived.by(() => {
    if (matches !== null) return filterRecords(records, matches);
    const withTurns = collapseTurnRecords(records, folded.turn, requestGroups, t);
    const withCalls = collapseCallRecords(withTurns, folded.assistant, 'assistant', t);
    return collapseCallRecords(withCalls, folded.tool, 'tool', t);
  });

  function allFolded(kind) {
    return eligible[kind].size > 0 && [...eligible[kind]].every(key => folded[kind].has(key));
  }

  function toggleAll(kind) {
    changeFold(kind, eligible[kind], !allFolded(kind));
  }

  function changeFold(kind, keys, collapse) {
    const changed = new Set(folded[kind]);
    for (const key of keys) {
      if (collapse) changed.add(key);
      else changed.delete(key);
    }
    folded = {...folded, [kind]:changed};
  }
  function toggle(kind, key) {
    changeFold(kind, [key], !folded[kind].has(key));
  }

  function expandSummary(record) {
    const kind = record.collapsedSummaryKind;
    changeFold(kind, [kind === 'turn' ? record.turn : trajectoryRecordId(record.cell)], false);
  }

  function doubleClick(record) {
    if (record.turn !== null && folded.turn.has(record.turn)) toggle('turn', record.turn);
    else if (record.cell.kind === 'message' && assistantToolCalls(records, record.cell.index).length)
      toggle('assistant', trajectoryRecordId(record.cell));
    else if (record.turnStart && eligible.turn.has(record.turn)) toggle('turn', record.turn);
  }

  function label(cell) {
    if (!cell.requestOnly) return t('kind.' + cell.kind);
    return t(cell.isError ? 'status.failed' : 'status.pending');
  }

  function preview(cell) {
    if (cell.previewMarkdown !== undefined)
      return [cell.text, trajectoryPreviewText(cell.previewMarkdown)].filter(Boolean).join(' · ');
    return cell.text || trajectoryPreviewText(cell.resultPreviewMarkdown ?? cell.result ?? '');
  }

  function describe(index) {
    const cell = byIndex.get(index)?.cell;
    return cell && [label(cell), preview(cell)].filter(Boolean).join(' · ');
  }

  function select(index) {
    const record = byIndex.get(index);
    if (!record) return;
    if (focused !== null && !focused.has(index)) range = null;
    selectedId = trajectoryRecordId(record.cell);
    detailTab = hasResultTab(record) ? recentDetailTab : 'overview';
  }

  function openSummary(target) {
    if (!target) return;
    if (folded.turn.has(target.turn)) changeFold('turn', [target.turn], false);
    const {kind} = target.cell;
    if (kind === 'tool' || kind === 'subtool') {
      const at = records.indexOf(target);
      let findTool = kind === 'subtool';
      for (let i = at - 1; i >= 0; i--) {
        const candidate = records[i];
        if (findTool && candidate.cell.kind !== 'subtool') {
          findTool = false;
          const id = trajectoryRecordId(candidate.cell);
          if (candidate.cell.kind === 'tool' && folded.tool.has(id)) changeFold('tool', [id], false);
        }
        if (candidate.turn !== target.turn) break;
        if (candidate.cell.kind === 'message') {
          const id = trajectoryRecordId(candidate.cell);
          if (folded.assistant.has(id)) changeFold('assistant', [id], false);
          break;
        }
      }
    }
    selectedId = trajectoryRecordId(target.cell);
    activateDetail('overview');
  }

  $effect(() => {
    const focus = callFocus;
    if (!focus) return;
    const target = records.find(record => record.cell.callId === focus.callId);
    if (!target) return;
    untrack(() => {
      openSummary(target);
      scrollRequest = {id:trajectoryRecordId(target.cell)};
      onCallApplied?.(focus);
    });
  });

  function focusTimeline(index) {
    const record = byIndex.get(index);
    if (record) scrollRequest = {id:trajectoryRecordId(record.cell)};
  }

  function selectTimeline(index) {
    range = null;
    select(index);
    if (selectedId !== undefined) scrollRequest = {id:selectedId};
  }

</script>

<div class="trajectory">
  <TrajectoryToolbar {t} {actualDuration} {actualTime}
    onActualDurationChange={next => { actualDuration = next; range = null; }}
    onActualTimeChange={next => { actualTime = next; range = null; }}
    allTurnsCollapsed={allFolded('turn')} onToggleAllTurns={() => toggleAll('turn')}
    allAssistantsCollapsed={allFolded('assistant')} onToggleAllAssistants={() => toggleAll('assistant')}
    allSubCallsCollapsed={allFolded('tool')} onToggleAllSubCalls={() => toggleAll('tool')}
    searchQuery={query} onSearchQueryChange={value => query = value}/>
  <TrajectoryTimeline turns={timelineTurns} {t} {mode} selectedIndex={selected?.index ?? null} searchMatchIndexes={matches} {range} {describe}
    hasEarlierRecords={startIndex > 0 || hasMore}
    onLoadEarlier={startIndex > 0 || (loadOlder && !error) ? loadEarlierHistory : undefined}
    onRangeChange={value => range = value} onRecordSelect={selectTimeline} onRecordFocus={focusTimeline}/>
  {#if error}
    <p role="alert">{error} <button type="button" onclick={reload}>{retryLabel}</button></p>
  {/if}
  <div class="grid">
    <div class="ledger">
      <TrajectoryViewport records={visible} {t} {focused} {scrollRequest} hasMore={startIndex > 0 || hasMore}
        loadOlder={startIndex > 0 || (loadOlder && !error) ? loadEarlierHistory : undefined} historyStartSeq={firstSeq}
        initialLoading={busy && !snapshot} olderLoading={busy && !!snapshot}
        onScrollApplied={applied => { if (scrollRequest === applied) scrollRequest = undefined; }}>
        {#snippet row(record, i)}
          {@const cell = record.cell}
          {@const turnTitle = record.turn === null ? t('section.betweenTurns') : t('turn.label', {turn:record.turn})}
          {#if i === 0 || visible[i - 1].section !== record.section}
            <h2>
              {#if eligible.turn.has(record.turn)}
                <button type="button" aria-expanded={!folded.turn.has(record.turn)} onclick={() => toggle('turn', record.turn)}>{turnTitle}</button>
              {:else}{turnTitle}{/if}
            </h2>
          {/if}
          {#if record.groupStart}<h3>{record.group} {turns[record.section].groups.find(group => group.title === record.group)?.description ?? ''}</h3>{/if}
          {#if record.collapsedSummaryKind}
            <button type="button" class="summary" data-collapsed-summary={record.collapsedSummaryKind}
              aria-label={t('request.collapsedSummary', {kind:t(COLLAPSED_SUMMARY_LABEL_KEY[record.collapsedSummaryKind]), summary:record.collapsedSummary})}
              onclick={() => expandSummary(record)}><span aria-hidden="true">…</span>{record.collapsedSummary}</button>
          {:else if cell.requestOnly}
            {@const boundary = requestsBySeq.get(cell.sourceSeq)}
            {#if boundary}
              <button type="button" class="record" data-request-only="true" onclick={() =>
                boundary.purpose === 'compaction' ? inspectCompaction(boundary.startSeq) : inspectRequest(boundary.turn, boundary.step)}>
                <span>{label(cell)}</span><span>{preview(cell)}</span><span>{t('tab.summary')}</span>
              </button>
            {/if}
          {:else}
            {@const notice = cell.kind === 'context' && cell.sourceBlocks?.length === 1 &&
              ['tool-addition', 'tool-removal'].includes(cell.sourceBlocks[0].type)}
            <button type="button" class="record" data-trajectory-record={cell.index} data-kind={cell.kind}
              data-timeline-focus={focused === null ? undefined : focused.has(cell.index) ? 'inside' : 'outside'}
              disabled={notice} aria-pressed={selected === cell}
              onclick={() => select(cell.index)} ondblclick={() => doubleClick(record)}>
              <span>{label(cell)}</span>
              <span>{preview(cell)}</span>
              <span>{formatElapsedSeconds(cell.timeSeconds ?? null, t)}</span>
            </button>
          {/if}
        {/snippet}
      </TrajectoryViewport>
    </div>
    {#if selected}
      <aside aria-label={t('details.event')}>
        <div class="detail-heading">
          <strong>{label(selected)}</strong>
          <button type="button" onclick={() => selectedId = undefined}>{t('details.close')}</button>
        </div>
        {#if resultTab}
          <div class={tableCss.detailTabs} role="tablist" aria-label={t('details.event')}>
            {#each ['overview','output'] as tab (tab)}
              <button type="button" role="tab" id={inspectorId + '-' + tab} aria-controls={inspectorId + '-panel'}
                aria-selected={(showingResult ? 'output' : 'overview') === tab}
                class={[tableCss.detailTab,(showingResult ? 'output' : 'overview') === tab && tableCss.detailTabActive].filter(Boolean).join(' ')}
                onclick={() => activateDetail(tab)}>{t(tab === 'output' ? 'tab.result' : 'tab.summary')}</button>
            {/each}
          </div>
        {/if}
        <div id={inspectorId + '-panel'} role={resultTab ? 'tabpanel' : undefined}
          aria-labelledby={resultTab ? inspectorId + (showingResult ? '-output' : '-overview') : undefined}>
          {#if showingResult}
            <TrajectoryResult cell={selected} {watchToolResult} {t} {resultImages} {loadImage} {imageLabels} {fileDrag} {getTriggerProps}/>
          {:else}
            {#if relatives.message || relatives.tool}
              <div class="hierarchy">
                {#if relatives.message}
                  <button type="button" onclick={() => openSummary(relatives.message)}>{t('details.assistantMessage')}</button>
                {/if}
                {#if relatives.tool}
                  <button type="button" onclick={() => openSummary(relatives.tool)}>{t('details.toolCall')}</button>
                {/if}
              </div>
            {/if}
            {#if selected.kind === 'message'}
              <dl class={tableCss.overview}><TokenRows cell={selected} {t}/></dl>
            {/if}
            {#if selectedCalls.length}
              <ul aria-label={t('details.toolCalls')}>
                {#each selectedCalls as call, i (call.callId ?? i)}
                  <li><button type="button" title={t('block.openSummaryTitle')}
                    onclick={() => { if (call.callId !== undefined) openSummary(records.find(record => record.cell.callId === call.callId)); }}>
                    {call.toolName ?? t('details.toolCall')} {call.content}
                  </button></li>
                {/each}
              </ul>
            {/if}
            {#if request}
              <button type="button" onclick={() => request.purpose === 'compaction'
                ? inspectCompaction(request.startSeq) : inspectRequest(request.turn, request.step)}>{t('tab.summary')}</button>
            {/if}
            {#if selected.promptDetail || selected.systemPromptDetail !== undefined}
              <details open><summary>{t('tab.systemPrompt')}</summary>
                <pre>{selected.promptDetail?.system ?? selected.systemPromptDetail}</pre>
              </details>
              {#if selected.promptDetail?.tools}
                <JsonBlock label={t('tab.tools')} payload={selected.promptDetail.tools} truncatedLabel={truncate}/>
              {/if}
            {/if}
            {#each [
              ['tab.payload', selected.inputDetail], ['tab.result', selected.outputDetail ?? selected.result],
              ['tab.schema', selected.schemaDetail], ['column.think', selected.thinkingDetail],
            ] as [name, content] (name)}
              {#if name === 'tab.result' && resultTab}
                <section class={tableCss.overviewSection}>
                  <h3 class={tableCss.overviewHeading}>
                    <button type="button" class={tableCss.overviewTitle} onclick={() => activateDetail('output')}>{t(selectedProgram ? 'code.output' : name)}</button>
                    {#if selectedProgram}<ProgramOutputActions record={{cell:selected}} {t}/>{/if}
                  </h3>
                  {#if content}<pre>{content}</pre>{/if}
                </section>
              {:else if content}
                <details open={name === 'tab.result'}><summary>{t(name)}</summary><pre>{content}</pre></details>
              {/if}
            {/each}
            {#if loadImage && sourceImages.length}
              <ImageGallery images={sourceImages} load={loadImage} labels={imageLabels} align="start" {fileDrag} {getTriggerProps}/>
            {/if}
            {#if loadImage && resultImages.length}
              <ImageGallery images={resultImages} load={loadImage} labels={imageLabels} align="start" {fileDrag} {getTriggerProps}/>
            {/if}
            {#if request?.purpose === 'compaction' && request.rawOutput}
              <JsonBlock label={t('tab.rawOutput')} payload={request.rawOutput} truncatedLabel={truncate}/>
            {/if}
            {#if selected.sourceBlocks || selected.outputBlocks || selected.messageSource}
              <JsonBlock label={t('tab.source')} payload={{source:selected.messageSource, input:selected.sourceBlocks, output:selected.outputBlocks}}
                truncatedLabel={truncate}/>
            {/if}
            <p>{t('column.time')} {formatElapsedSeconds(selected.timeSeconds ?? null, t)}</p>
          {/if}
        </div>
      </aside>
    {/if}
  </div>
</div>

<style>
  .trajectory { --dsh-trajectory-toolbar-height: 32px; padding-block: .75rem; font-size: .875rem; }
  .detail-heading { display: flex; align-items: center; flex-wrap: wrap; gap: .5rem; }
  .grid { display: grid; gap: 1rem; grid-template-columns: minmax(0, 1fr); align-items: start; }
  .grid:has(aside) { grid-template-columns: minmax(0, 1.4fr) minmax(14rem, 1fr); }
  .ledger h2 { font-size: 1em; margin-block: .75rem .25rem; }
  .summary { margin: .25rem .35rem; }
  .hierarchy { display: flex; gap: .35rem; flex-wrap: wrap; }
  .record[data-timeline-focus="outside"] { opacity: .55; }
  .ledger h3 { font-size: .9em; font-weight: 500; margin: .5rem .35rem .2rem; }
  .record { width: 100%; display: grid; grid-template-columns: minmax(4.8rem, 24%) minmax(0, 1fr) max-content; gap: .5rem; text-align: start; padding: .4rem; background: transparent; border: 1px solid transparent; border-block-end-color: color-mix(in srgb, currentColor 17%, transparent); color: inherit; }
  .record span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .record:hover, .record[aria-pressed="true"] { background: color-mix(in srgb, Highlight 16%, transparent); }
  aside { border-inline-start: 1px solid color-mix(in srgb, currentColor 17%, transparent); padding: .5rem; position: sticky; top: 0; max-height: 58dvh; overflow: auto; }
  .detail-heading { justify-content: space-between; }
  details { margin-block: .5rem; }
  pre { max-height: 24dvh; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; }
  button { font: inherit; cursor: pointer; }
  @media (max-width: 740px) { .grid:has(aside) { grid-template-columns: minmax(0, 1fr); } aside { position: static; } }
</style>
