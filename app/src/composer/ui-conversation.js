// Port of packages/client/ui-conversation/src/client/conversation/assembly.ts @ 841f76d (UiConversation and its
// per-Session BoundConversation); types erased. The registries, the Node assembler and the historical image cache
// are the already-ported modules (client-modules ui-conversation conversation/*, ported historical-images.js).
//
// The service is provided under 'uiConversation' by the composer plugin (composer/plugin.js) once a `sessions`
// service exists, as the original apply.ts:157-161 constructs it from `ctx.sessions`.
import {Service} from '../ported/vendor/cordis/src/index.js';
import {createSnapshotStore} from '../ported/packages/client/store/src/index.ts';
import {WeakMapWithValues} from '../client-modules/packages/util/values/src/index.js';
import {inspectRequestPrompt} from '../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js';
import {ConversationNodeAssembler, ConversationUpdateError}
  from '../client-modules/packages/client/ui-conversation/src/client/conversation/assembler.js';
import {ConversationEventRegistry} from '../client-modules/packages/client/ui-conversation/src/client/conversation/event-registry.js';
import {ConversationViewRegistry} from '../client-modules/packages/client/ui-conversation/src/client/conversation/view-registry.js';
import {ConversationGroupRegistry} from '../client-modules/packages/client/ui-conversation/src/client/conversation/group-registry.js';
import {ConversationInteractionRegistry}
  from '../client-modules/packages/client/ui-conversation/src/client/conversation/interaction-registry.js';
import {UserTextRegistry} from '../client-modules/packages/client/ui-conversation/src/client/conversation/user-text-registry.js';
import {HistoricalImageCache} from '../ported/packages/client/ui-conversation/src/client/conversation/historical-images.js';
import {inspectSystemPrompt} from '../transcript-prompts/inspection.js';

/** One Session's Conversation assembly faces (assembly.ts:45-67 ConversationBinding). */
class BoundConversation {
  revision = -1;
  frame = undefined;
  following = false;
  /** Whether the assembler holds the window at `revision`; a failed fold leaves nothing to extend incrementally. */
  folded = false;
  targetSources = new Map();
  disposeFeed = () => {};
  disposeRetained = () => {};

  /**
   * @param feed - the Session's contiguous event window.
   * @param assembler - this binding's Node assembler.
   * @param retained - whether any reference retains the `conversation` facet; assembly follows the feed only while true.
   */
  constructor(feed, assembler, retained) {
    this.feed = feed;
    this.assembler = assembler;
    this.retained = retained;
    this.viewStore = assembler;
    this.snapshot = createSnapshotStore(this.currentSnapshot());
    this.openTurn = createSnapshotStore(assembler.openTurn());
  }

  /** Begin following facet retention; the owner registers this binding's disposal first. */
  start() {
    this.disposeRetained = this.retained.subscribe(() => { this.follow(this.retained.getSnapshot()); });
    this.follow(this.retained.getSnapshot());
  }

  /**
   * Resolve one target-owned snapshot source; the first subscriber activates the target.
   * @param target - registered Conversation target.
   * @returns identity-stable source following the target.
   */
  target(target) {
    let source = this.targetSources.get(target);
    if (source === undefined) {
      source = {
        getSnapshot: () => this.viewStore.get(target),
        subscribe: listener => {
          const unsubscribe = this.snapshot.subscribe(listener);
          this.activate(target);
          return unsubscribe;
        },
      };
      this.targetSources.set(target, source);
    }
    return source;
  }

  /** Add one selected target to the Session's monotonic active set. */
  activate(target) {
    this.publishing(() => this.assembler.activateTarget(target));
  }

  rebuild() {
    // A binding that does not follow holds no fold; following again rebuilds against the current registry.
    if (!this.following) return;
    this.publish(this.assembler.rebuildRegistry());
  }

  dispose() {
    this.following = false;
    this.disposeRetained();
    this.cancelFrame();
    this.disposeFeed();
  }

