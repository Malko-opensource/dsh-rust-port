// Port of the conversation content and composer hosts of packages/client/ui-conversation/src/client/apply.ts
// (registerConversationContent :347-397, registerConversationSession :399-444, registerComposerBar :477-583, and the
// queue dock entry queue/QueueDock.tsx:394-413). Package '@deepseek-ai/dsh-client-ui-conversation' (client entry).
//
// Differences from the original apply, all because the product lacks the original's services:
// - The `main` group (the 'conversation' panel, `main.conversation`, the content Factory, `conversation.session`,
//   both headers and `conversation.composer.bar`) installs and withdraws with the `main` declaration (apply.ts:585-
//   597). Without the layout root (no `main`), the desktop renders its opened Session itself (OpenedSession.svelte).
// - The Conversation service (ui-conversation.js, assembly.ts UiConversation) is provided as 'uiConversation' once a
//   `sessions` service exists; its View registry feeds openView and inspection (conversation-session.js
//   followViewRegistry). View selection and focus requests live on the Session's shared object, and View pins are in
//   memory (view-pins.ts). `main.conversation` fills `widthControls` with the draggable width handles.
// - `moveDraft` moves the draft's text and attachments between the product drafts (draft-pool.js): files are staged
//   again for the destination Session; an image is staged only for an ordinary Session and travels inline to a
//   subagent continuation. The plugin's own drafts deliver as the Session routes them (session.ts:271-316).
// - `composerBlock` reads the ComposerBlockRegistry the `conversation` service exposes as `blocks` (service.ts:191).
// - The composer bar inject (stopShortcut, busyEnter, fileUploads, notices, lexicon, menuLauncher) is replaced by the
//   Session's shared conversation object: the product composer keeps its own key handling and upload service.
// - Every Session this plugin binds without a desktop surface (an embedded child through SessionProvider, a Session
//   scope binding) gets its own shared object: the product transcript's props (history through the Workspace carried
//   over from the Session that created it; the Host cannot answer a Session's Workspace), the Session's draft
//   (draft-pool.js: the same logical draft a desktop surface later opens) and the composer inputs. It is published by
//   id while the plugin lives.
// - `conversation.session` selects views through the shared object's view selection (openView /
//   completeViewRequest); the product transcript's trajectory tab is the inspection target.
// - With a `uiSession` service, the plugin provides the Session-scoped `input` hook and `inputActions` prop from the
//   shared object, as the original does from its InputHub (apply.ts:312-330), and with the Conversation service the
//   `conversation` hook (the binding's snapshot).
import ConversationContent from './ConversationContent.svelte';
import ConversationPanel from './ConversationPanel.svelte';
import ConversationRoot from './ConversationRoot.svelte';
import ConversationHeader from './ConversationHeader.svelte';
import ConversationSessionHeader from './ConversationSessionHeader.svelte';
import ConversationSession from './ConversationSession.svelte';
import ComposerBar from './ComposerBar.svelte';
import UserText from './user-text/UserText.svelte';
import PlainUserText from './user-text/PlainUserText.svelte';
import SessionReference from './user-text/SessionReference.svelte';
import {sessionReferenceRule} from '../client-modules/packages/client/ui-conversation/src/client/user-text/session-reference-rule.js';
import {collapseWhitespaceRule, trimWhitespaceRule} from '../client-modules/packages/client/ui-conversation/src/client/user-text/whitespace-rules.js';
import {IconPaperclipOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import QueueDock from './QueueDock.svelte';
import {get} from 'svelte/store';
import {conversationSession, conversationViewsFace, createConversationSession, followViewRegistry, Observable,
  followPublication, inputShellOf, releaseDraftInput, setInputTriggerResolvers, viewDefinitions}
  from './conversation-session.js';
import {registerTrajectoryConversationView} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-snapshot-builder.js';
import {resolveSlotLabel} from '../client-modules/packages/client/ui-slots/src/client/index.js';
import {createDraftPool} from './draft-pool.js';
import {UiConversation} from './ui-conversation.js';
import {ConversationService} from './conversation-service.js';
import {RemoteError} from '../gateway/protocol/index.js';
import * as common from '../ported/packages/client/locale/src/locales/index.ts';
import {zh, en, ja, es, fr, de, ru, pt} from '../ported/packages/client/ui-conversation/src/client/locales.ts';
import {inputBarChildren} from '../client-modules/packages/client/ui-conversation/src/client/contract/slots.js';
import {ComposerBlockRegistry} from '../client-modules/packages/client/ui-conversation/src/client/input/blocks.js';

export const name = '@deepseek-ai/dsh-client-ui-conversation';
/** Services this half reads: the Slot registry and the locale face (`uiSession` is optional). */
export const inject = ['slots', 'locale'];

/** Dictionary namespace owned by ui-conversation (locales.ts NS). */
export const NS = 'conversation';

const ABSENT_BLOCK = {getSnapshot:() => undefined, subscribe:() => () => {}};

/**
 * Register the conversation content Factory and its Session, composer bar and queue dock entries.
 * @param ctx - client root context.
 */
// apply.ts ABSENT_MENU_LAUNCHER: no launcher-opened source.
const ABSENT_MENU_LAUNCHER = {getSnapshot:() => null, subscribe:() => () => {}};

export function apply(ctx) {
  const {slots, locale} = ctx;
  ctx.effect(() => locale.register(NS, {zh, en, ja, es, fr, de, ru, pt}), 'ui-conversation: dictionaries');
  const composerBlocks = new ComposerBlockRegistry();
  // The Session's input-trigger controller and command popup (input/hub.ts:403-412), resolved through its current
  // binding's scope while the `inputTriggers` / `commandUi` services are installed; undefined otherwise.
  const bindingScope = sessionId => ctx.get('sessions')?.binding?.(sessionId)?.ctx;
  const scoped = (service, method) => sessionId => {
    const scope = bindingScope(sessionId);
    const face = scope === undefined ? undefined : ctx.get(service);
    if (face === undefined) return undefined;
    try { return face[method](scope); } catch { return undefined; }
  };
  ctx.effect(() => setInputTriggerResolvers({controller:scoped('inputTriggers', 'sessionOf'), popup:scoped('commandUi', 'popupFor'),
    scope:bindingScope, block:sessionId => composerBlocks.storeFor(sessionId).getSnapshot(), analytics:() => ctx}),
    'ui-conversation: input triggers');
  // The 'file' command (apply.ts:305-313): picking it opens the Session's composer file picker.
  const translate = locale.bind(NS);
  ctx.inject(['commandUi'], scope => {
    scope.effect(() => scope.get('commandUi').register({
      name:'file',
      label:() => translate('input.file'),
      icon:IconPaperclipOutlineRegular,
      available:session => conversationSession(session.sessionId)?.canPickFiles() ?? false,
      ui:{kind:'action', run:session => { conversationSession(session.sessionId)?.pickFiles(); }},
    }), 'ui-conversation: File action');
  });
  // The scoped input mutation events a pick dispatches on the Session's scope (hub.ts:208-217): each applies to the
  // Session's current shared object and answers true when the edit applied.
  const slashBound = new WeakSet();
  const bindSlashEvents = scope => {
    if (scope === undefined || slashBound.has(scope) || typeof scope.on !== 'function') return;
    slashBound.add(scope);
    // The Session's input shell applies the scoped verbs (hub.ts:208-217 → facade.ts beginCommand, insertReference,
    // consumeToken, insertText).
    const shellOf = () => {
      const sessionId = ctx.get('sessions')?.sessionOf?.(scope)?.sessionId;
      return sessionId === undefined ? undefined : inputShellOf(draftOf(sessionId), sessionId);
    };
    // The binding's draft: when the binding ends, its outstanding input attempt is released (hub.ts:219), whether or
    // not a surface still publishes the Session.
    const boundSession = ctx.get('sessions')?.sessionOf?.(scope)?.sessionId;
    const boundDraft = boundSession === undefined ? undefined : draftOf(boundSession);
    scope.effect(() => () => { releaseDraftInput(boundDraft); }, 'ui-conversation: input release');
    // hub.ts:241-263 holdDraft: while the draft holds attachments (and the Session is not removed) a 'draft' reference
    // without the event connection keeps the Session, so leaving its views keeps the binding, the shell and an
    // in-flight send with its files.
    if (boundSession !== undefined) scope.effect(() => {
      const sessions = ctx.get('sessions');
      const binding = sessions?.binding?.(boundSession);
      if (typeof sessions?.retain !== 'function' || binding === undefined) return () => {};
      let reference;
      const release = () => { const held = reference; reference = undefined; held?.release?.(); };
      // The draft is resolved on each change (a desktop surface publishing the Session brings its own draft) and only
      // read: the hold never creates an input shell. The pool's attachment list is what the shell's ids mirror.
      let watched;
      let stopDraft = () => {};
      const sync = () => {
        const current = draftOf(boundSession);
        if (current !== watched) {
          stopDraft();
          watched = current;
          stopDraft = current.subscribe(sync);
          return;
        }
        const needed = get(current).attachments.length > 0 && !(binding.session.getSnapshot?.()?.removed ?? false);
        if (needed === (reference !== undefined)) return;
        if (!needed) { release(); return; }
        const target = sessions.subagentAddress?.(boundSession) ?? boundSession;
        reference = sessions.retain(target, {source:'draft', connection:false});
      };
      const stopSession = binding.session.subscribe?.(sync) ?? (() => {});
      const stopPublication = followPublication(boundSession, sync);
      sync();
      return () => { stopSession(); stopPublication(); stopDraft(); release(); };
    }, 'ui-conversation: draft hold');
    scope.effect(() => {
      const offs = [
        scope.on('slash/input-begin-command', request => shellOf()?.beginCommand(request.claim, request.span) ? true : undefined),
        scope.on('slash/input-insert-reference', request => shellOf()?.insertReference(request.reference, request.span) ? true : undefined),
        scope.on('slash/input-consume-token', request => shellOf()?.consumeToken(request.guard) ? true : undefined),
        scope.on('slash/input-insert-text', request => shellOf()?.insertText(request.text, request.span, request.continue === true) ? true : undefined),
      ];
      return () => { for (const off of offs) off(); };
    }, 'ui-conversation: scoped input events');
  };
  // Drafts of the Sessions this plugin binds itself (an embedded child through SessionProvider, a dock or Session
  // scope binding no desktop surface opened); the desktop's opened Session brings its own (WorkspaceSessions).
  const drafts = createDraftPool({
    uploads:() => ctx.get('fileUpload'),
    prompt:(request, signal) => promptSession(request, signal),
    cancel:request => cancelSession(request),
    ordinary:sessionId => ordinaryOf(sessionId),
  });
  const row = sessionId => ctx.get('sessions')?.list?.getSnapshot().byId?.[sessionId];
  // A subagent child's direct address {parentSessionId, childSessionId, mode} (the Session's `address`, sessions/
  // session.ts:995-998), resolved as the controller resolves it; a Sessions service without that lookup gets the same
  // order over its snapshot (the bound controller's `subagent.address`, the public list's catalog projections, a listed
  // subagent row).
  function subagentAddressOf(sessionId) {
    const sessions = ctx.get('sessions');
    // The controller's own lookup (sessions/service.js:260 subagentAddress, manager.js:83): a retained address, then a
    // loaded parent catalog's entry that is not external, then a listed subagent header with mode 'unknown'.
    if (typeof sessions?.subagentAddress === 'function') return sessions.subagentAddress(sessionId);
    const address = sessions?.binding?.(sessionId)?.session?.getSnapshot()?.subagent?.address;
    if (address !== undefined) return address;
    const list = sessions?.list?.getSnapshot();
    for (const [parentSessionId, projection] of Object.entries(list?.projectionsBySession ?? {})) {
      const catalog = projection?.values?.subagentCatalog;
      const child = Array.isArray(catalog) ? catalog.find(entry => entry.id === sessionId) : undefined;
      if (child !== undefined && child.mode !== 'external') return {parentSessionId, childSessionId:sessionId, mode:child.mode};
    }
    const listed = row(sessionId);
    if (listed?.origin !== 'subagent' || listed.parentId === undefined) return undefined;
    return {parentSessionId:listed.parentId, childSessionId:sessionId, mode:'unknown'};
  }
  // Only an ordinary Session stages image uploads (apply.ts:383-385, :538-540): it has no subagent address.
  function ordinaryOf(sessionId) {
    return subagentAddressOf(sessionId) === undefined;
  }
  // Prompt delivery as the Session routes it (sessions/session.ts:271-312): an ordinary Session through
  // `session.prompt`; a subagent continuation through `subagents.prompt` by its child id, refusing file parts.
  async function promptSession(request, signal) {
    const remote = ctx.get('remote');
    const address = subagentAddressOf(request.sessionId);
    if (address === undefined) return remote.session.prompt(request, signal);
    if (request.content.some(part => part.type === 'file')) {
      return {ok:false, error:new RemoteError('subagent/attachment-invalid', 'subagent continuation does not accept files',
        {reason:'SUBAGENT_FILE_UNSUPPORTED'})};
    }
    const routed = await remote.subagents.prompt({
      requestId:request.requestId,
      childSessionId:address.childSessionId,
      delivery:request.mode,
      content:request.content,
      ...(request.clientTimeZone === undefined ? {} : {clientTimeZone:request.clientTimeZone}),
    }, signal);
    return routed.ok ? {ok:true, value:{accepted:true}} : routed;
  }
  // Stop as the Session routes it (sessions/session.ts:306-316): a subagent address through `subagents.interruptByUser`.
  function cancelSession(request) {
    const address = subagentAddressOf(request.sessionId);
    const remote = ctx.get('remote');
    return address === undefined ? remote.session.cancel(request) : remote.subagents.interruptByUser(address.childSessionId);
  }
  // A Session's draft: its surface's (the same logical draft every pool resolves, draft-pool.js), else this pool's.
  const draftOf = sessionId => conversationSession(sessionId)?.draft ?? drafts.forSession(sessionId);
  /**
   * Move the draft to another Session as the original moveDraft does (apply.ts:370-395): a draft with a submission in
   * flight stays; its attachments go first (the destination takes and stages them again for its Session, then the
   * source lets them go), then its text (the source is cleared once the destination took it). The destination's draft
   * exists even before a surface opens it, as the original input hub's shell does.
   */
  const moveDraft = (sessionId, nextId) => {
    if (sessionId === undefined || nextId === sessionId) return;
    const from = draftOf(sessionId);
    const source = inputShellOf(from, sessionId);
    // A draft with a submission in flight stays with the Session that is admitting it.
    if (source.snapshot.phase !== 'plain' && source.snapshot.phase !== 'claimed') return;
    const semantic = source.draftSnapshot;
    const value = get(from);
    const ids = source.snapshot.attachmentIds;
    const next = draftOf(nextId);
    const target = inputShellOf(next, nextId);
    if (ids.length > 0) {
      // The destination takes them only outside a submission (facade.ts addAttachments); the pool's list then reaches
      // its shell. The same rule as intake: only an ordinary Session stages image uploads (rebindDraftFiles).
      if (['adjudicating', 'submitting', 'sending'].includes(target.snapshot.phase)) return;
      const items = value.attachments.filter(item => ids.includes(item.id));
      if (next.adoptAttachments?.(items, ordinaryOf(nextId)) !== true) return;
    }
    // The semantic draft moves (text, references, command token); the destination restores the command through its
    // own resolver (facade.ts:272-281 setDraft → restoreCommand).
    if (semantic.text !== '') {
      target.setDraft(semantic);
      source.setDraft('');
    }
    if (ids.length > 0) from.detachAttachments(ids);
  };
  const owned = new Map();
  ctx.effect(() => () => {
    for (const {unpublish} of owned.values()) unpublish();
    owned.clear();
    drafts.dispose();
  }, 'ui-conversation: owned sessions');
  const language = () => locale.getSnapshot?.().active ?? 'en';
  // The Host opens history by Workspace and Session (open_session_history, desktop/src/main.rs:262, checked against
  // the Workspace's members at runtime/src/workspaces.rs:625). As in the original, no operation answers a Session's
  // Workspace: it is the FIRST Workspace whose `sessionIds` hold the Session (ui-workspace tree.ts:545), read from the
  // `workspaces` service's list. A Session no Workspace lists carries its Workspace over from the Session that created
  // it: `parentId` in the public Session list (session-controller sessions/service.js:539, :555), resolved the same
  // way, else through the desktop surface's object for that parent. Without either the Workspace stays unknown and the
  // transcript does not open history (SessionTranscript reports it). A side or subagent child (an `origin` row) does
  // not use it: its history is addressed (historyAddressOf below).
  const listedWorkspace = sessionId => ctx.get('workspaces')?.list?.getSnapshot?.()?.items
    ?.find(workspace => workspace.sessionIds?.includes(sessionId))?.workspaceId;
  const workspaceOf = (sessionId, seen = new Set()) => {
    const listed = listedWorkspace(sessionId);
    if (listed !== undefined) return listed;
    const parent = row(sessionId)?.parentId;
    if (parent === undefined || seen.has(sessionId)) return undefined;
    seen.add(sessionId);
    const parentSession = conversationSession(parent);
    const ownedParent = owned.get(parent)?.shared;
    if (listedWorkspace(parent) === undefined && parentSession !== undefined && parentSession !== ownedParent
      && parentSession.transcript !== undefined) {
      return parentSession.transcript.workspaceId;
    }
    return workspaceOf(parent, seen);
  };
  // The history address of a child Session (session-controller sessions/session.ts:995-998): a side or subagent child
  // has no Workspace history the desktop Host opens (open_session_history refuses origin Sessions, runtime/src/
  // workspaces.rs:637); it reads session/page and session/follow by {kind:'subagent', ...address} as a subagent
  // continuation, else by {kind:'session', sessionId}. An ordinary Session has none and opens Workspace history.
  const historyAddressOf = sessionId => {
    const address = subagentAddressOf(sessionId);
    if (address !== undefined) return {kind:'subagent', ...address};
    return row(sessionId)?.origin === undefined ? undefined : {kind:'session', sessionId};
  };
  /** One Session's own shared object: transcript props, draft, composer inputs and the Session remote. */
  const ownedSession = sessionId => {
    const remote = () => ctx.get('remote')?.session;
    const transcript = {
      commandContext:ctx,
      sessionId,
      get workspaceId() { return workspaceOf(sessionId); },
      get address() { return historyAddressOf(sessionId); },
      get directory() { return row(sessionId)?.cwd; },
      get title() { return row(sessionId)?.title ?? ''; },
      get language() { return language(); },
      get base() { return common[language()] ?? common.en; },
    };
    const composer = {
      get language() { return language(); },
      get canUpload() { return Boolean(ctx.get('fileUpload')); },
      get fileDrag() { return ctx.get('fileDrag'); },
      readCatalog:() => remote().modelCatalog(),
      selectModel:choice => remote().selectModel({sessionId, ...choice}),
    };
    return createConversationSession({sessionId, draft:remote() ? drafts.forSession(sessionId) : undefined, session:remote,
      composer, transcript, controller:ctx.get('sessions')?.binding?.(sessionId)?.session,
      composerBlock:() => composerBlocks.storeFor(sessionId).getSnapshot()});
  };
  // The Session's shared object: the surface's published one, else one this plugin owns and publishes for the Session.
  // An owned object lives while a Session binding that resolved it lives: each binding's context releases its hold,
  // and the last release unpublishes it. A republish (a surface displaced and then withdrew the publication) first
  // ends the previous publication's subscriptions instead of overwriting their release.
  // A lookup without an owner (a slot inject keyed by Session id) is held by the Session's current binding when there
  // is one; and a lookup that finds this plugin's own publication still registers its owner, so every owned object a
  // binding reached is released with it (a surface's own publication is returned as is).
  const sessionFor = (sessionId, owner) => {
    let local = owned.get(sessionId);
    const published = conversationSession(sessionId);
    if (published && published !== local?.shared) {
      bindSlashEvents(owner ?? bindingScope(sessionId));
      return published;
    }
    owner ??= ctx.get('sessions')?.binding?.(sessionId)?.ctx;
    if (!local) {
      const shared = ownedSession(sessionId);
      local = {shared, unpublish:shared.publish(), owners:new Set()};
      owned.set(sessionId, local);
    } else if (!published) {
      local.unpublish();
      local.unpublish = local.shared.publish();
    }
    // Every binding that reaches the Session's input (uiSession, the `conversation` service's input.for, a Slot
    // inject) owns its scoped input events and the release of its input transaction when it ends (hub.ts:208-219).
    bindSlashEvents(owner);
    if (owner !== undefined && !local.owners.has(owner) && typeof owner.effect === 'function') {
      const hold = local;
      hold.owners.add(owner);
      owner.effect(() => () => {
        hold.owners.delete(owner);
        if (hold.owners.size > 0 || owned.get(sessionId) !== hold) return;
        owned.delete(sessionId);
        hold.unpublish();
      }, 'ui-conversation: owned session');
    }
    return local.shared;
  };
  const uiSession = ctx.get('uiSession');
  if (uiSession) {
    uiSession.provide({
      hooks:['input'],
      props:['inputActions'],
      resolve:binding => {
        const shared = sessionFor(binding.sessionId, binding.ctx);
        bindSlashEvents(binding.ctx);
        return {hooks:{input:shared.input}, props:{inputActions:shared.inputActions ?? INERT_ACTIONS}};
      },
    });
  }
  // The registered Views (apply.ts:209-252 viewTabs / conversationViews): `conversation.view` entries in order, with
  // their labels. Without developer tools the 'trajectory' View is hidden.
  const hiddenView = id => {
    const developerTools = ctx.get('configForms')?.developerTools?.enabled;
    return developerTools !== undefined && !developerTools.getSnapshot() && id === 'trajectory';
  };
  const viewTabs = () => {
    const tabs = [];
    for (const entry of slots.entries('conversation.view')) {
      const id = entry.options.id;
      if (id === undefined || hiddenView(id)) continue;
      tabs.push({id, label:resolveSlotLabel(entry.options.label) ?? id});
    }
    return tabs;
  };
  // The Conversation service (ui-conversation.js, a port of assembly.ts UiConversation) is constructed from the
  // `sessions` service as apply.ts:161 does and provided as 'uiConversation': View, event and group registries, the
  // per-Session `binding(sessionId | binding)` faces ({snapshot, openTurn, activate, target}) and the cached image
  // URLs. The Session-scoped `conversation` hook is that binding's snapshot (apply.ts:316-333).
  ctx.inject(['sessions'], scope => {
    new UiConversation(scope, scope.get('sessions'));
    // The scope-addressed `conversation` service (service.ts ConversationController): a Session scope's
    // `get('conversation')` reaches its input facade and verbs (conversation-service.js).
    new ConversationService(scope, {inputOf:(sessionId, owner) => sessionFor(sessionId, owner)?.inputFacade, blocks:composerBlocks});
  });
  // The user-text Factory (apply.ts:163-187): the base rules on the service's user-text registry, the
  // `conversation.user.text` Factory rendering their nodes through the keyed `conversation.user.text.node` Slot, and
  // the plain-text and Session-reference node renderers.
  ctx.inject(['uiConversation'], scope => {
    const userText = scope.get('uiConversation').userText;
    for (const rule of [sessionReferenceRule, collapseWhitespaceRule, trimWhitespaceRule]) {
      scope.effect(() => userText.register(rule), 'ui-conversation: user-text rule ' + rule.id);
    }
    scope.effect(() => slots.registerFactory({
      name:'conversation.user.text',
      scope:'session',
      inline:true,
      children:{'conversation.user.text.node':{kind:'keyed', scope:'session', inline:true}},
      inject:() => ({
        hooks:{userTextRevision:{getSnapshot:() => userText.getSnapshot(), subscribe:listener => userText.subscribe(listener)}},
        createUserTextEvaluator:() => userText.createEvaluator(),
        reportTransformFailure:error => { console.error('[ui-conversation] user-text transformation failed:', error); },
      }),
    }, UserText), 'ui-conversation: user-text Factory');
    scope.effect(() => slots.inject('conversation.user.text.node', function* () {
      yield slots.register({name:'conversation.user.text.node', key:'text', priority:100}, PlainUserText);
      yield slots.register({name:'conversation.user.text.node', key:'session', priority:100}, SessionReference);
    }), 'ui-conversation: user-text nodes');
  });
  ctx.inject(['uiConversation'], scope => {
    const service = scope.get('uiConversation');
    scope.effect(() => followViewRegistry(service.views), 'ui-conversation: view registry');
    registerTrajectoryConversationView(scope);
  });
  ctx.inject(['uiConversation', 'uiSession'], scope => {
    const service = scope.get('uiConversation');
    scope.effect(() => scope.get('uiSession').provide({
      hooks:['conversation'],
      resolve:binding => ({hooks:{conversation:service.binding(binding).snapshot}}),
    }), 'ui-conversation: conversation hook');
  });
  // Without the service, View definitions arrive through a stand-in `uiConversation.views` face (conversation-
  // session.js registerViewDefinition); the service's registry takes precedence for a target both name. The product
  // transcript's own trajectory tab is the View that definition targets.
  ctx.effect(() => {
    const disposers = [];
    registerTrajectoryConversationView({uiConversation:{views:conversationViewsFace(dispose => disposers.push(dispose))}});
    return () => { for (const dispose of disposers.splice(0)) dispose(); };
  }, 'ui-conversation: view definitions');
  const conversationViews = new Observable(viewTabs());
  const refreshViews = () => {
    const current = conversationViews.getSnapshot(), next = viewTabs();
    const unchanged = current.length === next.length && current.every((tab, index) =>
      tab.id === next[index].id && tab.label === next[index].label);
    if (!unchanged) conversationViews.set(next);
  };
  ctx.effect(() => {
    const disposeViews = slots.subscribe('conversation.view', refreshViews);
    const disposeLocale = locale.subscribe?.(refreshViews);
    // The developer-tools switch changes the offered Views (apply.ts:257).
    const disposeDeveloperTools = ctx.get('configForms')?.developerTools?.enabled?.subscribe?.(refreshViews);
    return () => { disposeDeveloperTools?.(); disposeLocale?.(); disposeViews(); };
  }, 'ui-conversation: views');
  // Inspection (apply.ts:412-421): the transcript's own callbacks while its trajectory tab exists, else the first View
  // definition accepting the focus kind whose View is registered, opened with that focus. Snapshots stay stable per
  // target.
  const inspectionTarget = kind => viewDefinitions.getSnapshot().find(definition => definition.accepts?.includes(kind) === true
    && conversationViews.getSnapshot().some(view => view.id === definition.target));
  const inspection = (shared, own, kind, focusOf) => {
    const byTarget = new Map();
    return {
      getSnapshot:() => {
        // The transcript's own trajectory callbacks count only while that View is offered and its definition takes
        // the kind.
        const callback = own.getSnapshot();
        if (callback !== undefined && !hiddenView('trajectory') && viewDefinitions.getSnapshot()
          .some(definition => definition.target === 'trajectory' && definition.accepts?.includes(kind) === true)) return callback;
        const target = inspectionTarget(kind)?.target;
        if (target === undefined) return undefined;
        if (!byTarget.has(target)) byTarget.set(target, (...args) => shared.openView(target, focusOf(...args), viewTabs(), hiddenView));
        return byTarget.get(target);
      },
      subscribe:listener => {
        const developerTools = ctx.get('configForms')?.developerTools?.enabled;
        const disposers = [own.subscribe(listener), conversationViews.subscribe(listener), viewDefinitions.subscribe(listener),
          developerTools?.subscribe?.(listener) ?? (() => {})];
        return () => { for (const dispose of disposers) dispose(); };
      },
    };
  };
  // In-memory View pins (view-pins.ts): the unpinned View ids; 'chat' is always pinned.
  const unpinned = new Observable(Object.freeze([]));
  const setPinned = (id, pinned) => {
    const current = unpinned.getSnapshot();
    if (id === 'chat' || pinned !== current.includes(id)) return;
    unpinned.set(Object.freeze(pinned ? current.filter(entry => entry !== id) : [...current, id]));
  };
  const viewActions = {
    getSnapshot:() => slots.entriesOfSlot('conversation.session.header.views.actions').length > 0,
    subscribe:listener => slots.subscribe('conversation.session.header.views.actions', listener),
  };
  const navigation = () => ctx.get('uiWorkspace');
  const shellInjected = {
    openWorkspace:(workspaceId, adopt) => navigation()?.openWorkspace?.(workspaceId, adopt),
  };
  const registerConversationRoot = () => slots.register({
    name:'main.conversation',
    children:{'conversation.header':{kind:'single', scope:'session-maybe'}},
  }, ConversationRoot);
  const registerHeader = () => slots.register({
    name:'conversation.header',
    children:{
      'conversation.header.leading':{kind:'single', scope:'root'},
      'conversation.session.header':{kind:'single', scope:'session'},
    },
  }, ConversationHeader);
  const registerSessionHeader = () => slots.register({
    name:'conversation.session.header',
    locale:NS,
    children:{
      'conversation.session.header.lineage':{kind:'single', scope:'session'},
      'conversation.session.header.actions':{kind:'list', scope:'session'},
      'conversation.session.header.utilities':{kind:'list', scope:'session'},
      'conversation.session.header.corner':{kind:'single', scope:'session'},
      'conversation.session.header.views.actions':{kind:'list', scope:'root'},
    },
    inject:sessionId => {
      const shared = sessionFor(sessionId);
      return {
        hooks:{conversationViews, viewSelection:shared.viewSelection, entryPins:unpinned, entryActions:viewActions},
        setPinned,
        open:id => { navigation()?.openSession?.(id); },
        selectView:view => { shared.setView(view, viewTabs(), hiddenView); },
      };
    },
  }, ConversationSessionHeader);
  const registerConversationContent = () => slots.registerFactory({
    name:'conversation.content',
    scope:'session-maybe',
    locale:NS,
    children:{
      'conversation.session':{kind:'single', scope:'session'},
      'conversation.composer':{kind:'chain', scope:'session'},
      'conversation.composer.bar':{kind:'single', scope:'session-maybe'},
      'conversation.input.dock':{kind:'list', scope:'session'},
      'conversation.hero.frame':{kind:'hoc', scope:'root'},
      'conversation.hero.brand.mark':{kind:'single', scope:'root'},
      'conversation.hero.workspace':{kind:'single', scope:'root'},
      'conversation.hero.agentPreset':{kind:'single', scope:'session-maybe'},
      'conversation.hero.options':{kind:'list', scope:'session'},
    },
    slots:{
      views:{scope:'session'},
      widthControls:{scope:'root'},
    },
    inject:sessionId => ({
      hooks:{composerBlock:sessionId === undefined ? ABSENT_BLOCK : composerBlocks.storeFor(sessionId)},
      moveDraft:nextId => moveDraft(sessionId, nextId),
    }),
  }, ConversationContent);
  const registerConversationSession = () => slots.register({
    name:'conversation.session',
    children:{'conversation.view':{kind:'list', scope:'session'}},
    inject:sessionId => {
      const shared = sessionFor(sessionId);
      return {
        hooks:{viewSelection:shared.viewSelection, conversationViews,
          inspectCall:inspection(shared, shared.inspectCall, 'tool-call', callId => ({kind:'tool-call', callId})),
          inspectRequest:inspection(shared, shared.inspectRequest, 'request', (turn, step) => ({kind:'request', turn, step}))},
        openView:(viewId, focus) => shared.openView(viewId, focus, viewTabs(), hiddenView),
        completeViewRequest:() => shared.completeViewRequest(),
      };
    },
  }, ConversationSession);
  const registerComposerBar = () => slots.register({
    name:'conversation.composer.bar',
    locale:NS,
    children:inputBarChildren,
    inject:sessionId => {
      if (sessionId === undefined) return {hooks:{menuLauncher:ABSENT_MENU_LAUNCHER}};
      sessionFor(sessionId);
      bindSlashEvents(bindingScope(sessionId));
      // apply.ts:579: the bar's `menuLauncher` hook is the controller's launcher store.
      // The controller is resolved when the bar reads or subscribes, so a trigger service installed after the bar's
      // inject still drives it.
      const launcher = () => conversationSession(sessionId)?.launcher();
      return {hooks:{menuLauncher:{
        getSnapshot:() => launcher()?.getSnapshot() ?? null,
        subscribe:listener => launcher()?.subscribe(listener) ?? (() => {}),
      }}};
    },
  }, ComposerBar);
  // The group lives with the `main` declaration, as apply.ts:585-597 installs it: the `main` 'conversation' panel, its
  // `main.conversation` root, the content Factory, the Session view, both headers and the composer bar.
  slots.inject('main', function* () {
    yield slots.register({
      name:'main',
      key:'conversation',
      children:{'main.conversation':{kind:'single', scope:'session-maybe', inject:shellInjected}},
    }, ConversationPanel);
    yield registerConversationRoot();
    yield registerConversationContent();
    yield registerConversationSession();
    yield registerHeader();
    yield registerSessionHeader();
    yield registerComposerBar();
  });
  slots.inject('conversation.input.dock', () => slots.register({
    name:'conversation.input.dock',
    id:'queue',
    order:20,
    locale:NS,
    inject:sessionId => {
      const shared = sessionFor(sessionId);
      return {
        updateQueue:(itemId, action) => shared.updateQueue(itemId, action),
        notify:(level, text) => shared.notify(level, text),
        loadImage:attachment => {
          const load = shared.loadImage;
          if (!load) return Promise.reject(new Error('queue: image loader unavailable'));
          return load(attachment);
        },
      };
    },
  }, QueueDock));
}

const INERT_ACTIONS = {
  captureInsertion:() => ({start:0, end:0, draftRev:-1}),
  insertText:() => false,
  insertQuote:() => false,
  setDraft() {}, persistDraft() {}, addAttachments:() => false, removeAttachment() {}, pruneAttachments() {}, submit() {},
};
