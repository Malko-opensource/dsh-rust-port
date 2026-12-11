<script>
  import SessionComposer from './composer/SessionComposer.svelte';
  import ModelPicker from './composer/ModelPicker.svelte';
  import QueueDock from './composer/QueueDock.svelte';
  import ImageGallery from './attachments/ImageGallery.svelte';
  import {outputBlocks} from './attachments/output-blocks.js';
  import {messageImageLabels} from './attachments/labels.js';
  import {historyMedia} from './attachments/history-media.js';
  import * as dragWords from './client-modules/packages/client/ui-file-drag/src/client/locales.js';
  import Toast from './primitives/Toast.svelte';
  import { historicalImages } from './history-images.js';
  import * as conversation from './ported/packages/client/ui-conversation/src/client/history-image-labels.js';
  import {transcriptMessageHistory} from './transcript-prompts/history.js';
  import {MessageIconActions} from './transcript-actions/index.js';
  import {TurnTriggerNodeView} from './transcript-triggers/index.js';
  import {SystemPromptNodeView} from './transcript-prompts/index.js';
  import ModelRetryNodeView from './transcript-feedback/ModelRetryNodeView.svelte';
  import RequestInspection from './transcript-feedback/RequestInspection.svelte';
  import {trajectoryViewDefinition} from './client-modules/packages/client/ui-trajectory/src/client/trajectory-snapshot-builder.js';
  import {createSessionResultWatcher} from './transcript-feedback/trajectory-result-owner.js';
  import TrajectoryLedger from './transcript-feedback/TrajectoryLedger.svelte';
  import SegmentedTabs from './primitives/SegmentedTabs.svelte';
  import {observeNativeStatistics} from './statistics/profile.js';
  import * as trajectoryDictionaries from './client-modules/packages/client/ui-trajectory/src/client/locales.js';
  import {trajectoryHistory, focusedAssistantRequest} from './transcript-feedback/trajectory-history.js';
  import Nodes from './markdown/Nodes.svelte';
  import {TurnErrorNodeView,TurnMaxTokensNodeView} from './markdown/generated/TurnFeedback.js';
  import ContextMessage from './markdown/ContextMessage.svelte';
  import Markdown from './markdown/Markdown.svelte';
  import {markdownLabels} from './client-modules/packages/client/ui-chat/src/client/markdown-labels.js';
  import UserContent from './UserContent.svelte';
  import { contentParts } from './ported/packages/client/ui-chat/src/client/chat/content-parts.js';
  import textStyles from './ported/packages/client/ui-primitives/src/client/user-text.module.css';
  import { onMount, setContext, tick } from 'svelte';
  import {attachSessionImageHover,createSessionImageHover} from './markdown/session-image-hover.js';
  import {markdownDelegate} from './markdown/delegate.js';
  import {resolveWorkspacePath, fileAddressFor, fileMediaUrl} from './ported/packages/util/workspace-path/src/index.ts';
  import Modal from './primitives/Modal.svelte';
  import Button from './primitives/Button.svelte';
  import chatStyles from './ported/packages/client/ui-chat/src/client/chat/ChatView.module.css';
  import TurnNavigator from './TurnNavigator.svelte';
  import { turnNavigationItem } from './ported/packages/client/ui-chat/src/client/conversation-nodes/turn-navigation.js';
  import { mergeTurnRailItems } from './ported/packages/client/ui-chat/src/client/chat/turn-rail-items.js';
  import { leaseForSession, openSessionHistory, sessionHistoryPage, sessionHistoryTail, sessionOutputNext, sessionTurnOutline, closeSessionHistory } from './desktop.js';
  import * as dictionaries from './ported/packages/client/ui-chat/src/client/locale.ts';
  import messageStyles from './ported/packages/client/ui-chat/src/client/chat/MessageItem.module.css';

  let { useContextMenu, commandContext, workspaceId, sessionId, directory, title, language, base, draft, onClose, onProjections, onHistoryLease } = $props();
  const words = $derived(dictionaries[language] ?? dictionaries.en);
  const labels = $derived.by(() => {
    const dictionary = words;
    return markdownLabels(key => dictionary[key]);
  });
  const contextTranslate=$derived.by(()=>{
    const dictionary=words;
    return (key,params)=>(dictionary[key]??key).replace(/\{(\w+)\}/g,(token,name)=>params&&name in params?String(params[name]):token);
  });
  const applyNoticePage=transcriptMessageHistory();
  let notices=$state.raw(new Map());
  const viewId = $props.id();
  let view = $state('chat');
  let trajectoryVisited = $state(false);
  let watchToolResult = $state.raw();
  $effect(() => {
    const ctx = commandContext, id = sessionId;
    if (view !== 'trajectory' || !ctx?.inject) return;
    let current = true;
    const fiber = ctx.inject(['remote','remote.toolResults'], scope => {
      scope.effect(() => {
        if (!current) return;
        const factory = createSessionResultWatcher(scope,id);
        watchToolResult = factory;
        return () => { if (watchToolResult === factory) watchToolResult = undefined; };
      }, 'trajectory: selected result');
    });
    return () => {
      current = false;
      watchToolResult = undefined;
      void fiber.dispose();
    };
  });
  const viewScroll = {chat:0, trajectory:0, stats:0};
  let statistics = $state.raw(), statsFace = $state.raw(), statsError = $state('');
  let profileRevision = 0, preparedStats, preparingStats, projectionBaseline = $state.raw();
  const statsText = $derived(statistics?.translate(language));
  function resetStatsProfile(profile) {
    const revision = ++profileRevision;
    if (view === 'stats') void selectView('chat');
    statistics?.session.dispose();
    statistics = undefined;
    statsError = '';
    if (!profile || !alive) return;
    import('./statistics/native-session.js').then(module => {
      if (alive && profileRevision === revision)
        statistics = {session:module.nativeStatisticsSession(profile),translate:module.statsTranslation};
    }).catch(reason => { if (alive && profileRevision === revision) console.error(reason); });
  }
  const trajectoryWords = $derived(trajectoryDictionaries[language] ?? trajectoryDictionaries.en);
  const views = $derived([
    {value:'chat', label:words['view.chat']},
    {value:'trajectory', label:trajectoryWords['view.trajectory']},
    ...(statsText ? [{value:'stats', label:statsText('view.stats')}] : []),
  ].map(item => ({...item, id:viewId + '-' + item.value, panelId:viewId + '-panel-' + item.value})));
  let applyTrajectoryPage;
  let trajectory = $state.raw();
  let inspectionError = $state('');
  let inspectionLoading = $state(false);
  let requestFocus = $state.raw();
  let callFocus = $state.raw();
  const toolCallView = $derived(trajectoryViewDefinition.accepts.includes('tool-call') &&
    views.some(tab => tab.value === trajectoryViewDefinition.target) ? trajectoryViewDefinition.target : undefined);
  const selectedRequest = $derived(requestFocus?.purpose === 'compaction'
    ? trajectory?.requests.find(request => request.purpose === 'compaction' && request.startSeq === requestFocus.seq)
    : focusedAssistantRequest(trajectory, requestFocus));
  let records = $state.raw([]);
  let busy = $state(true);
  let assistant = $state.raw();
  let running = $state(false);
  let queue = $state.raw([]);
  let model = $state.raw();
  let followError = $state('');
  let followCursor = -1;
  let following;
  let error = $state('');
  let cursor = $state(undefined);
  let hasMore = $state(false);
  let alive = false;
  let lease = $state.raw();
  let images = $state.raw();
  const imageWords = $derived(conversation[language] ?? conversation.en);
  const imageLabels = $derived.by(() => {
    const dict = imageWords;
    return messageImageLabels((key, values) => values?.label === undefined ? dict[key] : dict[key].replace('{label}', () => values.label));
  });
  let dragFailure = $state(0), dragSequence = 0;
  let media = $state.raw();
  const noTrigger=()=>({});
  const getTriggerProps=$derived(useContextMenu?.().getTriggerProps ?? noTrigger);
  let fileError = $state.raw(null), opening = $state(false), fileRequest = 0;
  function closeFileError() {
    fileRequest++;
    fileError = null;
    opening = false;
  }
  async function openFile(path, options) {
    const request = ++fileRequest;
    opening = true;
    try {
      const address = fileAddressFor(sessionId, directory, path);
      const sidebar = commandContext.get('sidebarRight');
      if (options?.line === undefined) sidebar.openResource(address);
      else sidebar.openResource(address, {params:{line:options.line}});
      await Promise.resolve();
      if (request === fileRequest) fileError = null;
    } catch (reason) {
      if (request === fileRequest) {
        const message = reason instanceof Error ? reason.message : String(reason);
        fileError = {path, message:message || words['fileOpen.unknown']};
      }
    } finally {
      if (request === fileRequest) opening = false;
    }
  }
  function markdownTrigger(target) {
    return getTriggerProps(() => {
      if (target.kind === 'file') return {kind:'file', value:{sessionId, path:resolveWorkspacePath(directory,target.path),
        ...(target.line === undefined ? {} : {line:target.line})}};
      if (target.kind === 'url') return {kind:'url', value:{sessionId,url:target.url}};
      return {kind:'image', value:{sessionId,url:target.url,
        ...(target.name === undefined ? {} : {name:target.name}),
        ...(target.mediaType === undefined ? {} : {mediaType:target.mediaType}),
        ...(target.path === undefined ? {} : {path:resolveWorkspacePath(directory,target.path)})}};
    });
  }
  const sessionHover = $derived.by(() => {
    const id = sessionId, root = directory, owned = lease, ctx = commandContext;
    if (!globalThis.__TAURI_INTERNALS__ || globalThis.__DSH_TRANSPORT__ !== undefined || !ctx || owned === undefined) return;
    return createSessionImageHover({sessionId:id, directory:root,
      ownsLease:() => sessionId === id && directory === root && lease === owned && leaseForSession(id) === owned,
      workspaceFiles:() => ctx.get('remote')?.workspaceFiles,
    });
  });
  const fileImages = $derived(media && attachSessionImageHover({
    fileDrag:media.fileDrag,
    resolve:path => globalThis.__TAURI_INTERNALS__ ? undefined : fileMediaUrl(document.baseURI,resolveWorkspacePath(directory,path)),
    resourceAddress:path => fileAddressFor(sessionId,directory,path),
    labels:{open:words['image.open'],loading:words['image.loading'],failed:words['image.failed'],
      dialog:words['image.dialog'],close:words['image.close']},
  }, sessionHover));
  setContext(markdownDelegate, () => lease !== undefined && commandContext?.get('sidebarRight')
    ? {openFile,getTriggerProps:markdownTrigger,fileImages} : {});
  function release(id) {
    // Closing the WebView also disposes its resource table.
    closeSessionHistory(id).catch(reason => console.error(reason));
  }

  let outline = $state.raw([]);
  let viewport = $state(), viewportHeight = $state(0);
  let activeTurn = $state(null), busyTurn = $state(null);
  let inFlight, navigation = 0;

  function page() {
    if (preparedStats) return Promise.resolve(consumeStatsPage(preparedStats.owner));
    if (inFlight && preparingStats) return inFlight.then(result => {
      if (preparedStats) return consumeStatsPage(preparedStats.owner);
      return result || (alive && hasMore ? page() : false);
    }, () => false);
    if (inFlight) return inFlight;
    inFlight ??= readPage().finally(() => { inFlight = undefined; });
    return inFlight;
  }

  function consumeStatsPage(owner) {
    if (!preparedStats || preparedStats.owner !== owner) return false;
    const {next} = preparedStats;
    preparedStats = undefined;
    return publishPage(next,false);
  }

  async function prepareStatsPage(owner) {
    if (!alive || statsFace !== owner || lease === undefined) return 'retry';
    if (preparedStats?.owner === owner) consumeStatsPage(owner);
    if (inFlight) return 'retry';
    if (!hasMore) return 'exhausted';
    let outcome = 'retry';
    preparingStats=owner;
    const request = readPage(next => {
      if (!alive || statsFace !== owner) return false;
      // A nonempty page keeps the published window's hasMore until consumption.
      if (next.records.length) { preparedStats={owner,next}; outcome='prepared'; }
      else { publishPage(next,false); outcome='exhausted'; }
      return true;
    }).finally(() => {
      if (inFlight === request) { inFlight=undefined; preparingStats=undefined; }
    });
    inFlight = request;
    await request;
    return outcome;
  }

  function updateStats(next,previous,append=false) {
    if (!statsFace) return;
    try { statsFace.update(next,previous,append); statsError=''; }
    catch (reason) { statsError=reason?.message ?? String(reason); }
  }

  function activateStats() {
    if (!statistics) return;
    try {
      statsFace=statistics.session.open({records,hasMore,prepare:prepareStatsPage,consume:consumeStatsPage,
        abandon:owner=>{ if (preparedStats?.owner===owner) preparedStats=undefined; },
        projection:key=>projectionBaseline?.[key],image:attachment=>images.load(attachment)});
      statsError='';
    } catch (reason) { statsError=reason?.message ?? String(reason); }
  }

  function updateTrajectory(next, previous, append = false) {
    if (!applyTrajectoryPage) return;
    try {
      trajectory = applyTrajectoryPage(next, previous, append);
      inspectionError = '';
    } catch (reason) {
      inspectionError = reason?.message ?? String(reason);
    }
  }

  function ensureTrajectory() {
    if (applyTrajectoryPage) return;
    applyTrajectoryPage = trajectoryHistory();
    updateTrajectory({records, hasMore}, []);
  }

  function disposeUnusedTrajectory() {
    if (trajectoryVisited || requestFocus) return;
    applyTrajectoryPage = undefined;
    trajectory = undefined;
    inspectionError = '';
  }

  async function selectView(next) {
    if (next === view) return;
    cancelJump();
    viewScroll[view] = viewport?.scrollTop ?? 0;
    if (next === 'stats' && !statistics) return;
    if (view === 'stats') { statistics?.session.close(); statsFace=undefined; }
    view = next;
    if (next === 'stats') activateStats();
    if (next !== toolCallView) callFocus = undefined;
    if (next === 'trajectory') {
      trajectoryVisited = true;
      ensureTrajectory();
    }
    await tick();
    if (view === next && viewport) viewport.scrollTop = viewScroll[next];
  }

  function inspectCall(callId) {
    if (!toolCallView || typeof callId !== 'string' || !callId) return;
    callFocus = {callId};
    void selectView(toolCallView);
  }

  function reloadTrajectory() {
    if (error) return page();
    if (inspectionError) {
      applyTrajectoryPage = undefined;
      ensureTrajectory();
    }
    if (followError) return followHistory(lease);
  }

  function closeInspection() {
    requestFocus = undefined;
    disposeUnusedTrajectory();
    inspectionLoading = false;
  }

  async function inspectRequest(turn, step) {
    const focus = {turn, step};
    requestFocus = focus;
    ensureTrajectory();
    inspectionLoading = true;
    try {
      while (alive && requestFocus === focus && hasMore && !inspectionError
        && !focusedAssistantRequest(trajectory, focus)?.requestConfig) {
        if (!await page()) {
          if (requestFocus === focus) inspectionError = error;
          break;
        }
      }
    } finally {
      if (requestFocus === focus) inspectionLoading = false;
    }
  }

  function inspectCompaction(seq) {
    requestFocus = {purpose:'compaction', seq};
    ensureTrajectory();
  }

  async function followHistory(id) {
    if (following === id) return;
    following = id;
    followError = '';
    let revision;
    try {
      while (alive && lease === id) {
        const next = await sessionOutputNext(id, revision);
        if (!alive || lease !== id) return;
        if (next === null) {
          assistant = undefined;
          running = false;
          return;
        }
        running = next.running;
        if (next.durableCursor > followCursor) {
          const tail = await sessionHistoryTail(id, followCursor, next.durableCursor);
          if (!alive || lease !== id) return;
          if (tail.cursor !== next.durableCursor) throw Error('Session history did not reach the committed cursor');
          notices = applyNoticePage({...tail, hasMore}, records, true);
          updateTrajectory({...tail, hasMore}, records, true);
          // Full totals only describe the baseline's durable sequence.
          if (tail.records.length) projectionBaseline=undefined;
          updateStats({...tail,hasMore}, records,true);
          records = [...records, ...tail.records];
          commandContext?.get?.('chatQuotaNotice')?.publishAppend(tail.records);
          outline = tail.outline;
          queue = tail.queue ?? [];
          const selection = tail.records.findLast(record => record.event.type === 'model/selection');
          if (selection) model = selection.event.data;
          followCursor = tail.cursor;
        }
        assistant = next.active ?? undefined;
        revision = next.revision;
      }
    } catch (reason) {
      if (alive && lease === id) followError = reason?.message ?? String(reason);
    } finally {
      if (following === id) following = undefined;
    }
  }

  function publishPage(next,firstPage) {
    if (next.projections) {
      projectionBaseline=next.projections.values;
      onProjections?.(sessionId,next.projections);
    }
    notices=applyNoticePage(next,records);
    updateTrajectory(next, records);
    updateStats(next,records);
    records = [...next.records, ...records];
    cursor = next.cursor;
    hasMore = next.hasMore;
    if (firstPage) {
      queue = next.queue ?? [];
      model = next.projections?.values?.modelSelection?.next ?? undefined;
      followCursor = next.cursor;
      void followHistory(lease);
    }
    return true;
  }

  async function readPage(stage) {
    busy = true;
    error = '';
    try {
      if (lease === undefined) {
        const opened = await openSessionHistory(workspaceId, sessionId);
        if (!alive) { release(opened); return; }
        lease = opened;
        onHistoryLease?.(sessionId, opened, true);
        sessionTurnOutline(lease).then(value => {
          if (alive) outline = Array.isArray(value) ? value : [];
        }).catch(reason => { if (alive) console.error(reason); });
      }
      const firstPage = cursor === undefined;
      const next = await sessionHistoryPage(lease, records[0]?.event.seq, cursor);
      if (!alive) return;
      const first = records[0]?.event.seq;
      if (next.hasMore && (!next.records.length || (first !== undefined && next.records[0].event.seq >= first))) {
        throw Error('History cursor did not advance');
      }
      return stage ? stage(next) : publishPage(next,firstPage);
    } catch (reason) {
      if (alive) error = String(reason);
      if (stage) throw reason;
    } finally {
      if (alive) busy = false;
    }
  }

  onMount(() => {
    alive = true;
    const stopStats = observeNativeStatistics(commandContext,resetStatsProfile);
    const stopForKey = event => {
      if (['ArrowUp','ArrowDown','PageUp','PageDown','Home','End','Escape'].includes(event.key)) cancelJump();
    };
    const element = viewport;
    const resize = () => { viewportHeight = element.clientHeight; };
    const observer = typeof ResizeObserver === 'function' ? new ResizeObserver(resize) : undefined;
    resize();
    observer?.observe(element);
    element.addEventListener('keydown', stopForKey);
    media = historyMedia(commandContext, () => { dragFailure = ++dragSequence; });
    images = historicalImages(sessionId, () => lease);
    page();
    return () => {
      alive = false;
      profileRevision++;
      stopStats();
      statistics?.session.dispose();
      statistics=undefined;statsFace=undefined;preparedStats=undefined;
      closeFileError();
      element.removeEventListener('keydown', stopForKey);
      observer?.disconnect();
      cancelJump();
      images.dispose();
      media.dispose();
      if (lease !== undefined) {
        onHistoryLease?.(sessionId, lease, false);
        release(lease);
      }
    };
  });

  const messages = $derived.by(() => {
    const result = [];
    let turn, i = 0, reposition = false;
    for (const {event} of records) {
      while (i < outline.length && outline[i].seq <= event.seq) turn = outline[i++].turn;
      if (event.type === 'turn/start' && Number.isSafeInteger(event.data?.turn) && (turn === undefined || event.data.turn > turn)) turn = event.data.turn;
      const notice=notices.get(event.seq);
      const userKind=notice?.kind==='user'||notice?.kind==='steering'?notice.kind:undefined;
      if(notice&&!userKind){
        result.push({seq:event.seq,turn:notice.data.turn??notice.location.turn?.turn??turn,notice});
        if(notice.anchorSeq!==event.seq)reposition=true;
        continue;
      }
      const developer = event.type === 'developer/message', user = event.type === 'user/message';
      if (!developer && (event.surfaceOp !== 'append' || !user && event.type !== 'assistant/message')) continue;
      const data = user ? event.data : event.data?.message;
      if (!Array.isArray(data?.content)) continue;
      const context = developer || user && data.source?.kind !== 'user';
      if (!data.content.length && (!context || user && data.source?.kind === 'retry')) continue;
      const parts = user && !context ? contentParts(data.content) : undefined;
      const blocks = user || context ? data.content.map((block,key) => ({key,block})) : outputBlocks(data.content, images?.load);
      result.push({seq:event.seq,time:event.time,userKind,turn,user,context, contextMessage:context?data:undefined, blocks,
        content: parts && {text:parts.text, attachments:parts.attachments, extraBlocks:parts.rest}});
    }
    if(reposition)result.sort((a,b)=>(a.notice?.anchorSeq??a.seq)-(b.notice?.anchorSeq??b.seq));
    return result;
  });
  const rail = $derived.by(() => {
    const locations = new Map(), nodes = new Map();
    for (const row of messages) {
      if (row.turn === undefined) continue;
      const key = String(row.seq);
      if (!locations.has(row.turn)) locations.set(row.turn, []);
      locations.get(row.turn).push(key);
      if(row.notice){nodes.set(key,{...row.notice,key});continue;}
      const kind = row.context ? 'context' : row.user ? 'user' : 'assistant-step';
      const data = row.user || row.context ? {content:row.contextMessage?.content ?? row.blocks} : {blocks:row.blocks.map(b => ({kind:b.type, text:b.text}))};
      nodes.set(key, {kind, key, data, visibility:'visible'});
    }
    const loaded = [...locations.keys()].map(turn => turnNavigationItem(turn, {getTurn:t => locations.get(t)}, nodes)).filter(Boolean);
    return mergeTurnRailItems(loaded, outline);
  });

  function updateActive() {
    if (!viewport || view !== 'chat') return;
    const rows = viewport.querySelectorAll('article[data-turn]');
    const top = viewport.getBoundingClientRect().top;
    let current;
    for (const row of rows) {
      current = Number(row.dataset.turn);
      if (row.getBoundingClientRect().bottom > top + 1) break;
    }
    activeTurn = current ?? null;
  }
  $effect(() => { messages; viewportHeight; updateActive(); });
  function cancelJump() { navigation++; busyTurn = null; }
  async function jump(item) {
    const token = ++navigation;
    busyTurn = item.anchor.kind === 'unloaded' ? item.turn : null;
    try {
      while (alive && token === navigation && item.anchor.kind === 'unloaded' && hasMore &&
             (records[0]?.event.seq ?? Infinity) > item.anchor.seq) {
        if (!await page()) return;
      }
      await tick();
      if (!alive || token !== navigation) return;
      const target = rail.find(row => row.turn === item.turn)?.anchor;
      if (target?.kind === 'loaded') {
        const row = viewport.querySelector('article[data-seq="' + Number(target.key) + '"]');
        row?.scrollIntoView?.({block:'start', behavior:'auto'});
        if (row) activeTurn = item.turn;
      }
    } finally { if (token === navigation) busyTurn = null; }
  }
