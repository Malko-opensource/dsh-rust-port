// One opened Session's conversation state, shared by the transcript (which follows the Host output and writes
// running / queue / model / the history image loader here), the queue dock and the composer (which read it). It is
// the product's stand-in for the per-Session faces the original reaches through the Session scope: the Session
// snapshot (`useSession`), the `inbox` / `modelSelection` projections (`useProjection`), the input machine state
// (`useInput`) and its `inputActions` (ui-conversation input/hub.ts), and the Conversation service's queue and image
// operations (queue/QueueDock.tsx:403-412). Values are plain observables ({getSnapshot, subscribe}) so the slot
// renderer can bind them as standard hooks and Svelte can read them through sidebar-snapshot.js.
import {get} from 'svelte/store';
import {draftsHoldingAttachments} from './draft-pool.js';
import {formatQuoteText} from '../ported/packages/client/ui-primitives/src/client/markdown/quote-text.ts';
import * as conversationLocales from '../ported/packages/client/ui-conversation/src/client/locales.ts';

/** A minimal observable value. */
export class Observable {
  listeners = new Set();
  constructor(value) { this.value = value; }
  getSnapshot = () => this.value;
  subscribe = listener => {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  };
  set(next) {
    if (Object.is(next, this.value)) return;
    this.value = next;
    for (const listener of [...this.listeners]) listener();
  }
}

const ABSENT = new Observable(undefined);
const EMPTY = Object.freeze([]);

// Live Session objects by id; the queue dock's injected face resolves its Session here (the original resolves it
// through `ctx.sessions.scope(sessionId).get('conversation')`, which the product does not have).
const live = new Map();

/**
 * The published conversation Session for one id, if a surface has opened it.
 * @param sessionId - Session id.
 * @returns the shared Session object or undefined.
 */
export function conversationSession(sessionId) {
  return live.get(sessionId);
}

/** The ui-conversation dictionary text for a language (locales.ts), English when the language has none. */
const conversationText = (language, key) => (conversationLocales[language] ?? conversationLocales.en)[key]
  ?? conversationLocales.en[key] ?? key;

// Per-Session marker that a page unload discarded the draft's browser-owned attachments (input/hub.ts:69-91): an
// unloading page marks every published Session whose draft holds attachments (and is not removed); the Session's next
// composer object reports the loss once as an error notice (hub.ts:237); a back-forward cache restore keeps the
// drafts, so it takes the marks it just wrote (hub.ts:105-119).
const UNLOAD_MARK_PREFIX = 'dsh.composer-draft-attachments-unloaded';
// Every pooled draft with attachments, published or not (hub.ts:273), except a published Session the controller reports
// removed (hub.ts draftNeedsHold).
const draftHeldSessions = () => draftsHoldingAttachments().filter(id => live.get(id)?.holdsAttachments() ?? true);
function writeUnloadMarks(sessionIds) {
  try {
    for (const sessionId of sessionIds) localStorage.setItem(`${UNLOAD_MARK_PREFIX}.${sessionId}`, '1');
  } catch (error) {
    console.error('conversation draft attachment unload marks could not be saved; a reload cannot report the loss', error);
  }
}
/** Remove one Session's unload marker. @returns whether the marker was present. */
export function takeUnloadMark(sessionId) {
  try {
    const key = `${UNLOAD_MARK_PREFIX}.${sessionId}`;
    const marked = localStorage.getItem(key) !== null;
    localStorage.removeItem(key);
    return marked;
  } catch (error) {
    console.error('conversation draft attachment unload mark could not be read', error);
    return false;
  }
}
let unloadListening = false;
function listenForUnload() {
  if (unloadListening || typeof window === 'undefined') return;
  unloadListening = true;
  window.addEventListener('pagehide', () => { writeUnloadMarks(draftHeldSessions()); });
  window.addEventListener('pageshow', event => {
    if (!event.persisted) return;
    for (const sessionId of draftHeldSessions()) takeUnloadMark(sessionId);
  });
}

