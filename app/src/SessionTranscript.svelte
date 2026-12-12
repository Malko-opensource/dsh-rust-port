<script>
  import ForwardSlot from './ForwardSlot.svelte';
  import FactoryOutlet from './FactoryOutlet.svelte';
  import ReasoningRow from './transcript-reasoning/ReasoningRow.svelte';
  import TurnTailNode from './transcript-reasoning/TurnTailNode.svelte';
  import {bindDisclosure} from './transcript-reasoning/disclosure.svelte.js';
  import {EMPTY_CHAT} from './transcript-reasoning/turn-facts.js';
  import {Observable} from './composer/conversation-session.js';
  import {createConversationSession} from './composer/conversation-session.js';
  import ImageGallery from './attachments/ImageGallery.svelte';
  import {outputBlocks} from './attachments/output-blocks.js';
  import {messageImageLabels} from './attachments/labels.js';
  import {historyMedia} from './attachments/history-media.js';
  import * as dragWords from './client-modules/packages/client/ui-file-drag/src/client/locales.js';
  import Toast from './primitives/Toast.svelte';
  import { historicalImages } from './history-images.js';
  import * as conversation from './ported/packages/client/ui-conversation/src/client/history-image-labels.js';
  import {chatRowKey, transcriptChatHistory} from './transcript-reasoning/chat-history.js';
  import {isVisibleChatNode} from './ported/packages/client/ui-chat/src/client/contract/chat-visibility.js';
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
  import { onMount, setContext, tick, untrack } from 'svelte';
  import {attachSessionImageHover,createSessionImageHover} from './markdown/session-image-hover.js';
  import {markdownDelegate} from './markdown/delegate.js';
  import {element, svelteControl} from './markdown/elements.svelte.js';
  import FenceSlot from './transcript-reasoning/FenceSlot.svelte';
  import {resolveWorkspacePath, fileAddressFor, fileMediaUrl} from './ported/packages/util/workspace-path/src/index.ts';
  import Modal from './primitives/Modal.svelte';
  import Button from './primitives/Button.svelte';
  import chatStyles from './ported/packages/client/ui-chat/src/client/chat/ChatView.module.css';
  import TurnNavigator from './TurnNavigator.svelte';
  import { turnNavigationItem } from './ported/packages/client/ui-chat/src/client/conversation-nodes/turn-navigation.js';
  import { mergeTurnRailItems } from './ported/packages/client/ui-chat/src/client/chat/turn-rail-items.js';
  import { leaseForSession, openSessionHistory, sessionHistoryPage, sessionHistoryTail, sessionOutputNext, sessionTurnOutline, closeSessionHistory } from './desktop.js';
  import {snapshot as snapshotOf} from './sidebar-snapshot.js';
  import {SessionEventStream} from './session-controller/transport.js';
  import {ClientAssistantStream} from './session-controller/sessions/assistant-stream.js';
  import * as dictionaries from './ported/packages/client/ui-chat/src/client/locale.ts';
  import messageStyles from './ported/packages/client/ui-chat/src/client/chat/MessageItem.module.css';

  // `conversation` is the Session's shared conversation object (composer/conversation-session.js): this transcript
  // follows the Host output and writes running / queue / model / the history image loader there for the queue dock
  // and the composer. Standalone, the transcript keeps a private one. `renderChatNode` (set by the Chat view entry,
  // transcript-reasoning/ChatView.svelte) renders assistant steps and Turn tails through the 'conversation.chat.node'
  // keyed slot; without it they render directly.
  // `address` is a child Session's history address ({kind:'session', sessionId} for a side child, {kind:'subagent',
  // parentSessionId, childSessionId, mode} for a subagent continuation; composer/plugin.js historyAddressOf): such a
  // Session has no Workspace history the desktop Host opens, so its window comes from session/follow (the opening
  // snapshot and the assistant stream) and older pages from session/page, as the Session controller's event stream
  // reads them (session-controller/transport.js SessionEventStream, sessions/session.ts doOpen / prepareOlder).
  let { useContextMenu, commandContext, workspaceId, sessionId, directory, title, language, base, onClose, onProjections, onHistoryLease,
    conversation: sharedConversation, renderChatNode, renderFence, renderUserText, address } = $props();
  const shared = untrack(() => sharedConversation ?? createConversationSession({sessionId}));
  const words = $derived(dictionaries[language] ?? dictionaries.en);
  const labels = $derived.by(() => {
    const dictionary = words;
    return markdownLabels(key => dictionary[key]);
  });
  const contextTranslate=$derived.by(()=>{
    const dictionary=words;
    return (key,params)=>(dictionary[key]??key).replace(/\{(\w+)\}/g,(token,name)=>params&&name in params?String(params[name]):token);
  });
  // With the Session controller and the Conversation service installed, the transcript reads the original's way: it
  // retains the Session in `sessions` (navigation.ts:365 mainView with the conversation facet), takes its durable
  // records from the Session's event source and its Chat rows from `uiConversation.binding(session).target('chat')`
  // (ui-chat apply.ts:143), and pages through the Session (loadOlder / prepareOlder). The private assembler and the
  // transcript's own follow, page and lease-history paths serve only a shell without those services.
  const sessionsService = untrack(() => commandContext?.get?.('sessions'));
  const conversationService = untrack(() => commandContext?.get?.('uiConversation'));
  const controlled = typeof sessionsService?.retain === 'function' && typeof conversationService?.binding === 'function';
  const applyNoticePage=transcriptChatHistory();
  let notices=$state.raw(new Map());
  // The Chat node contract's sources (ui-chat apply.ts:70-78, contract/slots.ts): `useChat` reads the projected Chat
  // snapshot subset (chat-history.js); `useTurnData(key)` reads a node's Turn Location data (its 'turn-tail' entry is
  // the Turn's tail data); `useDisclosure` is bound to the Turn's reset generation, which stays 0 here (the product
  // transcript has no Turn process fold that hides a seat).
  const useChat = select => select(notices.chat ?? EMPTY_CHAT);
  const useDisclosure = bindDisclosure(new Observable(0));
  const turnDataOf = node => key => { void notices; return node?.location?.turn?.data?.get(key); };
  // The shared owner props every Chat node occupant receives (ChatNodeSeat.tsx:138-148): the Session directory, file
  // opening, the inspection callbacks while the trajectory tab takes them, branching and image loading.
  const nodeOwner = $derived({cwd:directory, openFile, forkAt, loadImage:images?.load,
    inspectCall:toolCallView === undefined ? undefined : callId => inspectCall(callId),
    inspectRequest:toolCallView === undefined ? undefined : (turn, step) => { void inspectRequest(turn, step); }});
  // The running assistant step (ChatView renders it from the Chat snapshot's nodes): the visible projected
  // 'assistant-step' node without a final message. The assistant stream's transient entries feed it (`live` below,
  // chat-history.js `live`), so its key, anchor, location and `data.time` are the projection's own.
  const liveNode = $derived.by(() => {
    let found;
    for (const node of (notices.chat ?? EMPTY_CHAT).nodes.values()) {
      if (node.kind === 'assistant-step' && node.data.finalNode === undefined) found = node;
    }
    return found;
  });
  // The trajectory ledger's live request reads the running step's wire blocks.
  const liveActive = $derived(liveNode === undefined ? undefined : {turn:liveNode.data.turn, step:liveNode.data.step,
    blocks:liveNode.data.blocks.map(block => block.kind === 'tool-call'
      ? {type:'tool-call', id:block.callId, name:block.name, arguments:block.argsRaw}
      : block.kind === 'text' || block.kind === 'reasoning' ? {type:block.kind, text:block.text} : block.block ?? block)});
  // Settled reasoning is a text-interaction source when its step settled with a durable message (AssistantNodeView.tsx:
  // 55); a row without a projected step is a durable assistant message.
  const settledMessage = seq => {
    const node = notices.get('assistant:' + seq);
    return node === undefined || (node.data.status === 'settled' && node.data.finalNode?.messageId !== undefined);
  };
  // forkAt (ui-chat apply.ts:321-332): branch the Session at a completed Turn's turn/end seq through the Workspace
  // navigation, then open the child; absent without that service. The tail shows the branch only when the Session
  // binding's access allows 'session/fork'.
  const forkAt = $derived.by(() => {
    const navigation = commandContext?.get?.('uiWorkspace');
    if (typeof navigation?.forkSession !== 'function') return undefined;
    return seq => {
      const messageId = notices.get('tail:' + seq)?.data.closing?.finalNode.messageId;
      navigation.forkSession(sessionId, childId => {
        commandContext.get('productAnalytics')?.track('branch_session_click', {session_id:childId, parent_session_id:sessionId,
          ...(messageId === undefined ? {} : {parent_message_id:messageId}), click_position:'footer'});
      }, {atSeq:seq}).then(childId => { navigation.openSession(childId); }).catch(() => {});
    };
  });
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
  // The trajectory tab is a developer tool (ui-conversation apply.ts:209-252 hides the 'trajectory' View while
  // developer tools are off); without the switch it stays offered.
  const developerTools = $derived(snapshotOf(commandContext?.get?.('configForms')?.developerTools?.enabled));
  const views = $derived([
    {value:'chat', label:words['view.chat']},
    ...(developerTools === false ? [] : [{value:'trajectory', label:trajectoryWords['view.trajectory']}]),
    ...(statsText ? [{value:'stats', label:statsText('view.stats')}] : []),
  ].map(item => ({...item, id:viewId + '-' + item.value, panelId:viewId + '-panel-' + item.value})));
  const tabOf = value => views.find(tab => tab.value === value);
  // A View the developer-tools switch withdraws stops being selected.
  $effect(() => { if (view === 'trajectory' && !tabOf('trajectory')) void selectView('chat'); });
  let applyTrajectoryPage;
  let trajectory = $state.raw();
  let inspectionError = $state('');
  // The page failure of one request inspection stays with that inspection (an unrelated trajectory update that
  // clears inspectionError does not turn it back into "not recorded"); a new inspection or closing it drops it.
  let requestPageFailure = $state.raw(undefined);
  let inspectionLoading = $state(false);
  let requestFocus = $state.raw();
  let callFocus = $state.raw();
  const toolCallView = $derived(trajectoryViewDefinition.accepts.includes('tool-call') &&
    views.some(tab => tab.value === trajectoryViewDefinition.target) ? trajectoryViewDefinition.target : undefined);
  // The Session view selection (conversation.session openView / the header tab) selects this transcript's own tabs,
  // and its trajectory tab is the inspection target for the focus kinds it accepts (trajectoryViewDefinition; the
  // original routes them through openView, apply.ts:405-421). The registered `inspectCall` / `inspectRequest` are
  // these callbacks while the tab exists.
  $effect(() => {
    const target = toolCallView;
    const accepts = kind => target !== undefined && trajectoryViewDefinition.accepts.includes(kind);
    return shared.setViewSelector?.((next, focus) => {
      if (!views.some(tab => tab.value === next)) return false;
      if (focus === undefined) { void selectView(next); return true; }
      // A transcript tab that does not accept the focus ignores the request, as openView does (apply.ts:409).
      if (next !== target || !accepts(focus.kind)) return null;
      if (focus.kind === 'tool-call') inspectCall(focus.callId);
      else if (Number.isSafeInteger(focus.turn) && Number.isSafeInteger(focus.step)) void inspectRequest(focus.turn, focus.step);
      return true;
    }, {
      call:accepts('tool-call') ? callId => inspectCall(callId) : undefined,
      request:accepts('request') ? (turn, step) => { void inspectRequest(turn, step); } : undefined,
    });
  });
  const selectedRequest = $derived(requestFocus?.purpose === 'compaction'
    ? trajectory?.requests.find(request => request.purpose === 'compaction' && request.startSeq === requestFocus.seq)
    : focusedAssistantRequest(trajectory, requestFocus));
  let records = $state.raw([]);
  let busy = $state(true);
  let followError = $state('');
  let followCursor = -1;
  let following;
  let error = $state('');
  let cursor = $state(undefined);
  let hasMore = $state(false);
  // Controller mode: the last older page failed or did not move the window (Session historyLoadStatus 'error').
  let olderFailed = $state(false);
  // The failure's text: the 'chat.loadError' lead without its message and code, which the Session does not keep.
  const olderFailureText = $derived(String(words['chat.loadError'] ?? '').split(/\s*[:：]\s*\{message\}/u)[0]);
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
  // Inside the Chat view entry every fence renders through its 'conversation.chat.markdown.fence' Slot (FenceSlot.svelte,
  // ChatView.tsx:116-122); the delegate's renderCode is the element-tree form the generated Markdown renderer mounts.
  const fenceRenderer = untrack(() => renderFence);
  const fenceSlot = svelteControl(FenceSlot);
  const renderCode = fenceRenderer === undefined ? undefined
    : fence => element(fenceSlot, {fence, renderFence:fenceRenderer, labels:labels.code});
  setContext(markdownDelegate, () => ({
    ...(lease !== undefined || address !== undefined) && commandContext?.get('sidebarRight')
      ? {openFile,getTriggerProps:markdownTrigger,fileImages} : {},
    ...renderCode === undefined ? {} : {renderCode},
  }));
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
    if (next === undefined) return controllerSession?.consumeOlder() ?? false;
    return publishPage(next,false);
  }

  async function prepareStatsPage(owner) {
    if (controlled) return prepareControllerStats(owner);
    if (!alive || statsFace !== owner || (lease === undefined && remoteEvents === undefined)) return 'retry';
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
    if (followError) return retryFollow();
  }

  function closeInspection() {
    requestFocus = undefined;
    requestPageFailure = undefined;
    disposeUnusedTrajectory();
    inspectionLoading = false;
  }

  async function inspectRequest(turn, step) {
    const focus = {turn, step};
    requestFocus = focus;
    requestPageFailure = undefined;
    ensureTrajectory();
    inspectionLoading = true;
    try {
      while (alive && requestFocus === focus && hasMore && !inspectionError
        && !focusedAssistantRequest(trajectory, focus)?.requestConfig) {
        if (!await page()) {
          // A failed older page in controller mode leaves `error` empty (the history edge offers the retry): the
          // inspection still reports it rather than "not recorded".
          const text = error || (olderFailed ? olderFailureText : '');
          if (requestFocus === focus && text) requestPageFailure = {focus, text};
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

  // The live assistant entries the Chat projection folds (chat-history.js `live`): transient 'assistant/live-chunk'
  // entries after the durable cursor, as the assistant stream reconstructs them (sessions/assistant-stream.js).
  let live = [];
  function setLive(entries) {
    if (entries === live) return;
    live = entries;
    try { notices = applyNoticePage.live(entries); } catch (reason) { console.error(reason); }
  }
  // The Session's window through session/follow and session/page (SessionEventStream), with the assistant stream
  // folded by ClientAssistantStream as the Session controller does (sessions/session.ts:709-800). A child follows its
  // own address; an ordinary Session follows {kind:'session', sessionId} while the Remote serves session/follow (the
  // packaged desktop's Session host route), so its live step is the stream's true deltas. An ordinary Session whose
  // Host refuses the follow (gateway/invocation-unavailable) reads its durable history through the desktop lease only.
  let remoteEvents, olderPage;
  let followAddress = untrack(() => controlled ? undefined : address ?? (typeof commandContext?.get?.('remote')?.session?.follow === 'function'
    ? {kind:'session', sessionId} : undefined));
  const assistantStream = new ClientAssistantStream();
  const HISTORY_PAGE_OPTIONS = {maxMessages:500, turnWindow:{minMessages:50, minTurns:2}};
  async function openRemote() {
    const remote = commandContext?.get?.('remote');
    if (typeof remote?.session?.follow !== 'function') throw new Error('Session remote unavailable');
    const events = new SessionEventStream(remote, followAddress, {
      publish:change => { if (alive && remoteEvents === events) acceptRemote(change, events); },
      failed:reason => { if (alive && remoteEvents === events) followError = reason?.message ?? String(reason); },
    });
    remoteEvents = events;
    followError = '';
    try {
      await events.open(HISTORY_PAGE_OPTIONS);
    } catch (reason) {
      if (remoteEvents === events) remoteEvents = undefined;
      throw reason;
    }
    if (!alive) void events.dispose();
    return true;
  }
  function acceptRemote(change, events) {
    switch (change.type) {
      case 'replace': {
        const visible = assistantStream.replace(change.entries, change.page.assistantStream);
        const projections = change.page.projections;
        // A replacement window starts every projection afresh.
        records = [];
        live = [];
        publishPage({records:visible.filter(entry => entry.type !== 'transient'), hasMore:change.hasMore,
          cursor:change.entries[0]?.event.seq ?? 0, projections,
          queue:projections?.values?.inbox?.['next-turn'] ?? [], nextStep:projections?.values?.inbox?.['next-step']}, true);
        setLive(visible.filter(entry => entry.type === 'transient'));
        return;
      }
      case 'prepend':
        olderPage = {records:change.entries, hasMore:change.hasMore, cursor:change.entries[0]?.event.seq ?? cursor};
        return;
      case 'append':
        acceptAssistant(assistantStream.acceptDurable(change.entry), events);
        return;
      case 'assistant-stream':
        acceptAssistant(assistantStream.acceptFrame(change.frame), events);
    }
  }
  function retireAttempt(attemptId) {
    const next = live.filter(entry => entry.event.data.attemptId !== attemptId);
    if (next.length !== live.length) setLive(next);
  }
  // A settlement retires the attempt's transients and inserts its durable entry by seq in one change (contract/
  // events.ts settleAssistant): a durable event that arrived while the settlement was held stays after it.
  function settleAttempt(attemptId, entry) {
    const later = records.length > 0 && records.at(-1).event.seq > entry.event.seq;
    if (!later) {
      appendDurable(entry, () => applyNoticePage.settle(attemptId, entry));
      live = applyNoticePage.liveEntries();
      return;
    }
    const index = records.findIndex(candidate => candidate.event.seq > entry.event.seq);
    const next = [...records.slice(0, index), entry, ...records.slice(index)];
    try { notices = applyNoticePage.settle(attemptId, entry); } catch (reason) { console.error(reason); }
    live = applyNoticePage.liveEntries();
    records = next;
    if (applyTrajectoryPage) { applyTrajectoryPage = trajectoryHistory(); updateTrajectory({records:next, hasMore, cursor}, []); }
    projectionBaseline = undefined;
    updateStats({records:next, hasMore, cursor}, []);
    commandContext?.get?.('chatQuotaNotice')?.publishAppend([entry]);
    if (entry.event.type === 'model/selection') shared.setModel(entry.event.data);
  }
  function acceptAssistant(result, events) {
    if (result?.type === 'rebaseline') {
      queueMicrotask(() => { if (remoteEvents === events) events.restart(); });
    } else if (result?.type === 'settlement') {
      settleAttempt(result.attemptId, result.entry);
    } else if (result?.type === 'abandonment') {
      retireAttempt(result.attemptId);
    } else if (result?.type === 'publish') {
      appendDurable(result.entry);
      if (result.retireAttemptId !== undefined) retireAttempt(result.retireAttemptId);
    } else if (result?.type === 'transient') {
      setLive([...live, result.entry]);
    }
  }
  function appendDurable(entry, chat = next => applyNoticePage(next, records, true)) {
    const next = {records:[entry], hasMore, cursor};
    notices = chat(next);
    updateTrajectory(next, records, true);
    projectionBaseline = undefined;
    updateStats(next, records, true);
    records = [...records, entry];
    commandContext?.get?.('chatQuotaNotice')?.publishAppend([entry]);
    if (entry.event.type === 'model/selection') shared.setModel(entry.event.data);
  }
  // ---- Session controller path ----
  let controllerReference, controllerSession;
  const controllerStops = [];
  // The Workspace lease of an ordinary Session serves what the original reads from the Workspace: documents, images
  // and the Turn outline. A Session with no known Workspace (or a child) has none.
  async function openOutlineLease() {
    if (address !== undefined || lease !== undefined || workspaceId === undefined) return;
    try {
      const opened = await openSessionHistory(workspaceId, sessionId);
      if (!alive) { release(opened); return; }
      lease = opened;
      onHistoryLease?.(sessionId, opened, true);
      refreshOutline();
    } catch (reason) {
      if (alive) console.error(reason);
    }
  }
  function refreshOutline() {
    if (lease === undefined) return;
    const owned = lease;
    sessionTurnOutline(owned).then(value => {
      if (alive && lease === owned) outline = Array.isArray(value) ? value : [];
    }).catch(reason => { if (alive) console.error(reason); });
  }
  async function readController() {
    if (controllerSession !== undefined) {
      // A page that fails leaves the Session's historyLoadStatus at 'error' without moving the window
      // (sessions/session.ts prepareOlder); the caller (scroll, jump) stops on false and the error is shown.
      const session = controllerSession;
      const first = records[0]?.event.seq;
      busy = true;
      try {
        await session.loadOlder();
        if (!alive || controllerSession !== session) return false;
        // The original shows the failure at the history edge as its retry control (ChatView.tsx:260-271).
        olderFailed = session.getSnapshot().historyLoadStatus === 'error';
        return !olderFailed && records[0]?.event.seq !== first;
      } catch (reason) {
        if (alive) error = String(reason?.message ?? reason);
        return false;
      } finally {
        if (alive) busy = false;
      }
    }
    busy = true;
    error = '';
    void openOutlineLease();
    try {
      const {kind, ...subagent} = address ?? {};
      const target = kind === 'subagent' ? subagent : sessionId;
      const reference = sessionsService.retain(target, {source:'mainView', facets:{conversation:true}});
      controllerReference = reference;
      const binding = await reference.ready;
      if (!alive) return false;
      attachController(binding.session);
      return true;
    } catch (reason) {
      if (alive) error = String(reason?.message ?? reason);
      return false;
    } finally {
      if (alive) busy = false;
    }
  }
  function attachController(session) {
    controllerSession = session;
    const source = session.eventSource;
    controllerStops.push(source.subscribe(() => acceptWindow(source.getSnapshot(), false)));
    const chat = conversationService.binding(sessionId).target('chat');
    const publishChat = () => { notices = chatRows(chat.getSnapshot()); };
    controllerStops.push(chat.subscribe(publishChat));
    controllerStops.push(session.subscribe(() => acceptSessionState(session.getSnapshot())));
    const inbox = session.projections.faceOf('inbox');
    const publishInbox = () => {
      const value = inbox.getSnapshot();
      shared.setQueue(value?.['next-turn'] ?? [], value?.['next-step']);
    };
    controllerStops.push(inbox.subscribe(publishInbox));
    const selection = session.projections.faceOf('modelSelection');
    const publishModel = () => shared.setModel(selection.getSnapshot()?.next ?? undefined);
    controllerStops.push(selection.subscribe(publishModel));
    acceptWindow(source.getSnapshot(), true);
    acceptSessionState(session.getSnapshot());
    publishInbox();
    publishModel();
    publishChat();
  }
  function acceptSessionState(state) {
    shared.setRunning(state.running);
    olderFailed = state.historyLoadStatus === 'error';
    followError = state.openError == null ? '' : String(state.openError?.message ?? state.openError);
  }
  // Durable records of the Session's window (its transient assistant entries feed only the Chat target).
  const durableOf = entries => entries.filter(entry => entry.type !== 'transient');
  function acceptWindow(snapshot, initial) {
    const change = snapshot.change;
    hasMore = snapshot.hasMore;
    if (initial || change.kind === 'replace') {
      records = [];
      if (applyTrajectoryPage) applyTrajectoryPage = trajectoryHistory();
      // The Session's projection store keeps a watermark per key (ProjectionValueStore.seqOf), not one baseline cut,
      // so its values serve only this transcript's node rendering; they do not seed the Workspace's projection
      // store through onProjections, which needs a baseline's asOfSeq (workspace-session-projections.js acceptOpening).
      publishPage({records:durableOf(snapshot.entries), hasMore:snapshot.hasMore, cursor:snapshot.entries[0]?.event.seq ?? 0}, false);
      projectionBaseline = controllerSession.projections.values();
      return;
    }
    if (change.kind === 'prepend') {
      const older = durableOf(change.entries);
      publishPage({records:older, hasMore:snapshot.hasMore, cursor:older[0]?.event.seq ?? cursor}, false);
      return;
    }
    if (change.kind === 'append') {
      for (const entry of durableOf(change.entries)) appendRecord(entry);
      return;
    }
    if (change.kind === 'settle-assistant' && change.entry !== undefined) {
      if (records.length === 0 || records.at(-1).event.seq < change.entry.event.seq) appendRecord(change.entry);
      else insertRecord(change.entry);
    }
  }
  function appendRecord(entry) {
    const next = {records:[entry], hasMore, cursor};
    updateTrajectory(next, records, true);
    projectionBaseline = undefined;
    updateStats(next, records, true);
    records = [...records, entry];
    commandContext?.get?.('chatQuotaNotice')?.publishAppend([entry]);
    if (entry.event.type === 'turn/start' || entry.event.type === 'turn/end') refreshOutline();
  }
  function insertRecord(entry) {
    const index = records.findIndex(candidate => candidate.event.seq > entry.event.seq);
    const next = [...records.slice(0, index), entry, ...records.slice(index)];
    records = next;
    if (applyTrajectoryPage) { applyTrajectoryPage = trajectoryHistory(); updateTrajectory({records:next, hasMore, cursor}, []); }
    projectionBaseline = undefined;
    updateStats({records:next, hasMore, cursor}, []);
    commandContext?.get?.('chatQuotaNotice')?.publishAppend([entry]);
  }
  // The transcript's row index over the public Chat target: notice and user rows by seq, each visible Turn tail under
  // `tail:<seq>`, each settled assistant step under `assistant:<final seq>`; `chat` is the Chat snapshot itself.
  function chatRows(chat) {
    const rows = new Map();
    for (const node of chat?.nodes.values() ?? []) {
      if (!isVisibleChatNode(node)) continue;
      const key = chatRowKey(node);
      if (key !== undefined) rows.set(key, node);
    }
    if (chat !== undefined) rows.chat = chat;
    return rows;
  }
  async function prepareControllerStats(owner) {
    const session = controllerSession;
    if (!alive || statsFace !== owner || session === undefined) return 'retry';
    if (preparedStats?.owner === owner) consumeStatsPage(owner);
    if (!session.getSnapshot().hasMore) return 'exhausted';
    const request = session.prepareOlder();
    if (request === null) return 'retry';
    await request.promise;
    if (!alive || statsFace !== owner || controllerSession !== session) return 'retry';
    if (session.getSnapshot().historyLoadStatus !== 'pendingConsumption') return 'retry';
    if ((request.page?.entries.length ?? 0) === 0) { session.consumeOlder(); return 'exhausted'; }
    preparedStats = {owner, next:undefined};
    return 'prepared';
  }

  async function retryFollow() {
    if (controlled) { followError = ''; return controllerSession?.resync(); }
    if (followAddress === undefined) return followHistory(lease);
    if (address === undefined && lease !== undefined) void followHistory(lease);
    const events = remoteEvents;
    remoteEvents = undefined;
    await events?.dispose();
    followError = '';
    return page();
  }
  // A child's running state is the public Session list's (session-controller sessions/service.js list rows).
  const listedRunning = $derived(address === undefined || controlled ? undefined
    : snapshotOf(commandContext?.get?.('sessions')?.list)?.byId?.[sessionId]?.running);
  $effect(() => { if (listedRunning !== undefined) shared.setRunning(listedRunning); });
  // A child's live Inbox is its Session's projection in the public Session list (Session Controller control frames,
  // sessions/manager.js handleControlFrame); both targets are observed, so a steer accepted into next-step settles its
  // submission as a queued one does (session.ts:978-989 observeSubmissionInbox).
  const listedInbox = $derived(address === undefined || controlled ? undefined
    : snapshotOf(commandContext?.get?.('sessions')?.list)?.projectionsBySession?.[sessionId]?.values?.inbox);
  $effect(() => { if (listedInbox !== undefined) shared.setQueue(listedInbox['next-turn'] ?? [], listedInbox['next-step']); });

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
          shared.setRunning(false);
          return;
        }
        shared.setRunning(next.running);
        if (followAddress !== undefined) {
          // Records and the live step come from session/follow; the lease still reports the Turn outline and queue.
          const known = Math.max(followCursor, records.at(-1)?.event.seq ?? -1);
          if (next.durableCursor > known) {
            const tail = await sessionHistoryTail(id, known, next.durableCursor);
            if (!alive || lease !== id) return;
            outline = tail.outline;
            shared.setQueue(tail.queue ?? []);
            followCursor = next.durableCursor;
          }
        } else if (next.durableCursor > followCursor) {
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
          shared.setQueue(tail.queue ?? []);
          const selection = tail.records.findLast(record => record.event.type === 'model/selection');
          if (selection) shared.setModel(selection.event.data);
          followCursor = tail.cursor;
        }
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
    if (!controlled) notices=applyNoticePage(next,records);
    updateTrajectory(next, records);
    updateStats(next,records);
    records = [...next.records, ...records];
    cursor = next.cursor;
    hasMore = next.hasMore;
    if (firstPage) {
      shared.setQueue(next.queue ?? [], next.nextStep);
      shared.setModel(next.projections?.values?.modelSelection?.next ?? undefined);
      if (followAddress === undefined) followCursor = next.cursor;
      if (address === undefined && !controlled) void followHistory(lease);
    }
    return true;
  }

  async function readPage(stage) {
    if (controlled) return readController();
    busy = true;
    error = '';
    try {
      if (address === undefined && lease === undefined) {
        // The Host opens history only by the Session's own Workspace; a Session whose Workspace is unknown (an
        // embedded Session with no known creator, composer/plugin.js) is not asked for under another one.
        if (workspaceId === undefined) throw new Error('Session workspace unknown');
        const opened = await openSessionHistory(workspaceId, sessionId);
        if (!alive) { release(opened); return; }
        lease = opened;
        onHistoryLease?.(sessionId, opened, true);
        sessionTurnOutline(lease).then(value => {
          if (alive) outline = Array.isArray(value) ? value : [];
        }).catch(reason => { if (alive) console.error(reason); });
      }
      if (followAddress !== undefined && remoteEvents === undefined) {
        try {
          return await openRemote();
        } catch (reason) {
          if (address !== undefined || reason?.code !== 'gateway/invocation-unavailable') throw reason;
          followAddress = undefined;
        }
      }
      if (followAddress !== undefined) {
        olderPage = undefined;
        await remoteEvents.prepend({beforeSeq:records[0]?.event.seq, ...HISTORY_PAGE_OPTIONS});
        const next = olderPage;
        olderPage = undefined;
        if (!alive || next === undefined) return false;
        return stage ? stage(next) : publishPage(next, false);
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
    // A child's durable images resolve through the Conversation service's cache (assembly.ts imageUrl); an ordinary
    // Session's through its history lease.
    images = address === undefined ? historicalImages(sessionId, () => lease) : {
      load:attachment => commandContext?.get?.('uiConversation')?.imageUrl(sessionId, attachment)
        ?? Promise.reject(new Error('image loader unavailable')),
      dispose() {},
    };
    shared.setLoadImage(images.load);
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
      if (shared.loadImage === images.load) shared.setLoadImage(undefined);
      images.dispose();
      media.dispose();
      void remoteEvents?.dispose();
      remoteEvents = undefined;
      for (const stop of controllerStops.splice(0)) stop();
      controllerReference?.release();
      controllerReference = undefined;
      controllerSession = undefined;
      if (lease !== undefined) {
        onHistoryLease?.(sessionId, lease, false);
        release(lease);
      }
    };
  });

  // Durable user messages retire the local submission echoes carrying their request id (session.ts:1013-1030).
  $effect(() => {
    const ids = new Set();
    for (const {event} of records) {
      const source = event.type === 'user/message' ? event.data?.source : undefined;
      if (source?.kind === 'user' && typeof source.rpcId === 'string') ids.add(source.rpcId);
    }
    shared.retireSubmissions?.(ids);
  });
  // Local submission echoes the Chat shows (ChatView.tsx:184-208, ChatFlow.tsx:64-95): every echo not placed in the
  // queue dock and not yet read as a durable message (durable messages retire theirs, above). Transcript echoes open
  // the next Turn and precede the running assistant; steering echoes follow it. The bubble is the user-style row with
  // the echo's preview attachments (MessageItem.tsx PendingSubmissionBubble); a steering echo is marked pending.
  const pendingSession = $derived(snapshotOf(shared.session));
  const echoes = $derived((pendingSession?.pendingSubmissions ?? []).filter(item => item.placement !== 'queued')
    .map(item => ({...item, content:{text:item.text, extraBlocks:[], attachments:item.attachments.map(attachment => attachment.type === 'image'
      ? {type:'image', image:{preview:{url:attachment.value.previewUrl, ...(attachment.value.name === undefined ? {} : {name:attachment.value.name}),
        ...(attachment.value.width === undefined ? {} : {width:attachment.value.width}),
        ...(attachment.value.height === undefined ? {} : {height:attachment.value.height})}}}
      : {type:'file', file:attachment.value})}})));
  const messages = $derived.by(() => {
    const result = [];
    let turn, i = 0, reposition = false;
    // Tool calls an assistant block of this window names: their Chat node renders at that block.
    const namedCalls = new Set();
    for (const {event} of records) {
      while (i < outline.length && outline[i].seq <= event.seq) turn = outline[i++].turn;
      if (event.type === 'turn/start' && Number.isSafeInteger(event.data?.turn) && (turn === undefined || event.data.turn > turn)) turn = event.data.turn;
      // The projected completed-Turn tail (chat-history.js): its data is turn-tail.js tailData.
      const tailNode = event.type === 'turn/end' ? notices.get('tail:' + event.seq) : undefined;
      const tail = tailNode ? {seq:event.seq, turn:tailNode.data.turn, tail:tailNode.data, tailNode} : undefined;
      const notice=notices.get(event.seq);
      const userKind=notice?.kind==='user'||notice?.kind==='steering'?notice.kind:undefined;
      if(notice&&!userKind){
        result.push({seq:event.seq,turn:notice.data.turn??notice.location.turn?.turn??turn,notice});
        if(notice.anchorSeq!==event.seq)reposition=true;
        if (tail) result.push(tail);
        continue;
      }
      if (tail) { result.push(tail); continue; }
      // A visible Tool call whose assistant message lies outside the window (the window opens at its tool/call) is its
      // own row through the Chat view's tool-call seat (tool.ts:325 projects it from tool/call alone).
      if (renderChatNode && event.type === 'tool/call' && typeof event.data?.callId === 'string'
        && !namedCalls.has(event.data.callId) && notices.get('tool:' + event.data.callId)) {
        namedCalls.add(event.data.callId);
        result.push({seq:event.seq, turn, toolNode:notices.get('tool:' + event.data.callId),
          toolCall:{callId:event.data.callId, name:event.data.name ?? '', arguments:event.data.arguments ?? ''}});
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
      if (!user && !context) for (const block of data.content) if (block?.type === 'tool-call' && block.id) namedCalls.add(String(block.id));
      result.push({seq:event.seq,time:event.time,userKind,turn,user,context, contextMessage:context?data:undefined, blocks,
        content: parts && {text:parts.text, attachments:parts.attachments, extraBlocks:parts.rest}});
    }
    if(reposition)result.sort((a,b)=>(a.notice?.anchorSeq??a.seq)-(b.notice?.anchorSeq??b.seq));
    return result;
  });
  const rail = $derived.by(() => {
    const locations = new Map(), nodes = new Map();
    for (const row of messages) {
      if (row.turn === undefined || row.tail) continue;
      const key = String(row.seq);
      if (!locations.has(row.turn)) locations.set(row.turn, []);
      locations.get(row.turn).push(key);
      if(row.notice){nodes.set(key,{...row.notice,key});continue;}
      // A standalone Tool row is its 'tool-call' Chat node in the navigator (it has no message blocks).
      if(row.toolCall){nodes.set(key,{...row.toolNode,key});continue;}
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
  {#if tabOf('trajectory')}
  <div role="tabpanel" id={tabOf('trajectory').panelId} aria-labelledby={tabOf('trajectory').id} tabindex="0" hidden={view !== 'trajectory'}>
    {#if trajectoryVisited}
      <TrajectoryLedger {language} {callFocus} {watchToolResult} inspectorVisible={view === 'trajectory' && !requestFocus} onCallApplied={focus => { if (callFocus === focus) callFocus = undefined; }}
        snapshot={trajectory} active={liveActive} {busy} {hasMore} loadOlder={page}
        error={error || inspectionError || followError} reload={reloadTrajectory} {inspectRequest} {inspectCompaction} retryLabel={base.retry}
        loadImage={images?.load} {imageLabels} fileDrag={media?.fileDrag} {getTriggerProps}/>
    {/if}
  </div>
  {/if}
  {#if statsText && tabOf('stats')}
    <div class="statistics-panel" role="tabpanel" id={tabOf('stats').panelId} aria-labelledby={tabOf('stats').id} tabindex="0" hidden={view !== 'stats'}>
      {#if view === 'stats' && statsError}<p role="alert">{statsError}</p>{/if}
      {#if view === 'stats' && statsFace}
        {@const View=statsFace.View}
        <View {...statsFace} t={statsText}/>
      {/if}
    </div>
  {/if}
  <div role="tabpanel" id={tabOf('chat').panelId} aria-labelledby={tabOf('chat').id} tabindex="0" hidden={view !== 'chat'}>
  {#if view === 'chat'}
  <TurnNavigator items={rail} {activeTurn} {busyTurn} navigate={jump} {words} />
  {#if error}
    <p role="alert">{error} <button onclick={page}>{base.retry}</button></p>
  {:else if busy}
    <p role="status">{words[cursor === undefined ? 'chat.loadingHistory' : 'chat.loadingOlder']}</p>
  {:else if hasMore}
    <button onclick={page} data-chat-history={olderFailed ? 'error' : 'more'}>{words[olderFailed ? 'chat.retryOlder' : 'chat.loadOlder']}</button>
  {:else}
    <p>{words['chat.historyStart']}</p>
  {/if}
  <!-- User text: with the Chat view, the `conversation.user.text` Factory (UserContent.tsx:48) renders it through the
       registered user-text rules and their node renderers (file, folder, skill, Session references); otherwise, and as
       the Factory's fallback, the plain run. -->
  {#snippet userText({text, facts, interactive, ellipsis})}
    {#snippet plainText()}<span class={textStyles.plainRun}>{text}</span>{/snippet}
    {#if renderUserText}
      <FactoryOutlet request={renderUserText({text, facts:facts ?? {}, interactive:interactive ?? false, ellipsis:ellipsis ?? false})}
        fallback={plainText} />
    {:else}{@render plainText()}{/if}
  {/snippet}
  <!-- One Tool call: with the Chat view, its 'tool-call' Chat node renders through the 'conversation.chat.node' seat
       keyed 'tool-call' (ChatView.tsx ChatNodeSeat; ui-tool apply.ts:38-46 ToolCallTree), with today's disclosure as the
       fallback when no entry claims it or the Chat target has no node for the call yet. -->
  {#snippet toolCallRow(callId, name, args)}
    {#snippet toolDirect()}
      <details><summary>{name}</summary><pre>{args}</pre></details>
      {#if toolCallView && callId}<button type="button" onclick={() => inspectCall(callId)}>{imageWords['row.inspect']}</button>{/if}
    {/snippet}
    {@const toolNode = renderChatNode && callId ? notices.get('tool:' + callId) : undefined}
    {#if toolNode}
      <ForwardSlot request={renderChatNode('tool-call', {...nodeOwner, node:toolNode, useChat, useDisclosure,
        useTurnData:turnDataOf(toolNode)}, toolDirect)}/>
    {:else}{@render toolDirect()}{/if}
  {/snippet}
  {#each messages as item (item.tail ? 'tail:' + item.seq : item.seq)}
    {#if item.toolCall}
      <article data-turn={item.turn} data-seq={item.seq}>{@render toolCallRow(item.toolCall.callId, item.toolCall.name, item.toolCall.arguments)}</article>
    {:else if item.tail}
      {#snippet tailDirect()}
        <TurnTailNode node={item.tailNode} {useChat} {openFile} {forkAt} t={contextTranslate}/>
      {/snippet}
      {#if renderChatNode}
        <ForwardSlot request={renderChatNode('turn-tail', {...nodeOwner, node:item.tailNode, useChat, useDisclosure,
          useTurnData:turnDataOf(item.tailNode)}, tailDirect)}/>
      {:else}{@render tailDirect()}{/if}
    {:else}
    <article data-turn={item.turn} data-seq={item.seq} data-chat-flow-kind={item.userKind} class={item.content ? messageStyles.userRow : undefined}>
      {#snippet content(node)}
        {#each item.blocks as entry (entry.key)}
          {@const block = entry.block}
          {#if entry.images}
            <!-- Through the 'assistant-step' node each consecutive image group is the declared
                 'conversation.chat.message.images' slot (AssistantMarkdown.tsx:115-131); the gallery is its occupant. -->
            {#if node?.renderSlot}<ForwardSlot request={node.renderSlot('conversation.chat.message.images', entry.images)} />{:else}
            <ImageGallery images={entry.images.images} load={entry.images.loadImage} align={entry.images.align}
              labels={imageLabels} fileDrag={media.fileDrag} {getTriggerProps} />{/if}
          {:else if block.type === 'text'}
            {#if item.user}<p>{block.text}</p>{:else}<Markdown text={block.text} {labels} textInteractionSource />{/if}
          {:else if block.type === 'reasoning'}
            {#if block.text.trim() !== ''}
              <ReasoningRow text={block.text} running={false} renderSlot={node?.renderSlot} usePresentation={node?.usePresentation}
                useDisclosure={node?.useDisclosure} textInteractionSource={settledMessage(item.seq)} t={contextTranslate}/>
            {/if}
          {:else if block.type === 'image'}
            <p>{block.attachment?.name || words['image.dialog']}</p>
          {:else if block.type === 'tool-call'}
            {@render toolCallRow(block.id, block.name, block.arguments)}
          {/if}
        {/each}
      {/snippet}
      {#if item.notice?.kind==='system-prompt'}
        <SystemPromptNodeView node={item.notice} t={contextTranslate}/>
      {:else if item.notice?.kind==='turn-trigger'}
        <TurnTriggerNodeView node={item.notice} t={contextTranslate}/>
      {:else if item.notice?.kind==='model-retry'}
        <ModelRetryNodeView node={item.notice} t={contextTranslate} inspectRequest={nodeOwner.inspectRequest}/>
      {:else if item.notice}
        <Nodes node={(item.notice.kind==='turn-error'?TurnErrorNodeView:TurnMaxTokensNodeView)({node:item.notice,t:contextTranslate})}/>
      {:else if item.context}
        <div class={messageStyles.contextRow}><ContextMessage content={item.contextMessage.content} source={item.contextMessage.source} t={contextTranslate}/></div>
      {:else if item.content}
        {@const userNode = notices.get(item.seq)}
        <!-- A durable user message is interactive text with its node's confirmed facts (MessageItem.tsx:244-262, :374-379). -->
        <UserContent content={item.content} {words} loadImage={images.load} interactive
          facts={{...(userNode?.data?.referenceLabels === undefined ? {} : {sessionLabels:userNode.data.referenceLabels}),
            ...(userNode?.data?.skillNames === undefined ? {} : {skillNames:userNode.data.skillNames})}}>
          {#snippet textSlot(owner)}{@render userText(owner)}{/snippet}
          {#snippet imageSlot(owner)}
            <ImageGallery images={owner.images} load={owner.loadImage} align={owner.align} compact={owner.compact}
              labels={imageLabels} fileDrag={media.fileDrag} {getTriggerProps} />
          {/snippet}
        </UserContent>
        {#if item.userKind}
          <MessageIconActions text={item.content.text} time={item.time} clock="start" className={messageStyles.actions} t={contextTranslate}/>
        {/if}
      {:else if renderChatNode}
        {#snippet direct()}{@render content()}{/snippet}
        {@const stepNode = notices.get('assistant:' + item.seq)}
        {#if stepNode}
          <ForwardSlot request={renderChatNode('assistant-step', {...nodeOwner, node:stepNode, content, useChat, useDisclosure,
            useTurnData:turnDataOf(stepNode)}, direct)}/>
        {:else}{@render direct()}{/if}
      {:else}{@render content()}{/if}
    </article>
    {/if}
  {/each}
  {#snippet echoRow(item)}
    <article data-submission-echo={item.placement} data-pending={item.placement === 'steering' ? '' : undefined}>
      <UserContent content={item.content} {words} loadImage={images?.load}>
        {#snippet textSlot(owner)}{@render userText(owner)}{/snippet}
        {#snippet imageSlot(owner)}
          <ImageGallery images={owner.images} load={owner.loadImage} align={owner.align} compact={owner.compact}
            labels={imageLabels} fileDrag={media.fileDrag} {getTriggerProps} />
        {/snippet}
      </UserContent>
      <MessageIconActions text={item.text} time={item.time} clock="start" className={messageStyles.actions} t={contextTranslate}/>
    </article>
  {/snippet}
  {#each echoes.filter(item => item.placement === 'transcript') as item (item.requestId)}{@render echoRow(item)}{/each}
  {#if liveNode}
    {@const liveBlocks = liveNode.data.blocks}
    {#key liveNode.key}
      <article data-turn={liveNode.data.turn} aria-live="off" aria-busy="true">
        {#snippet live(node)}
          {#each liveBlocks as block, index}
            {#if block.kind === 'text' && block.text}
              <!-- AssistantNodeView.tsx:54 / AssistantMarkdown.tsx:89: a running step's text streams (an open math fence
                   shows its source until the step settles). -->
              <Markdown text={block.text} {labels} streaming={liveNode.data.status === 'running'} textInteractionSource />
            {:else if block.kind === 'reasoning' && block.text.trim() !== ''}
              <ReasoningRow text={block.text} running={index === liveBlocks.length - 1} renderSlot={node?.renderSlot}
                usePresentation={node?.usePresentation} useDisclosure={node?.useDisclosure} t={contextTranslate}/>
            {:else if block.kind === 'tool-call' && block.name}
              {@render toolCallRow(block.callId, block.name, block.argsRaw)}
            {/if}
          {/each}
        {/snippet}
        {#if renderChatNode}
          {#snippet liveDirect()}{@render live()}{/snippet}
          <ForwardSlot request={renderChatNode('assistant-step', {...nodeOwner, node:liveNode, content:live, useChat, useDisclosure,
            useTurnData:turnDataOf(liveNode)}, liveDirect)}/>
        {:else}{@render live()}{/if}
      </article>
    {/key}
  {/if}
  {#each echoes.filter(item => item.placement === 'steering') as item (item.requestId)}{@render echoRow(item)}{/each}
  {#if followError}
    <p role="alert">{followError} <button onclick={() => void retryFollow()}>{base.retry}</button></p>
  {/if}
  {/if}
  </div>
</section>
{#if dragFailure}
  {#key dragFailure}<Toast text={(dragWords[language] ?? dragWords.en).failed} onDone={() => dragFailure=0}/>{/key}
{/if}

{#if requestFocus}
  <RequestInspection {language} {selectedRequest} {trajectory} completeHistory={!hasMore} loading={inspectionLoading}
    error={inspectionError || (requestPageFailure !== undefined && requestPageFailure.focus === requestFocus ? requestPageFailure.text : '')}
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
