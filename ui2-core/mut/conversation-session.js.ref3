// One opened Session's conversation state, shared by the transcript (which follows the Host output and writes
// running / queue / model / the history image loader here), the queue dock and the composer (which read it). It is
// the product's stand-in for the per-Session faces the original reaches through the Session scope: the Session
// snapshot (`useSession`), the `inbox` / `modelSelection` projections (`useProjection`), the input machine state
// (`useInput`) and its `inputActions` (ui-conversation input/hub.ts), and the Conversation service's queue and image
// operations (queue/QueueDock.tsx:403-412). Values are plain observables ({getSnapshot, subscribe}) so the slot
// renderer can bind them as standard hooks and Svelte can read them through sidebar-snapshot.js.
import {get} from 'svelte/store';
import {draftsHoldingAttachments} from './draft-pool.js';
import {SessionInputShell} from './input/facade.js';
import {createComposerFileIntake} from './input/file-intake.js';
import {reportMessageSubmission} from '../client-modules/packages/client/ui-conversation/src/client/input/submission-analytics.js';
import {readConversationDraft} from '../client-modules/packages/client/ui-conversation/src/client/stores.js';
import {formatFileMention} from '../client-modules/packages/context/file-reference/src/grammar.js';
import {workspaceTitleOf} from '../ported/packages/util/workspace-path/src/index.ts';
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
let resolveScope = ABSENT_RESOLVER;
let resolveBlock = ABSENT_RESOLVER;
let resolveAnalytics = ABSENT_RESOLVER;
let resolveHold = ABSENT_RESOLVER;
/**
 * Install the Session-id resolvers of the input-trigger controller and the command popup.
 * @param resolvers - {controller(sessionId), popup(sessionId)}.
 * @returns the disposer.
 */
export function setInputTriggerResolvers({controller, popup = ABSENT_RESOLVER, scope = ABSENT_RESOLVER, block = ABSENT_RESOLVER,
  analytics = ABSENT_RESOLVER, hold = ABSENT_RESOLVER}) {
  resolveTriggers = controller;
  resolvePopup = popup;
  resolveScope = scope;
  resolveBlock = block;
  resolveAnalytics = analytics;
  resolveHold = hold;
  return () => {
    if (resolveTriggers !== controller) return;
    resolveTriggers = ABSENT_RESOLVER;
    resolvePopup = ABSENT_RESOLVER;
    resolveScope = ABSENT_RESOLVER;
    resolveBlock = ABSENT_RESOLVER;
    resolveAnalytics = ABSENT_RESOLVER;
    resolveHold = ABSENT_RESOLVER;
  };
}