  /** Start or stop following the feed (assembly.ts:146-170). */
  follow(retained) {
    if (retained === this.following) return;
    this.following = retained;
    this.cancelFrame();
    if (!retained) {
      this.disposeFeed();
      this.disposeFeed = () => {};
      this.folded = false;
      this.publishing(() => {
        this.assembler.rebuildRegistry([], false);
        return this.assembler.flush();
      });
      return;
    }
    this.disposeFeed = this.feed.subscribe(() => {
      if (this.following) this.accept(this.feed.getSnapshot());
    });
    this.foldWindow();
  }

  /** Fold the whole current window against the current registry and publish it synchronously. */
  foldWindow() {
    const window = this.feed.getSnapshot();
    this.folded = false;
    this.cancelFrame();
    this.publishing(() => {
      this.assembler.rebuildRegistry(window.entries, window.hasMore);
      this.revision = window.revision;
      this.folded = true;
      return this.assembler.flush();
    });
  }

  replace(window) {
    this.revision = window.revision;
    this.publish(this.assembler.replaceWindow(window.entries, window.hasMore));
  }

  accept(window) {
    if (!this.folded) {
      this.foldWindow();
      return;
    }
    if (window.revision === this.revision) return;
    if (window.revision !== this.revision + 1 || window.change.kind === 'replace') {
      this.replace(window);
      return;
    }
    this.revision = window.revision;
    switch (window.change.kind) {
      case 'prepend':
        this.publish(this.assembler.prepend(window.change.entries, window.hasMore));
        return;
      case 'append': {
        let publication = 'none';
        for (const event of window.change.entries) {
          const next = this.assembler.append(event);
          if (next === 'immediate' || publication === 'none') publication = next;
        }
        this.publish(publication);
        return;
      }
      case 'settle-assistant':
        this.publish(this.assembler.settleAssistant(window.change.attemptId, window.change.entry));
    }
  }

  publish(publication) {
    if (publication === 'none') return;
    if (publication === 'animation-frame' && typeof requestAnimationFrame === 'function') {
      if (this.frame !== undefined) return;
      // Cross three paint opportunities before publishing high-frequency stream updates.
      this.frame = requestAnimationFrame(() => {
        this.frame = requestAnimationFrame(() => {
          this.frame = requestAnimationFrame(() => {
            this.frame = undefined;
            this.flush();
          });
        });
      });
      return;
    }
    this.cancelFrame();
    this.flush();
  }

  cancelFrame() {
    if (this.frame !== undefined && typeof cancelAnimationFrame === 'function') cancelAnimationFrame(this.frame);
    this.frame = undefined;
  }

  flush() {
    this.publishing(() => this.assembler.flush());
  }

  /** Publish an assembler result, including a complete rebuild finished before a reported failure. */
  publishing(operation) {
    let changed;
    try {
      changed = operation();
    } catch (error) {
      if (error instanceof ConversationUpdateError && error.rebuilt) this.publishSnapshot(true);
      throw error;
    }
    this.publishSnapshot(changed);
  }

  publishSnapshot(changed) {
    if (changed) this.snapshot.set(this.currentSnapshot());
    this.openTurn.set(this.assembler.openTurn());
  }

  currentSnapshot() {
    return {views:this.viewStore, activeTargets:this.assembler.activityTargets()};
  }
}

