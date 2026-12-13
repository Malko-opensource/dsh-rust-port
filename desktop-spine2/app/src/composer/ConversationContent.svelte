<!-- Port of ConversationContent (packages/client/ui-conversation/src/client/skeleton/ConversationContent.tsx): the
     `conversation.content` Factory definition. The body holds the hero frame around the scroll body (the caller's
     `views` local slot, default the strict `conversation.session` slot, and the composer seat) and the caller's
     `widthControls`. The seat renders the `conversation.composer` chain with the composer stack as its overlay
     fallback: the hero chrome and workspace row while `hero`, the `conversation.input.dock` list over the InputZone,
     and the resident `conversation.composer.bar`. The seat publishes --dsh-composer-height and
     --dsh-conversation-viewport-height on the scroll body and --dsh-conversation-viewport-width on the body. Standard
     hooks the running product may lack (sessions list, session status, workspaces) read as absent. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import HeroShell from './HeroShell.svelte';
  import WorkspaceChip from './WorkspaceChip.svelte';
  import ConversationSessionView from './ConversationSessionView.svelte';
  import NoConversationWidthControls from './NoConversationWidthControls.svelte';
  import {workspaceTitleOf} from '../ported/packages/util/workspace-path/src/index.ts';
  import {workspaceDisplayTitle} from '../../../upstream/default-workspace.ts';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/ConversationRoot.module.css';

  let props = $props();
  const sessionId = $derived(props.sessionId);
  const phase = $derived(props.phase);
  const hero = $derived(props.hero);
  const t = $derived(props.t);
  const absent = select => select(undefined);
  const session = $derived(props.useSession(snapshot => snapshot));
  const Views = $derived(props.useFactorySlot('views', ConversationSessionView));
  const WidthControls = $derived(props.useFactorySlot('widthControls', NoConversationWidthControls));
  let body = $state(null);
  const pendingInteraction = $derived((props.useSessionStatus ?? absent)(snapshot =>
    sessionId === undefined ? undefined : snapshot?.get(sessionId)?.pendingInteraction));
  const inputState = $derived(props.useInput(s => s));
  const cwd = $derived((props.useSessions ?? absent)(s => sessionId === undefined ? undefined : s?.byId[sessionId]?.cwd));
  const workspaces = $derived((props.useWorkspaces ?? absent)(s => s) ?? {items:[], phase:'loading'});
  const composerBlock = $derived(props.useComposerBlock(block => block));

  let pickerOpen = $state(false);
  let pendingWorkspaceId = $state(undefined);
  const pickerAnchor = {current:null};

  /** The seat's live measurements (ConversationContent.tsx:55-80), observed for the seat's lifetime. */
  function seatResize(seat) {
    const scroller = seat.parentElement;
    if (scroller === null) return;
    const content = scroller.closest('[data-conversation-content]');
    if (content === null || typeof ResizeObserver !== 'function') return;
    let width;
    const observer = new ResizeObserver(() => {
      scroller.style.setProperty('--dsh-composer-height', `${seat.offsetHeight}px`);
      scroller.style.setProperty('--dsh-conversation-viewport-height', `${scroller.clientHeight}px`);
      if (scroller.clientWidth === width) return;
      width = scroller.clientWidth;
      content.style.setProperty('--dsh-conversation-viewport-width', `${width}px`);
    });
    observer.observe(seat);
    observer.observe(scroller, {box:'border-box'});
    return {destroy() { observer.disconnect(); }};
  }

  const sessionWorkspace = $derived(sessionId === undefined
    ? undefined : workspaces.items.find(workspace => workspace.sessionIds?.includes(sessionId)));
  const pendingWorkspace = $derived(workspaces.items.find(workspace => workspace.workspaceId === pendingWorkspaceId));

  $effect(() => {
    if (pendingWorkspaceId === undefined) return;
    if (sessionWorkspace?.workspaceId === pendingWorkspaceId
      || (workspaces.phase === 'ready' && pendingWorkspace === undefined)) pendingWorkspaceId = undefined;
  });

  const zone = $derived(session === undefined || inputState === undefined ? undefined : {session, input:inputState});
  const workspaceLabel = path => { const base = workspaceTitleOf(path); return base !== '' ? base : path; };
  const storedChipTitle = $derived(pendingWorkspace?.title
    ?? (sessionId === undefined
      ? undefined
      : sessionWorkspace?.title
        ?? (workspaces.phase === 'ready' || cwd === undefined || cwd === '' ? undefined : workspaceLabel(cwd))));
  const chipTitle = $derived(storedChipTitle === undefined ? undefined : workspaceDisplayTitle(storedChipTitle, t('workspace.defaultName')));

  const inert = $derived(sessionId === undefined || (hero && chipTitle === undefined));
  const blocked = $derived(!inert && composerBlock !== undefined);
  const inputBar = $derived(props.renderSlot('conversation.composer.bar', {
    variant:hero ? 'hero' : 'composer',
    occurrence:props.variant,
    ...(inert
      ? {disabled:true, placeholder:t('placeholder.workspace'), workspacePickerOpen:pickerOpen, onRequestWorkspace:() => { pickerOpen = true; }}
      : blocked ? {blocked:composerBlock, placeholder:composerBlock.reason} : hero ? {placeholder:t('placeholder.hero')} : {}),
  }));
  const workspaceRequest = $derived(props.renderSlot('conversation.hero.workspace', {
    open:pickerOpen,
    anchorRef:pickerAnchor,
    selectedId:pendingWorkspaceId ?? sessionWorkspace?.workspaceId,
    onPick:workspaceId => {
      pickerOpen = false;
      pendingWorkspaceId = workspaceId;
      void props.onWorkspaceSelected(workspaceId, props.moveDraft).catch(() => {
        if (pendingWorkspaceId === workspaceId) pendingWorkspaceId = undefined;
      });
    },
    onClose:() => { pickerOpen = false; },
  }));
  const dockRequest = $derived(zone === undefined ? undefined : props.renderSlot('conversation.input.dock', zone));
  const composer = $derived(props.renderSlotChain('conversation.composer', {sessionId, session, pendingInteraction},
    {fallback:composerBar, fallbackOnly:sessionId === undefined, overlay:true}));
  const frame = $derived(props.renderSlot('conversation.hero.frame', {hero:hero && props.variant !== 'embedded'}, {children:scrollBody}));