// Listeners told when the object published for a Session id changes (a replacement surface republishes it, or the
// last one goes away): the `conversation` service's input facades move their subscriptions to the current object.
const publicationListeners = new Map();
const announcePublication = sessionId => {
  for (const listener of [...(publicationListeners.get(sessionId) ?? [])]) listener();
};
/**
 * Follow which object is published for one Session id.
 * @param sessionId - Session id.
 * @param listener - called after the published object changed.
 * @returns the disposer.
 */
export function followPublication(sessionId, listener) {
  let listeners = publicationListeners.get(sessionId);
  if (listeners === undefined) publicationListeners.set(sessionId, listeners = new Set());
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
    if (listeners.size === 0 && publicationListeners.get(sessionId) === listeners) publicationListeners.delete(sessionId);
  };
}

// The input-trigger controller and command popup of a Session (input/hub.ts:403-412 controller/popup): set by the
// ui-conversation plugin while the `inputTriggers` / `commandUi` services can answer for the Session's binding.
const ABSENT_RESOLVER = () => undefined;
let resolveTriggers = ABSENT_RESOLVER;
let resolvePopup = ABSENT_RESOLVER;
/**
 * Install the Session-id resolvers of the input-trigger controller and the command popup.
 * @param resolvers - {controller(sessionId), popup(sessionId)}.
 * @returns the disposer.
 */
export function setInputTriggerResolvers({controller, popup = ABSENT_RESOLVER}) {
  resolveTriggers = controller;
  resolvePopup = popup;
  return () => {
    if (resolveTriggers !== controller) return;
    resolveTriggers = ABSENT_RESOLVER;
    resolvePopup = ABSENT_RESOLVER;
  };
}

/** Every published shared Session object. */
export function publishedSessions() {
  return [...live.values()];
}

// View definitions ({target, accepts}) offered to openView and inspection: the Conversation service's View registry
// (composer/ui-conversation.js `views`, e.g. ui-trajectory's trajectoryViewDefinition) while the plugin follows it,
// plus definitions registered here directly (registerViewDefinition, the stand-in without a `sessions` service). A
// registered `conversation.view` whose definition accepts a focus kind takes that focus through openView and is an
// inspection target.
export const viewDefinitions = new Observable(Object.freeze([]));
let localDefinitions = Object.freeze([]);
let registryDefinitions = Object.freeze([]);
const refreshDefinitions = () => viewDefinitions.set(Object.freeze([...registryDefinitions,
  ...localDefinitions.filter(local => !registryDefinitions.some(definition => definition.target === local.target))]));

/**
 * Register a View definition.
 * @param definition - {target: View id, accepts: focus kinds}.
 * @returns the disposer.
 */
export function registerViewDefinition(definition) {
  localDefinitions = Object.freeze([...localDefinitions, definition]);
  refreshDefinitions();
  return () => {
    localDefinitions = Object.freeze(localDefinitions.filter(item => item !== definition));
    refreshDefinitions();
  };
}

/**
 * Follow a Conversation View registry ({entries, subscribe}) as the source of View definitions.
 * @param registry - the Conversation service's `views`.
 * @returns the disposer.
 */
export function followViewRegistry(registry) {
  const sync = () => {
    registryDefinitions = Object.freeze([...registry.entries()]);
    refreshDefinitions();
  };
  sync();
  const stop = registry.subscribe(sync);
  return () => {
    stop();
    registryDefinitions = Object.freeze([]);
    refreshDefinitions();
  };
}

/**
 * The `uiConversation.views` face real contributors register through (ui-trajectory
 * registerTrajectoryConversationView calls `ctx.uiConversation.views.register(trajectoryViewDefinition)`).
 * @param onDispose - receives each registration's disposer, so the caller's scope can withdraw it.
 * @returns {register}.
 */
export function conversationViewsFace(onDispose = () => {}) {
  return {register:definition => { onDispose(registerViewDefinition(definition)); }};
}