// The document paste router shared by every composer (apply.ts:476 createComposerFileIntake).
let fileIntake;
/** The composers' shared file-paste router (input/file-intake.ts). */
export function composerFileIntake() {
  return fileIntake ??= createComposerFileIntake();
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

// The Session input shell of each Session draft (input/hub.ts shellFor; input/facade.ts SessionInputShell): the
// Lexical editor and the submit machine, shared by every object published over the draft (a remounted composer finds
// the same editor). Its deps resolve through the draft's current host (the published object for the Session), so a
// replacement surface takes over the Session facts, the queue steer and the notices.
const draftInputs = new WeakMap();
const CONVERSATION_STORE_KEY = 'dsh.conversation';
// The conversation store's persisted draft field (stores.ts createConversationStore persist 'dsh.conversation'),
// written as the store does: {draft, view, viewRequest} under the Session's key.
function writeConversationDraft(sessionId, value) {
  if (typeof localStorage === 'undefined') return;
  try {
    const key = `${CONVERSATION_STORE_KEY}.${sessionId}`;
    let stored = {};
    try { stored = JSON.parse(localStorage.getItem(key) ?? '{}') ?? {}; } catch { stored = {}; }
    if (typeof stored !== 'object' || stored === null) stored = {};
    localStorage.setItem(key, JSON.stringify({view:null, viewRequest:null, ...stored, draft:value}));
  } catch (error) {
    console.error('conversation draft could not be saved', error);
  }
}
// Per draft: the Inbox projection the shell overlays as its queue, and a generation that counts shell replacements.
const draftSlots = new WeakMap();
function slotOf(draft) {
  let slot = draftSlots.get(draft);
  if (slot === undefined) draftSlots.set(draft, slot = {inbox:new Observable(undefined), generation:new Observable(0)});
  return slot;
}
function inputOfDraft(draft, sessionId) {
  let entry = draftInputs.get(draft);
  if (entry !== undefined) return entry;
  const host = {shared:undefined};
  const slot = slotOf(draft);
  const inbox = slot.inbox;
  const text = key => conversationText(host.shared?.composer?.language, key);
  const shell = new SessionInputShell({
    get actx() { return resolveScope(sessionId); },
    // hub.ts:157-177: the Session facts one ordinary message attempt reports, read before reference serialization.
    submissionState:() => host.shared?.submissionState(),
    messageSubmitted:submission => {
      const root = resolveAnalytics();
      if (root !== undefined) reportMessageSubmission(root, submission);
    },
    inputTriggers:() => resolveTriggers(sessionId),
    popup:() => resolvePopup(sessionId),
    inbox,
    get events() { return host.shared?.events; },
    steerQueue:() => { void host.shared?.steerQueue(); },
    // The plain-message sink (hub.ts sink → service.ts sendSession): the draft pool's transport sends the prompt with
    // the attachments captured at Enter; a refusal (an attachment gone, an upload unfinished) is a failure notice, a
    // Host failure the pool already reports as the prompt-failure Toast.
    defaultSink:async (prompt, attachmentIds, mode, signal, accept) => {
      const sent = shell.snapshot.draft;
      const outcome = await draft.send(mode, prompt, attachmentIds, signal);
      if (outcome.accepted) {
        // The Host took the message after this shell was released (its binding ended mid-flight): no shell commits
        // it, so the sent text leaves the saved draft and any newer editor still showing it.
        if (signal.aborted) clearAcceptedDraft(draft, sessionId, sent);
        accept();
        return {kind:'success'};
      }
      if (outcome.message !== undefined) throw new Error(outcome.message);
      return {kind:'error'};
    },
    session:() => host.shared?.sessionFacts() ?? {removed:false, subagent:null},
    // The `conversation` service's composer-block registry (hub.ts deps.composerBlock), else the host's own.
    composerBlock:() => resolveBlock(sessionId) ?? host.shared?.composerBlockNow(),
    quoteRemoveLabel:() => text('quote.remove'),
    commandAttachments:{
      serialize:ids => draft.serializeAttachments(ids),
      release:ids => { draft.releaseAttachments(ids); },
      unsupportedNotice:token => text('command.attachmentsUnsupported').replaceAll('{command}', token.trim().replace(/^\//u, '')),
    },
  });
  // The Session's saved draft (hub.ts:235) and its persistence mirror (apply.ts:440 bindDraftPersistence). Text the
  // pool already holds (written before any shell existed) is the draft when nothing was saved.
  const saved = readConversationDraft(sessionId);
  const pooled = get(draft).text;
  shell.setDraft(saved.text === '' && (saved.references?.length ?? 0) === 0 && pooled !== '' ? pooled : saved);
  const stopPersist = shell.bindDraftPersistence(value => writeConversationDraft(sessionId, value));
  // The pool holds the draft's attachment files (the original's ConversationController draft attachments); the shell
  // holds their ids in its document state. Each change to the pool's list reaches the shell: new ids are added (a new
  // shell adopts the ones already held), ids the pool dropped are removed.
  // The comparison is against the shell's own ids, so a change the shell refused (a frozen phase) is applied on a
  // later change instead of being forgotten.
  const syncAttachments = () => {
    // An intake in progress hands its new ids to the shell itself, together with its chips (apply.ts:537-543).
    if (entry?.intake) return;
    const ids = get(draft).attachments.map(item => item.id);
    const held = shell.snapshot.attachmentIds;
    const added = ids.filter(id => !held.includes(id));
    const gone = held.filter(id => !ids.includes(id));
    for (const id of gone) shell.removeAttachment(id);
    if (added.length > 0) shell.addAttachments(added);
  };
  syncAttachments();
  const stopAttachments = draft.subscribe(syncAttachments);
  // The pool's text mirrors the editor's document; programmatic pool writes go into the editor.
  // A plain text store (a host's own draft store) mirrors through its update.
  const mirror = draft.mirrorText?.bind(draft)
    ?? (typeof draft.update === 'function' ? text => draft.update(value => value.text === text ? value : {...value, text}) : () => {});
  const stopMirror = shell.state.subscribe(() => mirror(shell.snapshot.draft));
  mirror(shell.snapshot.draft);
  const stopWriter = draft.bindEditor?.({
    write:value => { shell.setDraft(value); return true; },
    frozen:() => frozenPhase(shell.snapshot.phase),
  });
  // hub.ts:241-263 holdDraft: while the draft holds attachments and its Session is not removed, a 'draft' reference
  // without the event connection keeps the Session, so leaving its views keeps the binding, this shell and an
  // in-flight send with its files.
  let held;
  let stopHeldSession = () => {};
  const releaseHold = () => {
    const reference = held?.reference;
    stopHeldSession();
    stopHeldSession = () => {};
    held = undefined;
    reference?.release?.();
  };
  const syncHold = () => {
    const needed = shell.snapshot.attachmentIds.length > 0 && !(held?.session.getSnapshot?.()?.removed ?? false);
    if (needed === (held !== undefined)) return;
    if (!needed) { releaseHold(); return; }
    const target = resolveHold(sessionId);
    if (target === undefined || target.session.getSnapshot?.()?.removed) return;
    held = {session:target.session, reference:target.retain()};
    stopHeldSession = target.session.subscribe?.(syncHold) ?? (() => {});
  };
  const stopHold = shell.state.subscribe(syncHold);
  syncHold();
  let stopDisposal = () => {};
  let disposed = false;
  entry = {shell, host, inbox, dispose() {
    if (disposed) return [];
    disposed = true;
    stopMirror();
    stopAttachments();
    stopPersist();
    stopWriter?.();
    stopDisposal();
    stopHold();
    releaseHold();
    if (draftInputs.get(draft) === entry) draftInputs.delete(draft);
    const retained = shell.dispose();
    // A surface still showing the draft moves to the replacement shell (a new one over the saved draft).
    slot.generation.set(slot.generation.value + 1);
    return retained;
  }};
  draftInputs.set(draft, entry);
  stopDisposal = draft.onDispose?.(() => { entry.dispose(); }) ?? (() => {});
  slot.generation.set(slot.generation.value + 1);
  return entry;
}
// The saved draft and a newer editor still holding text the Host accepted after its shell was released lose it.
function clearAcceptedDraft(draft, sessionId, sent) {
  const saved = readConversationDraft(sessionId);
  if (saved.text === sent) writeConversationDraft(sessionId, {text:'', references:[]});
  const current = draftInputs.get(draft);
  if (current !== undefined && current.shell.snapshot.draft === sent) current.shell.setDraft('');
}
/**
 * The Session input shell of a draft (one per draft store, created on first use).
 * @param draft - the Session's draft store.
 * @param sessionId - Session id.
 * @returns the SessionInputShell.
 */
export function inputShellOf(draft, sessionId) {
  return inputOfDraft(draft, sessionId).shell;
}
// service.ts IMAGE_MEDIA_TYPES: the image types a draft carries as an image.
const IMAGE_MEDIA_TYPES = ['image/png', 'image/jpeg', 'image/webp', 'image/gif'];
const frozenPhase = phase => phase === 'adjudicating' || phase === 'submitting' || phase === 'sending';

/**
 * End a Session binding's input transaction (hub.ts:219-226): the draft's shell is disposed, which releases its
 * outstanding attempt (adjudication, command or send) so it never reaches the Host. The next surface over the draft
 * starts a new shell from the saved draft, as a new binding does.
 * @param draft - the Session's draft store.
 */
export function releaseDraftInput(draft) {
  if (draft === undefined) return;
  draftInputs.get(draft)?.dispose();
}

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
  const inbox = draft === undefined ? new Observable(undefined) : slotOf(draft).inbox;
  const modelSelection = new Observable(undefined);
  // View selection (stores.ts:21-33 `view` / `viewRequest`, DefaultConversationViews.tsx:20-41): the selected view id
  // and the pending focus request {view, focus}. The transcript registers its own tab selector and inspection
  // callbacks (its trajectory tab is the product's inspection target).
  const viewSelection = new Observable({view:null, viewRequest:null});
  const inspection = new Observable({call:undefined, request:undefined});
  let selectTranscriptView;
  let loadImage;
  let noticeSeq = 0;
  let unloadChecked = false;
  const readDraft = () => draft === undefined ? undefined : get(draft);
  // The Session's input shell (input/facade.ts SessionInputShell, one per draft): resolved on each use, so a shell
  // disposed with its binding is replaced by a fresh one over the saved draft; this object becomes its host.
  const inputEntry = () => {
    if (draft === undefined) return undefined;
    const entry = inputOfDraft(draft, sessionId);
    if (entry.host.shared === undefined || live.get(sessionId) === self || entry.host.shared.retired?.()) entry.host.shared = self;
    return entry;
  };
  const keyboardNow = () => inputEntry()?.shell;
  // The shell's input state (InputState) as a stable observable that follows shell replacement.
  const inputSource = draft === undefined ? ABSENT : {
    getSnapshot:() => keyboardNow().snapshot,
    subscribe(listener) {
      let shell = keyboardNow();
      let stop = shell.state.subscribe(listener);
      const stopGeneration = slotOf(draft).generation.subscribe(() => {
        const next = keyboardNow();
        if (next === shell) return;
        stop();
        shell = next;
        stop = shell.state.subscribe(listener);
        listener();
      });
      return () => { stop(); stopGeneration(); };
    },
  };
  // The shell's notices (InputBar.tsx notice / Toast) join this object's own (queue steer failures, unload loss).
  let shellNotice = null;
  const followShellNotices = () => {
    if (draft === undefined) return () => {};
    let stop = () => {};
    const follow = () => {
      stop();
      const shell = keyboardNow();
      stop = shell.notices.subscribe(() => {
        const value = shell.notices.getSnapshot();
        if (value === null || value === shellNotice) return;
        shellNotice = value;
        notice.set({level:value.level, text:value.text, seq:++noticeSeq});
      });
    };
    follow();
    const stopGeneration = slotOf(draft).generation.subscribe(follow);
    return () => { stop(); stopGeneration(); };
  };
  const inputActions = draft === undefined ? undefined : {
    insertQuote:(text, summary) => keyboardNow().actions.insertQuote(text, summary),
    captureInsertion:() => keyboardNow().actions.captureInsertion(),
    insertText:(text, span) => keyboardNow().actions.insertText(text, span),
    setDraft:text => keyboardNow().actions.setDraft(text),
    persistDraft:() => keyboardNow().actions.persistDraft(),
    addAttachments:ids => keyboardNow().actions.addAttachments(ids),
    removeAttachment:id => { if (keyboardNow().removeAttachment(id)) draft.remove(id); },
    pruneAttachments:ids => {
      const keep = new Set(ids);
      keyboardNow().actions.pruneAttachments(ids);
      for (const item of get(draft).attachments) if (!keep.has(item.id)) draft.remove(item.id);
    },
    submit:() => { keyboardNow().actions.submit(); },
  };

  const self = {
    sessionId, draft, running, queue, model, notice, inputActions, composer, transcript,
    /** The Session's input shell: the composer's editor, keymap face and submission (apply.ts:504 `keyboard`). */
    get keyboard() { return keyboardNow(); },
    /** The current shell as an observable: a surface follows a replacement (a released binding's shell). */
    keyboardSource:draft === undefined ? ABSENT : {
      getSnapshot:() => keyboardNow(),
      subscribe:listener => slotOf(draft).generation.subscribe(listener),
    },
    /** The submission analytics state of one ordinary message (hub.ts:157-177 submissionState). */
    submissionState() {
      const state = snapshotNow();
      // hub.ts:157-175 reads the Session's own facts: whether it is still blank (no prompt accepted yet) and the Host's
      // modelSelection projection; a pick made here and not yet reflected by the Host is the next model.
      const facts = controller?.getSnapshot?.();
      const blank = facts?.blank ?? state.blank;
      const local = modelSelection.getSnapshot();
      const host = controller?.projections?.faceOf?.('modelSelection')?.getSnapshot?.();
      const plan = self.projection('plan').getSnapshot();
      const goal = self.projection('goal').getSnapshot();
      const agentPreset = self.projection('agentPreset').getSnapshot();
      const selection = local?.next ?? host?.next ?? host?.lastUsed ?? local?.lastUsed;
      return Object.freeze({
        ...blank ? {} : {sessionId:state.sessionId},
        ...selection == null ? {} : {model:Object.freeze({provider:selection.provider, name:selection.model,
          ...selection.reasoningEffort === undefined ? {} : {effort:selection.reasoningEffort}})},
        runMode:plan?.active ? 'plan' : goal?.goal?.phase === 'active' ? 'goal' : 'default',
        running:state.running,
        newSession:blank,
        ...typeof agentPreset === 'string' ? {agentPreset} : {},
      });
    },
    /** Session facts the shell's insertion gates read (removed, subagent). */
    sessionFacts:() => {
      const facts = controller?.getSnapshot?.();
      return {removed:facts?.removed ?? false, subagent:facts?.subagent ?? null};
    },
    composerBlockNow:() => composerBlock?.(),
    /** The bound Session's event window (prompt recall), absent without a controller. */
    get events() { return controller?.eventSource; },
    retired:() => live.get(sessionId) !== self,
    /**
     * Take dropped, pasted or picked files (apply.ts:510-550 addFiles): on the desktop a file or folder with a host path
     * becomes a reference chip (an absolute mention); images and path-less files become draft attachments.
     * @returns null, or the refusal text.
     */
    addFiles(files, directories = new Set()) {
      const shell = keyboardNow();
      const words = key => conversationText(composer?.language, key);
      if (draft === undefined || shell === undefined) return words('file.sessionUnavailable');
      if (frozenPhase(shell.snapshot.phase)) return words('attachment.dropBlocked');
      const bridge = globalThis.__DSH_HOST_PATHS__;
      const uploads = [];
      const references = [];
      for (const file of files) {
        const directory = directories.has(file);
        if (bridge === undefined && directory) return words('attachment.directoryDesktopOnly');
        const path = bridge?.pathFor(file) ?? '';
        if (directory && path === '') return words('attachment.pathUnavailable');
        if (path === '' || (!directory && IMAGE_MEDIA_TYPES.includes(file.type))) {
          uploads.push(file);
          continue;
        }
        // The dropped path stays absolute, so the sent text names the same file after the Session's directory moves.
        const mention = formatFileMention({path:directory ? `${path}/` : path, kind:'file'}, false);
        if (mention === undefined) return words('attachment.pathUnsupported');
        const label = workspaceTitleOf(path) || file.name;
        references.push({source:'reference', ref:mention, label:directory ? `${label}/` : label,
          appearance:directory ? 'folder' : 'file', clipboardText:mention});
      }
      // apply.ts:537-543: the drafts and the chips enter the shell in one addFiles; a refusal releases those drafts.
      // The pool's sync stays out until the shell has answered: the chip insertion publishes before the shell records
      // the ids, and a sync in between would add them twice.
      const entry = inputEntry();
      entry.intake = true;
      try {
        const ids = uploads.length > 0 ? draft.add(uploads) ?? [] : [];
        if (uploads.length > 0 && ids.length === 0) return words('attachment.dropBlocked');
        if (!shell.addFiles(references, ids)) {
          for (const id of ids) draft.remove(id);
          return words('attachment.dropBlocked');
        }
        return null;
      } finally {
        entry.intake = false;
      }
    },
    canPickFiles:() => keyboardNow()?.canPickFiles() ?? false,
    pickFiles() { keyboardNow()?.pickFiles(); },
    /** The input-trigger launcher store (apply.ts:579 menuLauncher), absent without a controller. */
    launcher:() => resolveTriggers(sessionId)?.launcher,
    /** Open the command source over the caret (apply.ts:558-568 toggleCommandMenu). */
    toggleCommandMenu(selection) {
      const controller = resolveTriggers(sessionId);
      const shell = keyboardNow();
      if (controller === undefined || shell === undefined) return;
      shell.dismissPopup();
      const snapshot = shell.snapshot;
      controller.toggleSource('command', {trigger:'/', query:'', quoted:false,
        position:snapshot.draft.slice(0, selection.start).trim() === '' ? 'leading' : 'inline',
        span:{...selection, draftRev:snapshot.draftRev}});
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
    /**
     * The Session's input facade (contract/input.ts SessionInput) the `conversation` service resolves through
     * `input.for(scope)`: the shell's state and actions, focus, notices and the reference verbs.
     */
    inputFacade: inputActions === undefined ? undefined : {
      ...inputActions,
      state:{getSnapshot:() => inputSource.getSnapshot(), subscribe:listener => inputSource.subscribe(listener)},
      focus:() => keyboardNow().focus(),
      notify:(level, text) => keyboardNow().notify(level, text),
      canInsertReferences:() => keyboardNow().canInsertReferences(),
      addReferences:references => keyboardNow().addReferences(references),
      requestDraftInitialization:options => keyboardNow().requestDraftInitialization(options),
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
      const stopDraft = draft?.subscribe(value => { trackSubmission(value); });
      const stopNotices = followShellNotices();
      const stopController = controller?.subscribe(refreshSnapshot);
      refreshSnapshot();
      return () => {
        stopDraft?.();
        stopNotices();
        stopController?.();
        if (live.get(sessionId) === self) {
          live.delete(sessionId);
          announcePublication(sessionId);
        }
      };
    },
  };
  // The shell exists from the start, so every write to the draft goes through its editor.
  inputEntry();
  return self;
}