</script>

{#snippet composerBar()}
  <div class={[css.composerStack, hero && css.composerHero]}>{#if hero}<HeroShell {t} renderSlot={props.renderSlot} headline={props.headline} /><div
    class={css.heroWorkspaceRow}><WorkspaceChip buttonRef={pickerAnchor} label={chipTitle} menuOpen={pickerOpen} onClick={() => { pickerOpen = !pickerOpen; }} {t}
    /><ForwardSlot request={workspaceRequest} /><ForwardSlot request={props.renderSlot('conversation.hero.agentPreset', {})}
    />{#if sessionId !== undefined}<div class={css.heroOptions}><ForwardSlot request={props.renderSlot('conversation.hero.options', {})} /></div>{/if}</div>{/if}{#if dockRequest !== undefined}<ForwardSlot
    request={dockRequest} />{/if}<ForwardSlot request={inputBar} /></div>
{/snippet}
{#snippet scrollBody()}
  <div class={css.scrollBody} data-conversation-scroll="">{#if sessionId !== undefined}<Views />{/if}<div class={css.composerSeat}
    data-composer-seat="" data-conversation-region="composer" use:seatResize><ForwardSlot request={composer} /></div></div>
{/snippet}
<div bind:this={body} class={[css.body, props.variant === 'embedded' && css.embeddedBody]} data-conversation-content=""
  data-conversation-session={sessionId} data-conversation-region="chat" data-content-phase={phase}><ForwardSlot
  request={frame} /><WidthControls container={body} {phase} /></div>