/**
 * Create one Session's shared conversation state.
 * @param options.sessionId - the Session id.
 * @param options.draft - the Session's draft store (composer/draft-pool.js), optional.
 * @param options.session - the remote session face getter (`remote.session`), optional.
 * @param options.composer - the composer's product inputs ({language, canUpload, fileDrag, readCatalog, selectModel}).
 * @param options.transcript - the transcript's product props (SessionTranscript), read by the `conversation.session`
 *   entry; getters keep them live.
 * @param options.controller - the Session controller's snapshot source ({getSnapshot, subscribe}), when a `sessions`
 *   service binds the Session: its `subagent` and `removed` facts feed the snapshot. Without one the Session is an
 *   ordinary, present Session (the desktop Host opens only ordinary Sessions, runtime/src/workspaces.rs:636).
 * @returns the shared object; `publish()` makes it resolvable by id until its disposer runs.
 */
/**
 * Whether the Session lets features outside the composer insert quotes (input/facade.ts:383-389
 * sessionAcceptsInsertion): not for a removed Session, a subagent that cannot be continued, or a blocked composer.
 * @param facts - the Session's snapshot (removed, subagent), or undefined.
 * @param block - the Session's composer block, or undefined.
 */
export function acceptsInsertion(facts, block) {
  if (facts != null && (facts.removed || (facts.subagent != null && facts.subagent.address?.mode !== 'continuable'))) return false;
  return block === undefined;
}

// Draft revisions by draft store (one per Session draft in the pool), shared by every object published over it.
const draftRevisions = new WeakMap();
const draftRevisionOf = draft => {
  let revision = draftRevisions.get(draft);
  if (revision === undefined) draftRevisions.set(draft, revision = {text:undefined, rev:0});
  return revision;
};

