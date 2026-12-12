// One opened Session's conversation state, shared by the transcript (which follows the Host output and writes
// running / queue / model / the history image loader here), the queue dock and the composer (which read it). It is
// the product's stand-in for the per-Session faces the original reaches through the Session scope: the Session
// snapshot (`useSession`), the `inbox` / `modelSelection` projections (`useProjection`), the input machine state
// (`useInput`) and its `inputActions` (ui-conversation input/hub.ts), and the Conversation service's queue and image
// operations (queue/QueueDock.tsx:403-412). Values are plain observables ({getSnapshot, subscribe}) so the slot
// renderer can bind them as standard hooks and Svelte can read them through sidebar-snapshot.js.
import {get} from 'svelte/store';
import {draftsHoldingAttachments} from './draft-pool.js';
import {scanTextRefs} from './decorations.js';
import {SubmitMachine} from '../client-modules/packages/client/ui-conversation/src/client/input/machine.js';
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
let resolveScope = ABSENT_RESOLVER;
/**
 * Install the Session-id resolvers of the input-trigger controller and the command popup.
 * @param resolvers - {controller(sessionId), popup(sessionId)}.
 * @returns the disposer.
 */
export function setInputTriggerResolvers({controller, popup = ABSENT_RESOLVER, scope = ABSENT_RESOLVER}) {
  resolveTriggers = controller;
  resolvePopup = popup;
  resolveScope = scope;
  return () => {
    if (resolveTriggers !== controller) return;
    resolveTriggers = ABSENT_RESOLVER;
    resolvePopup = ABSENT_RESOLVER;
    resolveScope = ABSENT_RESOLVER;
  };
}

/** The input phase of a draft value (contract/input.ts InputState.phase). */
export const inputPhaseOf = value => value.sending ? 'sending' : value.commandPhase ?? (value.claim ? 'claimed' : 'plain');
// The text the trigger detection reads (projection.ts detectText): a chip stands for one object character, so the
// claimed token and each reference occurrence are masked with U+FFFC (one per character, keeping textarea offsets).
const OBJECT = '\uFFFC';
function detectTextOf(value) {
  const chars = [...value.text];
  if (chars.length !== value.text.length) return maskByCodeUnits(value);
  const mask = (start, end) => { for (let index = start; index < end && index < chars.length; index++) chars[index] = OBJECT; };
  if (value.claim) mask(0, value.claim.token.trimEnd().length);
  for (const occurrence of value.occurrences ?? []) mask(occurrence.offset, occurrence.offset + occurrence.length);
  return chars.join('');
}
function maskByCodeUnits(value) {
  let text = value.text;
  const mask = (start, end) => { text = text.slice(0, start) + OBJECT.repeat(Math.max(0, end - start)) + text.slice(end); };
  if (value.claim) mask(0, value.claim.token.trimEnd().length);
  for (const occurrence of value.occurrences ?? []) mask(occurrence.offset, occurrence.offset + occurrence.length);
  return text;
}
// Reference occurrences (contract/draft-editor.ts Occurrence): a stable id, the owner routing, the textarea range
// [offset, offset + length) and the clipboard text that range must still hold for the occurrence to stand.
let occurrenceSeq = 0;
export const occurrenceOf = (reference, offset, text) => ({occurrenceId:++occurrenceSeq, source:reference.source, ref:reference.ref,
  offset, length:text.length, label:reference.label ?? text, ...(reference.appearance === undefined ? {} : {appearance:reference.appearance}),
  clipboardText:text});
export const intactOccurrence = (text, item) => text.slice(item.offset, item.offset + item.length) === item.clipboardText;
const claimFace = claim => ({name:claim.name, token:claim.token, ...(claim.hint !== undefined ? {hint:claim.hint} : {}),
  ...(claim.attachments === true ? {attachments:true} : {})});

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

// The submit machine of each Session draft (input/machine.ts), shared by every object published over it.
const draftMachines = new WeakMap();
const machineOf = draft => {
  let machine = draftMachines.get(draft);
  if (machine === undefined) {
    draftMachines.set(draft, machine = new SubmitMachine());
    // The draft goes with its Session: the outstanding attempt is released (facade.ts:705-710 dispose → release).
    draft.onDispose?.(() => { machine.dispatch({type:'release'}); });
  }
  return machine;
};

