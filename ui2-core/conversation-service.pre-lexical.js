// The scope-addressed `conversation` service (packages/client/ui-conversation/src/client/service.ts @841f76d
// ConversationController, `super(ctx, 'conversation')`, :189): feature plugins reach a Session's input and verbs through
// `ctx.sessions.scope(id).get('conversation')` (forge review-mount.js:129, register.js:217/230). Property access
// through a scope rebinds `this.ctx` (cordis Service tracker), so `send`, `updateQueue`, `cancel` and `loadOlder`
// address the caller scope's Session, and `input.for(scope)` resolves that Session's input facade.
//
// As the original (service.ts:191), `blocks` is the composer-block registry the plugin's slot injects read
// (composer/plugin.js `composerBlocks`, the `conversation.content` composerBlock hook), so `blocks.set(id, block)`
// reaches the composer and `blocks.forget(id)` drops a Session's store.
//
// The input resolver follows input/hub.ts:124-142: `for(scope)` requires a scope whose Session is the retained
// binding's current generation, and `requestDraftInitialization(binding)` requires the binding the sessions service
// currently holds. Each binding gets its own facade (hub.ts shellFor, one per binding); a facade whose binding was
// retired refuses every action, so a stale holder cannot write into the replacement generation's draft.
//
// Differences from the original, because the product composer is a textarea over the draft pool: the facade wraps
// the shared Session object's (conversation-session.js `inputFacade`), whose insertQuote writes the quote's Markdown
// into the text; file upload orchestration stays with the draft pool.
import {Service} from '../ported/vendor/cordis/src/index.js';
import {acceptsInsertion, followPublication} from './conversation-session.js';

export class ConversationService extends Service {
  /**
   * @param ctx - owning plugin context.
   * @param config - `inputOf(sessionId, owner)` resolves the shared Session object's input facade (the owner is the
   *   binding's scope, which holds it); `blocks` is the plugin's ComposerBlockRegistry.
   */
  constructor(ctx, {inputOf, blocks}) {
    super(ctx, 'conversation');
    const facades = new WeakMap();
    const sessions = () => {
      const service = this.ctx.get('sessions');
      if (service === undefined) throw new Error('conversation: sessions service unavailable');
      return service;
    };
    const current = binding => sessions().binding(binding.sessionId) === binding;
    const facadeFor = binding => {
      const existing = facades.get(binding);
      if (existing !== undefined) return existing;
      // The Session's shared object is resolved per call: a surface that republishes one for the same binding (a
      // remounted desktop composer with its own textarea) receives the inserts, selection and focus from then on.
      const live = () => current(binding);
      // A retired binding's scope no longer holds anything: its facade only reads.
      const inner = () => {
        const resolved = inputOf(binding.sessionId, live() ? binding.ctx : undefined);
        if (resolved === undefined) throw new Error(`conversation.input: session "${binding.sessionId}" has no input`);
        return resolved;
      };
      inner();
      const facade = {
        state:{
          getSnapshot:() => inner().state.getSnapshot(),
          // A subscription follows the object published for the Session: when a replacement surface republishes
          // it, the listener moves to the replacement's state and is told once (its snapshot may differ).
          subscribe(listener) {
            let source = inner().state;
            let stop = source.subscribe(listener);
            const stopFollowing = followPublication(binding.sessionId, () => {
              let next;
              try { next = inner().state; } catch { return; }
              if (next === source) return;
              stop();
              source = next;
              stop = source.subscribe(listener);
              listener();
            });
            return () => { stopFollowing(); stop(); };
          },
        },
        captureInsertion:() => inner().captureInsertion(),
        insertText:(text, span) => live() && inner().insertText(text, span),
        insertQuote:text => live() && acceptsInsertion(binding.session.getSnapshot?.(), blocks.storeFor(binding.sessionId).getSnapshot())
          && inner().insertQuote(text),
        setDraft(text) { if (live()) inner().setDraft(text); },
        persistDraft() { if (live()) inner().persistDraft(); },
        addAttachments:ids => live() && inner().addAttachments(ids),
        canInsertReferences:() => live() && (inner().canInsertReferences?.() ?? false),
        addReferences:references => live() && (inner().addReferences?.(references) ?? false),
        removeAttachment(id) { if (live()) inner().removeAttachment(id); },
        pruneAttachments() { if (live()) inner().pruneAttachments(); },
        submit() { if (live()) inner().submit(); },
        focus() { if (live()) inner().focus(); },
        // input/facade.ts:682: a notice from outside the machine (detached command results), shown by the composer.
        notify(level, text) { if (live()) inner().notify(level, text); },
      };
      facades.set(binding, facade);
      return facade;
    };
    /** The per-session input machine registry (SessionInputResolver, input/hub.ts InputHub). */
    this.input = {
      for(actx) {
        const service = sessions();
        const session = service.sessionOf(actx);
        const binding = session === undefined ? undefined : service.binding(session.sessionId);
        if (binding === undefined || binding.session !== session) {
          throw new Error('conversation.input.for requires a retained Session scope');
        }
        return facadeFor(binding);
      },
      /**
       * Apply one new-task request to the Session's draft (input/facade.ts:357-372): 'replace' adopts the prompt (or
       * clears); without a prompt the draft is preserved; an empty draft (no text at all and no attachments) takes the
       * prompt; 'keep' preserves an existing draft, whitespace included; 'append' adds the prompt as a new paragraph
       * (editor/runtime.ts appendDraft: paragraphs are joined by one line break). Blocked while a submission is pending.
       */
      requestDraftInitialization(binding, options = {}) {
        if (!binding || !current(binding)) {
          throw new Error('conversation.input.requestDraftInitialization requires a retained Session binding');
        }
        const facade = facadeFor(binding);
        const state = facade.state.getSnapshot();
        // Initialization is admitted until the machine freezes (facade.ts:374): plain or claimed.
        if (state === undefined || (state.phase !== 'plain' && state.phase !== 'claimed')) return 'blocked';
        const prompt = options.prompt;
        const mode = options.whenDraftExists ?? (options.clearPreviousDraft === true ? 'replace' : 'keep');
        if (mode === 'replace') {
          facade.setDraft(prompt ?? '');
          return 'applied';
        }
        if (prompt === undefined) return 'preserved';
        if (state.draft === '' && state.attachmentIds.length === 0) {
          facade.setDraft(prompt);
          return 'applied';
        }
        if (mode === 'keep') return 'preserved';
        if (prompt !== '') facade.setDraft(state.draft === '' ? prompt : state.draft + '\n' + prompt);
        return 'applied';
      },
    };
    /** The per-session composer-block registry (ComposerBlocks: set, storeFor, forget). */
    this.blocks = blocks;
  }