export function createConversationSession({sessionId, draft, session, composer, transcript, controller, composerBlock} = {}) {
  const running = new Observable(false);
  const queue = new Observable(EMPTY);
  const model = new Observable(undefined);
  const notice = new Observable(null);
  // Local submission echoes (SessionSnapshot.pendingSubmissions, api/session-controller sessions/session.ts:239-256,
  // 1013-1030): one per draft submission, placed by the Session's running state when it begins ('transcript' when
  // idle, else 'queued' or 'steering'), published once the Host accepted the prompt, retired when the prompt fails,
  // when a queued one's queue row arrives, or when the transcript reads the durable message carrying its request id.
  let echoes = EMPTY;
  let pendingSubmissions = EMPTY;
  // Request ids whose accepted echo retired: the draft keeps reporting its last accepted submission until the next
  // one begins. A submission that begins again (a retry reuses its request id) clears the mark.
  const retired = new Set();
  const snapshotNow = () => {
    const facts = controller?.getSnapshot();
    return {sessionId, running:running.value, pendingSubmissions, subagent:facts?.subagent ?? null, removed:facts?.removed ?? false,
      openState:'open', openError:null, promptError:null, blank:false};
  };
  const snapshot = new Observable(snapshotNow());
  const refreshSnapshot = () => snapshot.set(snapshotNow());
  const setEchoes = next => {
    if (next === echoes) return;
    echoes = next;
    const published = echoes.filter(echo => echo.accepted).map(({accepted: _accepted, ...echo}) => echo);
    pendingSubmissions = published.length === 0 ? EMPTY : published;
    refreshSnapshot();
  };
  const trackSubmission = value => {
    const current = value?.submission ?? null;
    let next = echoes;
    if (current !== null) {
      const known = next.find(echo => echo.requestId === current.requestId);
      if (!current.accepted) retired.delete(current.requestId);
      if (known === undefined && retired.has(current.requestId)) {
        // Already retired.
      } else if (known === undefined) {
        next = [...next, {requestId:current.requestId, placement:running.value ? current.mode === 'steer' ? 'steering' : 'queued' : 'transcript',
          time:Date.now(), text:current.text, attachments:current.attachments, accepted:current.accepted}];
      } else if (current.accepted && !known.accepted) {
        next = next.map(echo => echo === known ? {...echo, accepted:true} : echo);
      }
    }
    // An echo whose submission ended before acceptance failed; it leaves without a retirement mark.
    if (next.some(echo => !echo.accepted && echo.requestId !== current?.requestId)) {
      next = next.filter(echo => echo.accepted || echo.requestId === current?.requestId);
    }
    setEchoes(next);
  };
  const retire = (ids, placement) => {
    if (echoes.length === 0 || ids.size === 0) return;
    const leaves = echo => ids.has(echo.requestId) && (placement === undefined || echo.placement === placement);
    const next = echoes.filter(echo => !leaves(echo));
    if (next.length === echoes.length) return;
    for (const echo of echoes) if (leaves(echo)) retired.add(echo.requestId);
    setEchoes(next);
  };
  const inbox = new Observable(undefined);
  const modelSelection = new Observable(undefined);
  // View selection (stores.ts:21-33 `view` / `viewRequest`, DefaultConversationViews.tsx:20-41): the selected view id
  // and the pending focus request {view, focus}. The transcript registers its own tab selector and inspection
  // callbacks (its trajectory tab is the product's inspection target).
  const viewSelection = new Observable({view:null, viewRequest:null});
  const inspection = new Observable({call:undefined, request:undefined});
  let selectTranscriptView;
  let loadImage;
  let editor;
  let noticeSeq = 0;
  // The draft revision lives with the shared draft (input/editor runtime draftRev), not with this object: a
  // replacement object over the same draft continues the count, and its creation retires every selection captured
  // through an earlier editor (a delayed insertion then refuses instead of overwriting newer text).
  const revision = draft === undefined ? undefined : draftRevisionOf(draft);
  if (revision !== undefined) revision.rev++;
  const draftRevOf = text => {
    if (text !== revision.text) { revision.text = text; revision.rev++; }
    return revision.rev;
  };

  const readDraft = () => draft === undefined ? undefined : get(draft);
  const inputValue = () => {
    const value = readDraft();
    if (value === undefined) return undefined;
    const draftRev = draftRevOf(value.text);
    return {draft:value.text, attachmentIds:value.attachments.map(item => item.id), draftRev,
      phase:value.sending ? 'sending' : 'plain', occurrences:EMPTY, queue:queue.value};
  };
  // The input face follows the draft store and the queue; svelte/store calls a subscriber once on subscription,
  // which the observable contract does not, so that first call is skipped.
  let input = inputValue();
  const inputListeners = new Set();
  // Adopt the current draft into the cached snapshot; returns whether it changed.
  const adoptInput = () => {
    const next = inputValue();
    const previous = input;
    if (previous !== undefined && next !== undefined && previous.draft === next.draft && previous.phase === next.phase
      && previous.queue === next.queue && previous.attachmentIds.length === next.attachmentIds.length
      && previous.attachmentIds.every((id, index) => id === next.attachmentIds[index])) return false;
    input = next;
    return true;
  };
  const refreshInput = () => {
    if (adoptInput()) for (const listener of [...inputListeners]) listener();
  };
  let stopDraft;
  const inputSource = draft === undefined ? ABSENT : {
    getSnapshot: () => input,
    subscribe(listener) {
      if (stopDraft === undefined) {
        // The draft may have changed while nobody listened: the first subscriber starts from the current draft
        // (the store's own first call, which the observable contract does not make, is then skipped).
        adoptInput();
        let first = true;
        const stop = draft.subscribe(() => { if (first) first = false; else refreshInput(); });
        const stopQueue = queue.subscribe(refreshInput);
        stopDraft = () => { stop(); stopQueue(); };
      }
      inputListeners.add(listener);
      return () => {
        inputListeners.delete(listener);
        if (inputListeners.size === 0) { stopDraft?.(); stopDraft = undefined; }
      };
    },
  };

  const focusEditor = () => { editor?.focus?.({preventScroll:true}); };
  /** The composer text surface registers itself so insertions address its selection (InputActions). */
  function attachEditor(element) {
    editor = element;
    return () => { if (editor === element) editor = undefined; };
  }
  const inputActions = draft === undefined ? undefined : {
    captureInsertion() {
      const text = readDraft().text;
      const start = editor?.selectionStart ?? text.length;
      const end = editor?.selectionEnd ?? text.length;
      return {start, end, draftRev:draftRevOf(text)};
    },
    insertText(text, span) {
      const value = readDraft();
      if (value.sending || span.draftRev !== draftRevOf(value.text) || span.end > value.text.length) return false;
      draft.setText(value.text.slice(0, span.start) + text + value.text.slice(span.end));
      return true;
    },
    /**
     * Insert one quote at the caret (input/facade.ts:288-293, editor/runtime.ts:374-382): the textarea has no quote
     * node, so the quote's model-visible Markdown (formatQuoteText, QuoteNode.getTextContent) and the separating space
     * go into the text. Refused while sending, for blank text, and when the Session does not accept insertions
     * (removed, a subagent that cannot be continued, a composer block: acceptsInsertion).
     */
    insertQuote(text) {
      const value = readDraft();
      if (value === undefined || value.sending || typeof text !== 'string' || text.trim() === '') return false;
      if (!acceptsInsertion(snapshotNow(), composerBlock?.())) return false;
      const quote = formatQuoteText(text.replace(/\r\n?/gu, '\n')) + ' ';
      // The caret addresses the text the editor shows; a draft not yet rendered there inserts at its end.
      const at = editor !== undefined && editor.value === value.text ? editor.selectionEnd ?? value.text.length : value.text.length;
      draft.setText(value.text.slice(0, at) + quote + value.text.slice(at));
      focusEditor();
      return true;
    },
    setDraft(text) { draft.setText(text); },
    /**
     * Plain text over a pick-time span (input/facade.ts:671-675 insertText, the 'slash/input-insert-text' verb): refused
     * on a stale draft revision or a span outside the draft; the caret lands after the text and the trigger re-tracks
     * there (an open token reopens the menu).
     */
    triggerInsertText(text, span) {
      const value = readDraft();
      if (value === undefined || span.draftRev !== draftRevOf(value.text)) return false;
      if (span.start < 0 || span.start > span.end || span.end > value.text.length) return false;
      replaceDraft(value.text, span.start, span.end, text);
      return true;
    },
    /**
     * Consume a command token after business success (input/facade.ts:648-660 consumeToken): a span guard splices the
     * span out on an equal revision; a bare-token guard clears a draft whose trimmed text is that token.
     */
    triggerConsumeToken(guard) {
      const value = readDraft();
      if (value === undefined) return false;
      if (guard.kind === 'span') {
        if (guard.span.draftRev !== draftRevOf(value.text) || guard.span.start === guard.span.end) return false;
        if (guard.span.end > value.text.length) return false;
        replaceDraft(value.text, guard.span.start, guard.span.end, '');
        return true;
      }
      if (guard.token === '' || value.text.trim() !== guard.token) return false;
      draft.setText('');
      return true;
    },
    persistDraft() {},
    addAttachments: () => false,
    removeAttachment(id) { draft.remove(id); },
    pruneAttachments() {},
    submit() { void draft.send('queue'); },
  };

  let unloadChecked = false;
  // Replace [start, end) of the draft and put the caret after the replacement, in the editor showing it.
  function replaceDraft(text, start, end, replacement) {
    const next = text.slice(0, start) + replacement + text.slice(end);
    draft.setText(next);
    const caret = start + replacement.length;
    if (editor !== undefined) {
      editor.value = next;
      editor.setSelectionRange?.(caret, caret);
    }
    self.triggers.track();
  }
  // The caret the trigger tracks: a collapsed selection in the editor showing the draft (a range selection tracks
  // nothing, projection.ts caret null); without an editor, the draft end.
  const trackedCaret = text => {
    if (editor === undefined) return text.length;
    if (editor.value !== text || editor.selectionStart !== editor.selectionEnd) return null;
    return editor.selectionEnd ?? text.length;
  };
  let wasSending = false;
  let filePicker;
  const self = {
    sessionId, draft, running, queue, model, notice, inputActions, attachEditor, composer, transcript,
    /**
     * The composer's input-trigger face (input/facade.ts:245-262 onEditorUpdate track, :509-531 arbitrate / space,
     * hub.ts dismissPopup; apply.ts:558-568 toggleCommandMenu), inert while no controller answers for the Session.
     */
    /** The composer registers its file picker ({open, accepts}); the 'file' command opens it (hub.ts pickFiles). */
    attachFilePicker(picker) {
      filePicker = picker;
      return () => { if (filePicker === picker) filePicker = undefined; };
    },
    canPickFiles:() => filePicker?.accepts() ?? false,
    pickFiles() { if (filePicker?.accepts()) filePicker.open(); },
    triggers:{
      available:() => resolveTriggers(sessionId) !== undefined,
      track() {
        const controller = resolveTriggers(sessionId);
        const value = readDraft();
        if (controller === undefined || value === undefined) return;
        const rev = draftRevOf(value.text);
        if (value.sending) { controller.track(value.text, 0, {tier:'frozen'}, rev); return; }
        const caret = trackedCaret(value.text);
        if (caret !== null) controller.track(value.text, caret, {tier:'plain'}, rev);
      },
      arbitrate:(key, composing) => resolveTriggers(sessionId)?.arbitrate(key, composing) ?? 'pass',
      space:() => resolveTriggers(sessionId)?.onSpace() ?? false,
      dismissPopup() { resolvePopup(sessionId)?.dismiss(); },
      launcher:() => resolveTriggers(sessionId)?.launcher,
      toggleCommandMenu() {
        const controller = resolveTriggers(sessionId);
        const value = readDraft();
        if (controller === undefined || value === undefined) return;
        resolvePopup(sessionId)?.dismiss();
        const text = value.text;
        const start = editor !== undefined && editor.value === text ? editor.selectionStart ?? text.length : text.length;
        const end = editor !== undefined && editor.value === text ? editor.selectionEnd ?? text.length : text.length;
        controller.toggleSource('command', {trigger:'/', query:'', quoted:false,
          position:text.slice(0, start).trim() === '' ? 'leading' : 'inline', span:{start, end, draftRev:draftRevOf(text)}});
      },
    },
    /** Session snapshot source (SessionSnapshot subset the conversation surfaces read). */
    session: {
      sessionId,
      getSnapshot: snapshot.getSnapshot,
      subscribe: snapshot.subscribe,
      projections: {faceOf: key => self.projection(key)},
    },
    input: inputSource,
    /**
     * The Session's input facade (contract/input.ts SessionInput subset) the `conversation` service resolves through
     * `input.for(scope)`: the input state, the draft actions and focus.
     */
    inputFacade: inputActions === undefined ? undefined : {
      ...inputActions,
      state:{getSnapshot:() => inputSource.subscribe === undefined ? undefined : (inputListeners.size > 0 ? input : inputValue()),
        subscribe:listener => inputSource.subscribe(listener)},
      focus:focusEditor,
      notify:(level, text) => self.notify(level, text),
    },
    get loadImage() { return loadImage; },
    /**
     * Projection sources: the inbox and model selection this object keeps; any other key (such as 'plan') is the
     * bound Session controller's Host-computed projection (ISession.projections.faceOf), absent without one.
     */
    projection(key) {
      if (key === 'inbox') return inbox;
      if (key === 'modelSelection') return modelSelection;
      return controller?.projections?.faceOf?.(key) ?? ABSENT;
    },
    setRunning(value) {
      running.set(value);
      refreshSnapshot();
    },
    /**
     * Publish the Session's Inbox: the next-turn queue the dock shows, and the next-step target a steer lands in.
     * @param rows - next-turn Inbox messages.
     * @param steps - next-step Inbox messages (empty when the source reports none).
     */
    setQueue(rows, steps) {
      const next = rows ?? EMPTY;
      const step = steps ?? EMPTY;
      queue.set(next);
      inbox.set({'next-turn':next, 'next-step':step});
      // Both targets prove acceptance (session.ts:978-989 observeSubmissionInbox reads next-turn and next-step).
      const ids = new Set([...next, ...step].flatMap(({source}) => source?.kind === 'user' && typeof source.rpcId === 'string' ? [source.rpcId] : []));
      // A queue row carrying a submission's request id proves the Host accepted it (session.ts:328-334 acceptPrompt,
      // observeSubmissionInbox), whatever its prompt receipt later says.
      for (const id of ids) draft?.observeAcceptance?.(id);
      // Queued echoes retire on queue observation (session.ts:953); Chat echoes wait for their durable message.
      retire(ids, 'queued');
    },
    /**
     * Retire the echoes of submissions the transcript read as durable messages.
     * @param rpcIds - request ids of durable user messages.
     */
    retireSubmissions(rpcIds) { retire(rpcIds instanceof Set ? rpcIds : new Set(rpcIds)); },
    setModel(value) {
      model.set(value);
      modelSelection.set(value === undefined ? undefined : {next:value});
    },
    setLoadImage(load) { loadImage = load; },
    /** Remote queue operation with the original's throw-on-failure contract. */
    async updateQueue(itemId, action) {
      const result = await session?.().updateQueue({sessionId, itemId, action});
      if (result === undefined) throw new Error('queue: session service unavailable');
      if (!result.ok) throw result.error;
    },
    /** Surface a composer notice (input/facade.ts:682 notify): errors show as the composer's Toast. */
    notify(level, text) { notice.set({level, text, seq:++noticeSeq}); },
    /** Whether the draft holds browser-owned attachments a reload cannot restore (hub.ts draftNeedsHold). */
    holdsAttachments() {
      return (readDraft()?.attachments.length ?? 0) > 0 && !(controller?.getSnapshot?.()?.removed ?? false);
    },
    /**
     * The empty-draft accelerated-Enter gesture (input/hub.ts:388-400 steerQueue): steer every still-pending queued
     * message into the running Turn in order. A steer the Host can no longer apply (steer unavailable, item gone)
     * ends quietly; any other failure ends with the 'queue.steerFailed' error notice.
     */
    async steerQueue() {
      const queued = inbox.value?.['next-turn'] ?? [];
      for (const item of queued) {
        let result;
        try { result = await session?.().updateQueue({sessionId, itemId:item.id, action:{kind:'steer'}}); }
        catch (error) { result = {ok:false, error:{code:error?.code, message:String(error?.message ?? error)}}; }
        if (result === undefined) return;
        if (result.ok) continue;
        if (result.error?.code === 'session/steer-unavailable' || result.error?.code === 'session/queue-item-not-found') return;
        self.notify('error', conversationText(composer?.language, 'queue.steerFailed'));
        return;
      }
    },
    viewSelection,
    /** `inspectCall` / `inspectRequest` sources: the transcript's callbacks while it has an inspection target. */
    inspectCall:{getSnapshot:() => inspection.value.call, subscribe:inspection.subscribe},
    inspectRequest:{getSnapshot:() => inspection.value.request, subscribe:inspection.subscribe},
    /**
     * Select a Session view without focus (the header tab, apply.ts:470-473 setView). A transcript tab is selected
     * inside the transcript, whose Chat view stays selected.
     * @param viewId - view id.
     * @param tabs - the registered `conversation.view` tabs ({id, label}).
     */
    setView(viewId, tabs = [], hidden = () => false) {
      if (hidden(viewId)) return;
      if (selectTranscriptView?.(viewId) === true) {
        viewSelection.set({...viewSelection.value, view:'chat'});
        return;
      }
      if (tabs.some(tab => tab.id === viewId)) viewSelection.set({...viewSelection.value, view:viewId});
    },
    /**
     * Open a view with a focus request (`conversation.session` openView, apply.ts:405-411; stores.ts:29-32): an
     * unregistered View, or one whose definition (registerViewDefinition) does not accept the focus kind, is ignored.
     * The transcript's tabs take their focus themselves (its trajectory accepts 'tool-call' and 'request'); another View
     * gets {view, focus} as its pending request.
     * @param viewId - view id.
     * @param focus - {kind, ...payload}.
     * @param tabs - the registered `conversation.view` tabs ({id, label}).
     * @param hidden - whether a View id is withheld (developer tools off hides 'trajectory').
     */
    openView(viewId, focus, tabs = [], hidden = () => false) {
      if (typeof focus !== 'object' || focus === null || typeof focus.kind !== 'string') return;
      // The View must be offered (the developer-tools filter hides 'trajectory', apply.ts:209-252) and its registered
      // definition must accept the focus kind (apply.ts:405-411) before any tab, the transcript's included, takes it.
      if (hidden(viewId)) return;
      const definition = viewDefinitions.value.find(candidate => candidate.target === viewId);
      if (definition?.accepts?.includes(focus.kind) !== true) return;
      const claimed = selectTranscriptView?.(viewId, focus);
      if (claimed === null) return;
      if (claimed === true) {
        viewSelection.set({view:'chat', viewRequest:null});
        return;
      }
      if (!tabs.some(candidate => candidate.id === viewId)) return;
      viewSelection.set({view:viewId, viewRequest:{view:viewId, focus}});
    },
    completeViewRequest() {
      const current = viewSelection.value;
      if (current.viewRequest !== null) viewSelection.set({...current, viewRequest:null});
    },
    /**
     * The transcript's tab selector and inspection callbacks.
     * @param select - (viewId, focus?) => true when the transcript took the view id (and the focus it accepts), null
     *   when it owns the view but ignores the focus, false when the view is not its own.
     * @param inspect - {call, request}: the transcript's inspection callbacks, undefined without a target.
     * @returns the release.
     */
    setViewSelector(select, inspect = {}) {
      selectTranscriptView = select;
      inspection.set({call:inspect.call, request:inspect.request});
      return () => {
        if (selectTranscriptView !== select) return;
        selectTranscriptView = undefined;
        inspection.set({call:undefined, request:undefined});
      };
    },
    publish() {
      const replaced = live.get(sessionId) !== self;
      live.set(sessionId, self);
      if (replaced) announcePublication(sessionId);
      listenForUnload();
      // A reload discarded the browser-owned attachments; say so instead of dropping them silently (hub.ts:236-237).
      if (!unloadChecked) {
        unloadChecked = true;
        if (takeUnloadMark(sessionId)) self.notify('error', conversationText(composer?.language, 'attachments.unavailable'));
      }
      // The draft's submissions and the controller's facts feed the snapshot while the object is published.
      // A submission freezes the input: the command popup closes and the trigger tracks the frozen tier (facade.ts:498-
      // 501), so an open menu closes with it.
      const stopDraft = draft?.subscribe(value => {
        trackSubmission(value);
        const sending = value?.sending === true;
        if (sending && !wasSending) { resolvePopup(sessionId)?.dismiss(); self.triggers.track(); }
        wasSending = sending;
      });
      const stopController = controller?.subscribe(refreshSnapshot);
      refreshSnapshot();
      return () => {
        stopDraft?.();
        stopController?.();
        if (live.get(sessionId) === self) {
          live.delete(sessionId);
          announcePublication(sessionId);
        }
      };
    },
  };
  return self;
}

