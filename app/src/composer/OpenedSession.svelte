<!-- One opened Session in the desktop workspace view. It owns the Session's shared conversation object
     (conversation-session.js), published by id while open, which the transcript writes and the queue dock and composer
     read. With the conversation plugin registered (a `conversation.content` Factory on the command context's Slot
     registry), the content renders through ConversationHost over an explicit Session binding built here as the right
     sidebar builds its per-Session binding (sidebar-session-host.js:60-66): the transcript in the
     `conversation.session` entry, the queue in the `conversation.input.dock` list and the composer as the
     `conversation.composer.bar` entry. Without it the transcript, the queue dock and the composer render directly, as
     before. The composer is mounted once on either path. -->
<script>
  import {onDestroy, untrack} from 'svelte';
  import SessionTranscript from '../SessionTranscript.svelte';
  import SessionComposer from './SessionComposer.svelte';
  import QueueDock from './QueueDock.svelte';
  import ModelPicker from './ModelPicker.svelte';
  import ConversationHost from './ConversationHost.svelte';
  import {composerFileIntake, createConversationSession} from './conversation-session.js';
  import {snapshot} from '../sidebar-snapshot.js';
  import * as locales from '../ported/packages/client/ui-conversation/src/client/locales.ts';

  let {useContextMenu, commandContext, workspaceId, sessionId, directory, title, language, base, draft, onClose, onProjections,
    onHistoryLease} = $props();
  // The Session is fixed for this component's lifetime (the caller keys it by Session id).
  const id = untrack(() => sessionId);
  const context = untrack(() => commandContext);
  const remote = () => commandContext?.get?.('remote')?.session;
  const transcript = {
    get useContextMenu() { return useContextMenu; },
    get commandContext() { return commandContext; },
    get workspaceId() { return workspaceId; },
    get sessionId() { return id; },
    get directory() { return directory; },
    get title() { return title; },
    get language() { return language; },
    get base() { return base; },
    get onClose() { return onClose; },
    get onProjections() { return onProjections; },
    get onHistoryLease() { return onHistoryLease; },
  };
  const composer = {
    get language() { return language; },
    get canUpload() { return Boolean(commandContext?.get?.('fileUpload')); },
    get fileDrag() { return commandContext?.get?.('fileDrag'); },
    readCatalog: () => remote().modelCatalog(),
    selectModel: choice => remote().selectModel({sessionId:id, ...choice}),
  };
  // With a `sessions` service, its controller snapshot supplies the subagent / removed facts.
  const controller = context?.get?.('sessions')?.binding?.(id)?.session;
  // The composer block the `conversation` service's registry holds for this Session refuses quote insertion.
  const composerBlock = () => context?.get?.('conversation')?.blocks?.storeFor(id).getSnapshot();
  const shared = createConversationSession({sessionId:id, draft:remote() ? untrack(() => draft) : undefined, session:remote, composer, transcript,
    controller, composerBlock});
  onDestroy(shared.publish());

  const slots = context?.get?.('slots');
  const host = slots?.hostFace?.();
  // The explicit Session binding every conversation slot entry renders with.
  const scope = host ? context.plugin({name:'conversation session', apply() {}}) : undefined;
  onDestroy(() => { void scope?.dispose(); });
  const binding = scope && {
    key:id,
    ctx:scope.ctx,
    props:{sessionId:id, inputActions:shared.inputActions},
    hooks:{session:shared.session, input:shared.input},
    keyedHooks:{projection:key => shared.projection(key), access:action => accessSource(action)},
  };
  // The Session's `access` keyed hook, as the Session scope provides it (session-scope/index.js:350-355): the
  // remote-access answer for this Session resource. Without the remoteAccess service (the desktop shell does not
  // install it) the desktop Peer is the local Host's owner, and remoteAccess answers true for the owner
  // (remote-access/mount.js `source`); the direct composer reads the same answer.
  const OWNER = {getSnapshot:() => true, subscribe:() => () => {}};
  function accessSource(action) {
    const access = context.get?.('remoteAccess');
    return access === undefined ? OWNER : access.source('session', id, action);
  }

  const words = $derived(locales[language] ?? locales.en);
  const t = (key, values) => (words[key] ?? locales.en[key] ?? key)
    .replace(/\{(\w+)\}/g, (token, name) => values && name in values ? String(values[name]) : token);
  const running = $derived(snapshot(shared.running));
  const model = $derived(snapshot(shared.model));
  const notice = $derived(snapshot(shared.notice));
  const useSession = select => select(snapshot(shared.session));
  const useProjection = key => snapshot(shared.projection(key));
  // The direct composer's Session facts, as the registered bar reads them (ComposerBar.svelte, InputBar.tsx:64-70,
  // :89, :158-178): access answers, subagent mode, the queue and the plan projection.
  const accessAnswer = action => snapshot(accessSource(action));
  const plan = $derived(useProjection('plan'));
  const facts = $derived({
    promptDenied:accessAnswer('session/prompt') === false,
    cancelDenied:accessAnswer('session/cancel') === false,
    subagent:useSession(s => s.subagent) ?? null,
    queueLength:snapshot(shared.queue)?.length ?? 0,
    planActive:plan !== undefined && plan !== null && (plan.pending ? !plan.active : Boolean(plan.active)),
  });
</script>

{#snippet direct()}
  <SessionTranscript {...transcript} conversation={shared} />
  {#if shared.draft}
    <QueueDock {useSession} {useProjection} {t} updateQueue={(itemId, action) => shared.updateQueue(itemId, action)}
      notify={(level, text) => shared.notify(level, text)} loadImage={attachment => shared.loadImage(attachment)} />
    <SessionComposer draft={shared.draft} {language} {running} canUpload={composer.canUpload} fileDrag={composer.fileDrag}
      sessionId={id} keyboard={snapshot(shared.keyboardSource)} {notice}
      addFiles={(files, directories) => shared.addFiles(files, directories)} registerFileIntake={composerFileIntake()}
      toggleCommandMenu={shared.launcher() !== undefined ? selection => shared.toggleCommandMenu(selection) : undefined} {...facts}>
      {#snippet modelControls()}
        <ModelPicker {language} current={model} readCatalog={composer.readCatalog} selectModel={composer.selectModel}
          onSelected={choice => shared.setModel(choice)} />
      {/snippet}
    </SessionComposer>
  {/if}
{/snippet}

{#if host}
  <ConversationHost {host} {binding} inputProps={{variant:'main', phase:'active', hero:false, onWorkspaceSelected:async () => {}}} fallback={direct} />
{:else}{@render direct()}{/if}