</script>

<section class:statistics-open={view === 'stats'} aria-label={title} aria-busy={busy} data-conversation-scroll bind:this={viewport}
  style:--dsh-conversation-viewport-height={viewportHeight ? viewportHeight + 'px' : undefined}
  onscroll={updateActive} onwheel={cancelJump} ontouchstart={cancelJump}>
  <div class="view-header">
    <header><h2>{title}</h2><button onclick={onClose}>{base.close}</button></header>
    <SegmentedTabs items={views} value={view} onChange={selectView} label={title}/>
  </div>
  <div role="tabpanel" id={views[1].panelId} aria-labelledby={views[1].id} tabindex="0" hidden={view !== 'trajectory'}>
    {#if trajectoryVisited}
      <TrajectoryLedger {language} {callFocus} {watchToolResult} inspectorVisible={view === 'trajectory' && !requestFocus} onCallApplied={focus => { if (callFocus === focus) callFocus = undefined; }}
        snapshot={trajectory} active={assistant} {busy} {hasMore} loadOlder={page}
        error={error || inspectionError || followError} reload={reloadTrajectory} {inspectRequest} {inspectCompaction} retryLabel={base.retry}
        loadImage={images?.load} {imageLabels} fileDrag={media?.fileDrag} {getTriggerProps}/>
    {/if}
  </div>
  {#if statsText && views[2]}
    <div class="statistics-panel" role="tabpanel" id={views[2].panelId} aria-labelledby={views[2].id} tabindex="0" hidden={view !== 'stats'}>
      {#if view === 'stats' && statsError}<p role="alert">{statsError}</p>{/if}
      {#if view === 'stats' && statsFace}
        {@const View=statsFace.View}
        <View {...statsFace} t={statsText}/>
      {/if}
    </div>
  {/if}
  <div role="tabpanel" id={views[0].panelId} aria-labelledby={views[0].id} tabindex="0" hidden={view !== 'chat'}>
  {#if view === 'chat'}
  <TurnNavigator items={rail} {activeTurn} {busyTurn} navigate={jump} {words} />
  {#if error}
    <p role="alert">{error} <button onclick={page}>{base.retry}</button></p>
  {:else if busy}
    <p role="status">{words[cursor === undefined ? 'chat.loadingHistory' : 'chat.loadingOlder']}</p>
  {:else if hasMore}
    <button onclick={page}>{words['chat.loadOlder']}</button>
  {:else}
    <p>{words['chat.historyStart']}</p>
  {/if}
  {#each messages as item (item.seq)}
    <article data-turn={item.turn} data-seq={item.seq} data-chat-flow-kind={item.userKind} class={item.content ? messageStyles.userRow : undefined}>
      {#snippet content()}
        {#each item.blocks as entry (entry.key)}
          {@const block = entry.block}
          {#if entry.images}
            <ImageGallery images={entry.images.images} load={entry.images.loadImage} align={entry.images.align}
              labels={imageLabels} fileDrag={media.fileDrag} {getTriggerProps} />
          {:else if block.type === 'text'}
            {#if item.user}<p>{block.text}</p>{:else}<Markdown text={block.text} {labels} textInteractionSource />{/if}
          {:else if block.type === 'reasoning'}
            <details><summary>{words['chat.deepDiving']}</summary><p>{block.text}</p></details>
          {:else if block.type === 'image'}
            <p>{block.attachment?.name || words['image.dialog']}</p>
          {:else if block.type === 'tool-call'}
            <details><summary>{block.name}</summary><pre>{block.arguments}</pre></details>
            {#if toolCallView && block.id}<button type="button" onclick={() => inspectCall(block.id)}>{imageWords['row.inspect']}</button>{/if}
          {/if}
        {/each}
      {/snippet}
      {#if item.notice?.kind==='system-prompt'}
        <SystemPromptNodeView node={item.notice} t={contextTranslate}/>
      {:else if item.notice?.kind==='turn-trigger'}
        <TurnTriggerNodeView node={item.notice} t={contextTranslate}/>
      {:else if item.notice?.kind==='model-retry'}
        <ModelRetryNodeView node={item.notice} t={contextTranslate} inspectRequest={inspectRequest}/>
      {:else if item.notice}
        <Nodes node={(item.notice.kind==='turn-error'?TurnErrorNodeView:TurnMaxTokensNodeView)({node:item.notice,t:contextTranslate})}/>
      {:else if item.context}
        <div class={messageStyles.contextRow}><ContextMessage content={item.contextMessage.content} source={item.contextMessage.source} t={contextTranslate}/></div>
      {:else if item.content}
        <UserContent content={item.content} {words} loadImage={images.load}>
          {#snippet textSlot({ text })}<span class={textStyles.plainRun}>{text}</span>{/snippet}
          {#snippet imageSlot(owner)}
            <ImageGallery images={owner.images} load={owner.loadImage} align={owner.align} compact={owner.compact}
              labels={imageLabels} fileDrag={media.fileDrag} {getTriggerProps} />
          {/snippet}
        </UserContent>
        {#if item.userKind}
          <MessageIconActions text={item.content.text} time={item.time} clock="start" className={messageStyles.actions} t={contextTranslate}/>
        {/if}
      {:else}{@render content()}{/if}
    </article>
  {/each}
  {#if assistant}
    {#key assistant.attemptId}
      <article data-turn={assistant.turn} aria-live="off" aria-busy="true">
        {#each assistant.blocks as block}
          {#if block.type === 'text' && block.text}
            <Markdown text={block.text} {labels} textInteractionSource />
          {:else if block.type === 'reasoning' && block.text}
            <details><summary>{words['chat.deepDiving']}</summary><p>{block.text}</p></details>
          {:else if block.type === 'tool-call' && block.name}
            <details><summary>{block.name}</summary><pre>{block.arguments}</pre></details>
            {#if toolCallView && block.id}<button type="button" onclick={() => inspectCall(block.id)}>{imageWords['row.inspect']}</button>{/if}
          {/if}
        {/each}
      </article>
    {/key}
  {/if}
  {#if followError}
    <p role="alert">{followError} <button onclick={() => void followHistory(lease)}>{base.retry}</button></p>
  {/if}
  {/if}
  </div>
</section>
{#if draft && commandContext?.get('remote')?.session}
  <QueueDock rows={queue} {running} {language} loadImage={images?.load}
    updateQueue={(itemId, action) => commandContext.get('remote').session.updateQueue({sessionId, itemId, action})}/>
  <SessionComposer {draft} {language} {running} canUpload={Boolean(commandContext.get('fileUpload'))}
    fileDrag={commandContext.get('fileDrag')}>
    {#snippet modelControls()}
      <ModelPicker {language} current={model}
        readCatalog={() => commandContext.get('remote').session.modelCatalog()}
        selectModel={choice => commandContext.get('remote').session.selectModel({sessionId, ...choice})}
        onSelected={choice => { model = choice; }} />
    {/snippet}
  </SessionComposer>
{/if}
{#if dragFailure}
  {#key dragFailure}<Toast text={(dragWords[language] ?? dragWords.en).failed} onDone={() => dragFailure=0}/>{/key}
{/if}

{#if requestFocus}
  <RequestInspection {language} {selectedRequest} {trajectory} completeHistory={!hasMore} loading={inspectionLoading} error={inspectionError}
    onClose={closeInspection} closeLabel={base.close}/>
{/if}

{#if fileError}
  <Modal open={true} onClose={closeFileError} closeLabel={base.close} title={words['fileOpen.title']} description={fileError.message}>
    {#snippet footer()}
      <Button variant="outline" className={chatStyles.modalAction} onclick={closeFileError}>{base.cancel}</Button>
      <Button variant="primary" className={chatStyles.modalAction} disabled={opening} onclick={() => openFile(fileError.path)}>{base.retry}</Button>
    {/snippet}
  </Modal>
{/if}

<style>
  section.statistics-open { display:flex; flex-direction:column; height:85dvh; }
  .statistics-panel { flex:1; min-height:0; }
  section { position: relative; max-height: 85dvh; overflow: auto; --dsh-composer-height: 0px; --dsh-composer-side-clearance: 0px; }
  @media (min-width: 960px) { article { margin-inline-start: 3rem; } }
  .view-header { position: sticky; top: 0; z-index: 2; background: var(--dsw-alias-bg-layer-1, Canvas); }
  header { display: flex; justify-content: space-between; align-items: baseline; gap: 1rem; }
  article { margin-block: .8rem; }
  p, pre { white-space: pre-wrap; overflow-wrap: anywhere; }
  h2, summary { overflow-wrap: anywhere; }
  button { font: inherit; }
</style>