/** Root service owning Conversation registries and per-Session bindings (assembly.ts:282-453). */
export class UiConversation extends Service {
  /**
   * @param ctx - owning Client context.
   * @param sessions - Session Controller object layer (`binding`, `retainInfo`).
   */
  constructor(ctx, sessions) {
    super(ctx, 'uiConversation');
    this.sessions = sessions;
    this.bindings = new WeakMapWithValues();
    /** Registry of event matchers and target snapshot builders. */
    this.events = new ConversationEventRegistry(ctx);
    /** Registry of target View definitions. */
    this.views = new ConversationViewRegistry(ctx);
    /** Business grouping rules over already materialized target Nodes. */
    this.groups = new ConversationGroupRegistry(ctx, this.views);
    /** Pure text rules and parser snapshots, independent of durable Session assembly. */
    this.userText = new UserTextRegistry(ctx);
    /** Plugin-owned handlers for selection and context-menu gestures. */
    this.interactions = new ConversationInteractionRegistry(ctx);
    this.images = new HistoricalImageCache(ctx, sessions);
    const rebuild = () => {
      for (const record of this.bindings.values) record.binding.rebuild();
    };
    let rebuildQueued = false;
    const scheduleRebuild = () => {
      if (rebuildQueued) return;
      rebuildQueued = true;
      queueMicrotask(() => {
        rebuildQueued = false;
        rebuild();
      });
    };
    ctx.effect(() => {
      const disposeEvents = this.events.subscribe(scheduleRebuild);
      const disposeViews = this.views.subscribe(scheduleRebuild);
      const disposeGroups = this.groups.subscribe(scheduleRebuild);
      return () => {
        disposeGroups();
        disposeViews();
        disposeEvents();
        for (const record of [...this.bindings.values]) this.drop(record, true);
      };
    }, 'ui-conversation assembly');
  }

  /**
   * Resolve the Conversation binding for one Controller binding or Session id.
   * @param source - Session binding or identity.
   * @returns stable Conversation binding ({snapshot, openTurn, activate, target}).
   * @throws if the Session is unknown or its binding is no longer current.
   */
  binding(source) {
    const sessionId = typeof source === 'string' ? source : source.sessionId;
    const owner = typeof source === 'string' ? this.sessions.binding(source) : source;
    if (owner === undefined) throw new Error(`uiConversation.binding: unknown session "${sessionId}"`);
    if (this.sessions.binding(sessionId) !== owner) throw new Error(`uiConversation.binding: inactive session "${sessionId}"`);
    const current = this.bindings.get(owner);
    if (current !== undefined) return current.binding;
    const binding = new BoundConversation(
      owner.eventSource,
      new ConversationNodeAssembler(this.events, this.views, this.groups),
      this.retainedConversation(owner),
    );
    const record = {source:owner, binding, disposeScope:() => {}};
    this.bindings.set(owner, record);
    const disposeScope = owner.ctx.effect(() => () => { this.drop(record, false); }, 'ui-conversation binding');
    record.disposeScope = () => { void disposeScope(); };
    try {
      binding.start();
    } catch (error) {
      // A failed initial fold leaves no binding behind, so the next resolution starts afresh.
      this.drop(record, true);
      throw error;
    }
    return binding;
  }

  /** Whether a reference retains the `conversation` facet of this exact binding. */
  retainedConversation(owner) {
    const info = this.sessions.retainInfo(owner.sessionId);
    return {
      getSnapshot: () => this.sessions.binding(owner.sessionId) === owner
        && (info.getSnapshot().retainedFacets?.conversation ?? 0) > 0,
      subscribe: listener => info.subscribe(listener),
    };
  }

  /** Resolve one Gateway-authorized durable image URL, cached per Session. */
  imageUrl(sessionId, attachment) {
    return this.images.resolve(sessionId, attachment);
  }

  /** Read a cached durable image URL synchronously when one is available. */
  peekImageUrl(sessionId, attachment) {
    return this.images.peek(sessionId, attachment);
  }

  /** Adopt an already-displayable URL for one durable reference. */
  seedImageUrl(sessionId, attachment, url) {
    return this.images.seed(sessionId, attachment, url);
  }

  /** Interpret a system message or surface replacement for target-owned prompt Definitions. */
  inspectSystemPrompt(previous, event) {
    return inspectSystemPrompt(previous, event);
  }

  /** Canonicalize one `request/header` event against the previous prompt state and the system node in force. */
  inspectRequestPrompt(previous, event, system) {
    return inspectRequestPrompt(previous, event, system);
  }

  drop(record, releaseScope) {
    if (this.bindings.get(record.source) !== record) return;
    this.bindings.delete(record.source);
    record.binding.dispose();
    if (releaseScope) record.disposeScope();
  }
}