  /**
   * Send a prompt into the caller scope's Session (queued turn).
   * @param text - prompt text, sent verbatim as one text block.
   */
  async send(text) {
    const session = this.scopedSession('send');
    const result = await session.prompt([{type:'text', text}], 'queue');
    if (!result.ok) throw new Error(`conversation.send failed: ${result.error.code}: ${result.error.message}`);
  }

  /**
   * Apply one queue operation to the caller scope's Session (service.ts:540-551): a steer the Host can no longer
   * apply (steer unavailable, item gone) settles quietly; any other failure rejects.
   * @param itemId - Inbox occurrence identity.
   * @param action - queue operation.
   */
  async updateQueue(itemId, action) {
    const result = await this.scopedSession('updateQueue').updateQueue(itemId, action);
    if (result === undefined || result.ok) return;
    if (action?.kind === 'steer'
      && (result.error.code === 'session/steer-unavailable' || result.error.code === 'session/queue-item-not-found')) return;
    throw new Error(`conversation.updateQueue failed: ${result.error.code}: ${result.error.message}`);
  }

  /** Cancel the caller scope's running Turn; a failure (also recorded as the Session's promptError) rejects. */
  async cancel() {
    const result = await this.scopedSession('cancel').cancel();
    if (result !== undefined && !result.ok) throw new Error(`conversation.cancel failed: ${result.error.code}: ${result.error.message}`);
  }

  /** Pull one older history page for the caller scope's Session. */
  async loadOlder() {
    await this.scopedSession('loadOlder').loadOlder();
  }

  scopedSession(op) {
    const id = this.scopeId(op);
    const binding = this.requireSessions().binding(id);
    if (binding === undefined) throw new Error(`conversation.${op}: session "${id}" resolved no binding`);
    return binding.session;
  }

  scopeId(op) {
    const id = this.requireSessions().scopeOf(this.ctx);
    if (id === undefined) {
      throw new Error(`conversation.${op} requires a session scope — address one via ctx.sessions.scope(id).conversation`);
    }
    return id;
  }

  requireSessions() {
    const sessions = this.ctx.get('sessions');
    if (sessions === undefined) throw new Error('conversation: sessions service unavailable');
    return sessions;
  }
}