/**
 * End a Session binding's input transaction (hub.ts:219, facade.ts:705-710): the draft's machine releases its
 * outstanding attempt (adjudication, command or send serialization), which then never reaches the Host.
 * @param draft - the Session's draft store.
 */
export function releaseDraftInput(draft) {
  const machine = draft === undefined ? undefined : draftMachines.get(draft);
  if (machine === undefined) return;
  machine.dispatch({type:'release'});
  draft.setInput?.({commandPhase:null});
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
  // The revision advances with the text and with the references' identity (facade.ts:123): a span captured before a
  // reference was removed no longer applies.
  const draftRevOf = text => {
    const ids = (readDraft()?.occurrences ?? []).map(item => item.occurrenceId).join(',');
    const key = text + '\u0000' + ids;
    if (key !== revision.text) { revision.text = key; revision.rev++; }
    return revision.rev;
  };

  const readDraft = () => draft === undefined ? undefined : get(draft);
  const machine = draft === undefined ? undefined : machineOf(draft);
  const inflightClaim = value => value.claim ?? (value.commandPhase === 'submitting' ? machine?.submittingClaim : undefined);
  const inputValue = () => {
    const value = readDraft();
    if (value === undefined) return undefined;
    const draftRev = draftRevOf(value.text);
    return {draft:value.text, attachmentIds:value.attachments.map(item => item.id), draftRev,
      // The in-flight claim while a command executes (contract/input.ts:333), else the draft's leading command.
      phase:inputPhaseOf(value), ...(inflightClaim(value) ? {claim:claimFace(inflightClaim(value))} : {}),
      occurrences:value.occurrences?.length ? value.occurrences : EMPTY, queue:queue.value};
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
      && previous.queue === next.queue && previous.occurrences === next.occurrences && previous.claim?.name === next.claim?.name && previous.attachmentIds.length === next.attachmentIds.length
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
      // Quotes only in a plain draft (facade.ts:289): never into a claimed command's arguments, never while frozen.
      if (value === undefined || inputPhaseOf(value) !== 'plain' || typeof text !== 'string' || text.trim() === '') return false;
      if (!acceptsInsertion(snapshotNow(), composerBlock?.())) return false;
      const quote = formatQuoteText(text.replace(/\r\n?/gu, '\n')) + ' ';
      // The caret addresses the text the editor shows; a draft not yet rendered there inserts at its end.
      const at = editor !== undefined && editor.value === value.text ? editor.selectionEnd ?? value.text.length : value.text.length;
      draft.setText(value.text.slice(0, at) + quote + value.text.slice(at));
      focusEditor();
      return true;
    },
    // A plain-text replacement (facade.ts:272-281): no command chip and no references survive it, so the claim follows.
    setDraft(text) {
      const value = readDraft();
      if (value === undefined || !editablePhase(value)) return;
      setInput({text, claim:null, occurrences:[]});
      if (machine !== undefined) dispatchRun({type:'draft-changed', command:undefined});
    },
    /** Whether references may be inserted (facade.ts:420-422): not while frozen, and only where the Session accepts insertion. */
    canInsertReferences() {
      const value = readDraft();
      return value !== undefined && editablePhase(value) && acceptsInsertion(snapshotNow(), composerBlock?.());
    },
    /**
     * Insert references after the caret without replacing the selection (facade.ts:414-417, runtime.ts:353-365
     * insertFileReferences): each as its text followed by a space, after a separating space when the text before does
     * not end in whitespace; each stays an occurrence.
     */
    addReferences(references) {
      if (!inputActions.canInsertReferences()) return false;
      if (references.length === 0) return true;
      const value = readDraft();
      const at = editor !== undefined && editor.value === value.text ? editor.selectionEnd ?? value.text.length : value.text.length;
      const before = value.text.slice(0, at);
      let inserted = before !== '' && !/\s$/u.test(before) ? ' ' : '';
      const added = [];
      for (const reference of references) {
        const text = reference.clipboardText ?? reference.label ?? '';
        added.push(occurrenceOf(reference, at + inserted.length, text));
        inserted += text + ' ';
      }
      editInput(value, at, at, inserted, {occurrences:added});
      return true;
    },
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
      replaceDraft(value.text, 0, value.text.length, '');
      return true;
    },
    persistDraft() {},
    addAttachments: () => false,
    removeAttachment(id) { draft.remove(id); },
    pruneAttachments() {},
    submit() { void self.submitDraft('queue'); },
    /**
     * Claim the leading token for a command (facade.ts:602-625 beginCommand / applyClaim): only in the plain or claimed
     * phase, on an equal revision, with nothing but whitespace before the span. [0, span.end) becomes the command
     * token (the chip's text) followed by its separator unless the separator already follows; the draft enters
     * claimed.
     */
    triggerBeginCommand(claim, span) {
      const value = readDraft();
      if (value === undefined || !editablePhase(value) || span.draftRev !== draftRevOf(value.text)) return false;
      if (span.end > value.text.length || value.text.slice(0, span.start).trim() !== '') return false;
      const base = claim.token.trimEnd();
      const separator = claim.token.slice(base.length);
      const tail = value.text.slice(span.end, span.end + 1);
      const inserted = base + (separator === '' || tail === separator.charAt(0) ? '' : separator);
      editInput(value, 0, span.end, inserted, {claim});
      if (machine !== undefined) dispatchRun({type:'claim', claim});
      return true;
    },
    /**
     * Insert one reference (facade.ts:633-639 insertReference, runtime.ts:315-324): the span becomes the reference's
     * text (its clipboard form, the chip's text) and a separating space unless one follows; the occurrence is kept so
     * the prompt carries its model form.
     */
    triggerInsertReference(reference, span) {
      const value = readDraft();
      if (value === undefined || !editablePhase(value) || span.draftRev !== draftRevOf(value.text)) return false;
      if (span.start < 0 || span.start > span.end || span.end > value.text.length) return false;
      const text = reference.clipboardText ?? reference.label ?? '';
      const tail = value.text.slice(span.end, span.end + 1);
      const occurrence = occurrenceOf(reference, span.start, text);
      editInput(value, span.start, span.end, text + (tail === ' ' ? '' : ' '), {occurrence});
      return true;
    },
    /**
     * Delete the command token as one unit (the command chip is atomic: Backspace after it or Delete before it removes
     * it whole, and the claim follows the token, machine.ts followCommand). The caret sits where the token was.
     * @param caret - the collapsed caret; @param direction - 'backward' or 'forward'.
     * @returns whether the token was deleted.
     */
    deleteCommandToken(caret, direction) {
      const value = readDraft();
      if (value === undefined || !value.claim || inputPhaseOf(value) !== 'claimed') return false;
      const end = value.claim.token.trimEnd().length;
      if (direction === 'backward' ? caret < 1 || caret > end : caret >= end) return false;
      editInput(value, 0, end, '', {release:true});
      return true;
    },
  };

  let unloadChecked = false;
  // A draft without the input-machine fields (a plain text store) takes the text alone.
  const setInput = patch => {
    if (typeof draft.setInput === 'function') draft.setInput(patch);
    else if (patch.text !== undefined) draft.setText(patch.text, patch.region);
  };
  const editablePhase = value => { const phase = inputPhaseOf(value); return phase === 'plain' || phase === 'claimed'; };
  // The scoped slash/input-* verbs and the atomic token deletion: kept off the `conversation` input facade (they are
  // the hub's event listeners in the original, not SessionInput members).
  const SLASH_VERBS = ['triggerInsertText', 'triggerConsumeToken', 'triggerBeginCommand', 'triggerInsertReference', 'deleteCommandToken'];
  const slashActions = {};
  if (inputActions !== undefined) {
    for (const name of SLASH_VERBS) { slashActions[name] = inputActions[name]; delete inputActions[name]; }
  }
  // One input-machine edit: replace [start, end) with `inserted`; occurrences past the range move, those it touched
  // are gone, a new occurrence joins; a claim is set or released with it. The caret lands after the insertion.
  function editInput(value, start, end, inserted, {claim, occurrence, occurrences:added = [], release = false} = {}) {
    const text = value.text.slice(0, start) + inserted + value.text.slice(end);
    const delta = inserted.length - (end - start);
    const occurrences = [];
    for (const current of value.occurrences ?? []) {
      if (current.offset + current.length <= start) occurrences.push(current);
      else if (current.offset >= end) occurrences.push({...current, offset:current.offset + delta});
    }
    if (occurrence !== undefined) occurrences.push(occurrence);
    occurrences.push(...added);
    occurrences.sort((left, right) => left.offset - right.offset);
    const nextClaim = claim ?? (release || start < (value.claim?.token.trimEnd().length ?? 0) ? null : value.claim ?? null);
    setInput({text, claim:nextClaim, occurrences});
    const caret = start + inserted.length;
    if (editor !== undefined) {
      editor.value = text;
      editor.setSelectionRange?.(caret, caret);
    }
    self.triggers.track();
  }

  // ---- submission: the original's SubmitMachine (input/machine.ts, carried as client-modules machine.js), one per
  // Session draft, with the facade's effect executor (facade.ts:766-950: adjudicate, begin-submit, default-sink,
  // commit-draft, notice). Its phase and claim are published on the draft (claim, commandPhase) for every surface. ----
  const t = (key, values) => {
    let text = conversationText(composer?.language, key);
    for (const [name, value] of Object.entries(values ?? {})) text = text.replaceAll(`{${name}}`, String(value));
    return text;
  };
  const errorText = error => error instanceof Error ? error.message : String(error);
  const dead = attempt => attempt.signal.aborted;
  // The machine's state onto the draft: 'adjudicating' / 'submitting' freeze the editor; the claim follows it.
  // The machine's frozen phases onto the draft: 'adjudicating', 'submitting' and 'sending' (from Enter through
  // settlement, facade.ts:842) refuse edits and attachment changes. The draft's claim is only the command token the
  // text carries (the chip); a claim reached by Enter-time adjudication never becomes one.
  function publishMachine() {
    const {phase} = machine.state;
    const commandPhase = phase === 'adjudicating' || phase === 'submitting' || phase === 'sending' ? phase : null;
    const value = readDraft();
    if ((value.commandPhase ?? null) === commandPhase) return;
    setInput({commandPhase});
    self.triggers.track();
  }
  function dispatchRun(event) {
    const effects = machine.dispatch(event);
    for (const effect of effects) execute(effect);
    publishMachine();
  }
  function execute(effect) {
    switch (effect.type) {
      case 'notice': self.notify(effect.level, effect.text); return;
      case 'adjudicate': adjudicate(effect.attempt, effect.draft); return;
      case 'begin-submit': beginSubmit(effect.attempt, effect.claim, effect.args); return;
      case 'default-sink': sinkSerialized(effect.attempt, effect.mode); return;
      case 'commit-draft': commitDraft(effect.retainSuffixOf); return;
    }
  }
  // commit-draft: clear the committed content, keeping a pure suffix typed during the flight (facade.ts:802-812).
  function commitDraft(retainSuffixOf) {
    const current = readDraft();
    const keep = retainSuffixOf !== null && current.text !== retainSuffixOf && current.text.startsWith(retainSuffixOf)
      ? current.text.slice(retainSuffixOf.length) : '';
    if (current.text === keep && (current.occurrences ?? []).length === 0 && current.claim === null) return;
    // The sent content cannot come back through undo (facade.ts:813 clearHistory).
    setInput({text:keep, claim:null, occurrences:[], history:undefined});
    if (editor !== undefined && editor.value !== keep) editor.value = keep;
  }
  // The leading command the text still carries (projection.command): the published claim while its token opens the text.
  const leadingCommand = value => value.claim && value.text.startsWith(value.claim.token.trimEnd()) ? value.claim : undefined;
  /**
   * Submit the draft (facade.ts:469-506 submit → machine.ts onEnter): a claimed draft runs its claim with the text
   * after the token and sends no prompt; an unclaimed '/' line is adjudicated by the input triggers first (a claim
   * runs, a handled line is done, anything else is an ordinary message); every other draft is sent with its
   * references in their model form.
   * @param mode - the submit mode ('queue' / 'steer').
   * @param options - {allowEmpty}.
   */
  function submitDraft(mode = 'queue', {allowEmpty = false} = {}) {
    const value = readDraft();
    if (value === undefined || machine === undefined) return;
    if (value.sending) return;
    // Claimed pre-gate: a claim that does not accept attachments never submits with attachments present.
    if (machine.state.phase === 'claimed' && value.attachments.length > 0 && machine.state.claim?.attachments !== true) {
      self.notify('error', t('command.attachmentsUnsupported',
        {command:(machine.state.claim?.token ?? value.text).trim().replace(/^\//u, '')}));
      return;
    }
    const phase = machine.state.phase;
    if (phase !== 'plain' && phase !== 'claimed') return;
    resolvePopup(sessionId)?.dismiss();
    dispatchRun({type:'enter', ...(allowEmpty ? {allowEmpty:true} : {}), mode, draft:value.text,
      occurrences:value.occurrences ?? [], quotes:[], attachmentIds:value.attachments.map(item => item.id)});
  }
  // Enter adjudication: poll the input triggers; a failure is a notice with the draft retained (facade.ts:858-875).
  function adjudicate(attempt, line) {
    const controller = resolveTriggers(sessionId);
    if (controller === undefined) { dispatchRun({type:'adjudicated', attempt, outcome:undefined}); return; }
    controller.adjudicate(line.trim(), attempt.signal, {attachments:attempt.attachmentIds.length}).then(
      outcome => { if (!dead(attempt)) dispatchRun({type:'adjudicated', attempt, outcome}); },
      error => { if (!dead(attempt)) dispatchRun({type:'adjudication-failed', attempt, message:errorText(error)}); },
    );
  }
  // The submit transaction: claim.submit against the Session scope (facade.ts:905-950). An accepting claim receives
  // the attachments captured at Enter, serialized; they leave the draft only on a success outcome.
  function beginSubmit(attempt, claim, args) {
    machine.submittingClaim = claim;
    const attachmentIds = claim.attachments === true ? attempt.attachmentIds : [];
    Promise.resolve()
      .then(async () => {
        const attachments = attachmentIds.length > 0 ? await draft.serializeAttachments(attachmentIds) : [];
        // Serialization may outlive the attempt (Session teardown): a dead attempt never reaches the Host.
        if (dead(attempt)) return undefined;
        return claim.submit(args, resolveScope(sessionId), attachments);
      })
      .then(
        outcome => {
          if (outcome === undefined || dead(attempt)) return;
          if (outcome.kind === 'success' && attachmentIds.length > 0) draft.releaseAttachments(attachmentIds);
          dispatchRun({type:'submit-settled', attempt, ok:outcome.kind === 'success', command:leadingCommand(readDraft()), outcome,
            ...(outcome.kind === 'error' && outcome.text === undefined ? {message:'command failed'} : {})});
        },
        error => {
          if (dead(attempt)) return;
          dispatchRun({type:'submit-settled', attempt, ok:false, command:leadingCommand(readDraft()), message:errorText(error)});
        },
      );
  }
  // Prompt serialization before the sink (facade.ts:826-850): each intact occurrence becomes its owner's model form
  // through the input triggers; the draft pool then sends (and clears the draft once the Host accepts).
  function sinkSerialized(attempt, mode) {
    const occurrences = attempt.occurrences.filter(item => intactOccurrence(attempt.draftSnapshot, item));
    // The transport sends the text captured at Enter (facade.ts:791 attempt.draftSnapshot), never the live text, and
    // its own outcome settles this attempt (a failure it surfaced itself carries no second notice).
    const settle = async prompt => {
      if (dead(attempt)) return;
      let outcome;
      try { outcome = await draft.send(mode, prompt, attempt.attachmentIds, attempt.signal); } catch (error) { outcome = {accepted:false, message:errorText(error)}; }
      if (dead(attempt)) return;
      const ok = outcome?.accepted === true;
      dispatchRun({type:'sink-settled', attempt, ok, ...(ok ? {outcome:{kind:'success'}} : {}),
        ...(!ok && outcome?.message !== undefined ? {message:outcome.message} : {})});
    };
    if (occurrences.length === 0) { void settle(attempt.draftSnapshot); return; }
    const controller = resolveTriggers(sessionId);
    // A missing owner or a failed serialization settles the send as failed and keeps the draft (facade.ts:832-838).
    Promise.resolve().then(() => Promise.all(occurrences.map(item => {
      if (controller === undefined) throw new Error(`no serializer for reference source "${item.source}"`);
      return controller.serializeReference(item.source, item.ref, attempt.signal);
    }))).then(forms => {
      let prompt = attempt.draftSnapshot;
      for (let index = occurrences.length - 1; index >= 0; index--) {
        const item = occurrences[index];
        prompt = prompt.slice(0, item.offset) + forms[index] + prompt.slice(item.offset + item.length);
      }
      return settle(prompt);
    }, error => {
      if (!dead(attempt)) dispatchRun({type:'sink-settled', attempt, ok:false, message:errorText(error)});
    });
  }

  // Replace [start, end) of the draft and put the caret after the replacement, in the editor showing it.
  // Like the original editor's programmatic edits (runtime.ts replaceText), this applies in every phase: a command
  // consuming its token while its line is adjudicated clears it.
  function replaceDraft(text, start, end, replacement) {
    const next = text.slice(0, start) + replacement + text.slice(end);
    setInput({text:next, region:{start, end}});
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
  let restoring;
  let machineText;
  let machineClaim = null;
  let filePicker;
  const self = {
    sessionId, draft, running, queue, model, notice, inputActions, attachEditor, composer, transcript,
    /**
     * The composer's input-trigger face (input/facade.ts:245-262 onEditorUpdate track, :509-531 arbitrate / space,
     * hub.ts dismissPopup; apply.ts:558-568 toggleCommandMenu), inert while no controller answers for the Session.
     */
    submitDraft,
    slashActions,
    /**
     * Restore a command token as this Session's claim through its own command resolver (facade.ts:310-330
     * restoreCommand): only while the draft is unchanged since the request and still opens with the token.
     * @param token - the command spelling, e.g. '/deploy '.
     */
    async restoreCommand(token) {
      const controller = resolveTriggers(sessionId);
      const value = readDraft();
      if (controller === undefined || value === undefined) return;
      restoring?.abort();
      const abort = restoring = new AbortController();
      const rev = draftRevOf(value.text);
      let claim;
      try { claim = await controller.resolveClaim(token.trimEnd(), abort.signal); } catch { return; }
      if (abort.signal.aborted || claim === undefined) return;
      const now = readDraft();
      if (now === undefined || draftRevOf(now.text) !== rev || inputPhaseOf(now) !== 'plain') return;
      if (!now.text.startsWith(claim.token.trimEnd())) return;
      setInput({claim});
      if (machine !== undefined) dispatchRun({type:'claim', claim});
    },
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
        const phase = inputPhaseOf(value);
        const detect = detectTextOf(value);
        if (phase !== 'plain' && phase !== 'claimed') { controller.track(detect, 0, {tier:'frozen'}, rev); return; }
        const caret = trackedCaret(value.text);
        if (caret !== null) controller.track(detect, caret, {tier:phase}, rev);
      },
      arbitrate:(key, composing) => resolveTriggers(sessionId)?.arbitrate(key, composing) ?? 'pass',
      space:() => resolveTriggers(sessionId)?.onSpace() ?? false,
      dismissPopup() { resolvePopup(sessionId)?.dismiss(); },
      deleteCommandToken:(caret, direction) => slashActions.deleteCommandToken?.(caret, direction) ?? false,
      /**
       * A click at a collapsed caret on a reference routes to its owner without editing the draft (reference-
       * activation.ts): an inserted reference opens through its source; a plain-text token the trigger lexicon knows
       * (a `/skill` name, an `@path`, decorations.ts scanTextRefs) opens through the trigger's owner lookup.
       * @returns whether a preview opened.
       */
      activate(caret) {
        const controller = resolveTriggers(sessionId);
        const value = readDraft();
        if (controller === undefined || value === undefined) return false;
        const occurrence = (value.occurrences ?? []).find(item => caret >= item.offset && caret <= item.offset + item.length
          && intactOccurrence(value.text, item));
        if (occurrence !== undefined) {
          return controller.openReference(occurrence.source, {ref:occurrence.ref,
            ...(occurrence.appearance === undefined ? {} : {appearance:occurrence.appearance})});
        }
        const range = scanTextRefs(detectTextOf(value), controller.lexicon.getSnapshot())
          .find(item => caret >= item.start && caret <= item.end);
        return range !== undefined && controller.openReference(undefined, {ref:value.text.slice(range.start, range.end)});
      },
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
        // The machine observes the document through draft-changed (facade.ts:252-255): the claim follows the token.
        // The claim the store carries counts too: a move or replacement can clear it without changing the text.
        if (machine !== undefined && value !== undefined && (value.text !== machineText || (value.claim ?? null) !== machineClaim)) {
          machineText = value.text;
          machineClaim = value.claim ?? null;
          dispatchRun({type:'draft-changed', command:leadingCommand(value)});
        }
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

