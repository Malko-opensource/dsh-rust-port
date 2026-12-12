<!-- The `conversation.composer.bar` entry (packages/client/ui-conversation/src/client/apply.ts:477-583, InputBar.tsx):
     the product composer body (SessionComposer) as the resident bar, hosting the InputBar child slots
     (contract/slots.ts:674-690, inputBarChildren) at their original positions. Owner props follow the
     ConversationContent occurrence (variant, occurrence, disabled/placeholder/workspace trigger, blocked). The draft,
     running state, notices, upload service and model seat come from the Session's shared conversation object
     (conversation-session.js); its input shell (composer/input/facade.js) is the bar's `keyboard` (apply.ts:504). -->
<script>
  import {readable} from 'svelte/store';
  import ForwardSlot from '../ForwardSlot.svelte';
  import SessionComposer from './SessionComposer.svelte';
  import ModelPicker from './ModelPicker.svelte';
  import {snapshot} from '../sidebar-snapshot.js';
  import {composerFileIntake, conversationSession} from './conversation-session.js';

  // `useAccess` and `useProjection` are the Session binding's keyed hooks (absent without a Session): a false access
  // answer withdraws Send or Stop, and the 'plan' projection picks the plan placeholder (InputBar.tsx:64-70, :89).
  let {renderSlot, renderSlotChain, t, sessionId, useSession, useInput, inputActions, variant, disabled: inert = false, blocked, placeholder,
    workspacePickerOpen = false, onRequestWorkspace, useAccess, useProjection, useMenuLauncher, occurrence = 'main',
    registerFileIntake} = $props();
  const INERT_DRAFT = Object.assign(readable({text:'', attachments:[], uploads:{}, sending:false, stopping:false, error:''}),
    {setText() {}, add() {}, remove() {}, retry() {}, send() {}, stop() {}});
  const shared = $derived(sessionId === undefined ? undefined : conversationSession(sessionId));
  const input = $derived(useInput(s => s));
  const running = $derived(useSession(s => s.running) ?? false);
  const removed = $derived(useSession(s => s.removed) ?? false);
  const subagent = $derived(useSession(s => s.subagent) ?? null);
  const promptDenied = $derived(useAccess?.('session/prompt') === false);
  const cancelDenied = $derived(useAccess?.('session/cancel') === false);
  // The `menuLauncher` hook (apply.ts:579): its 'command' source open; without an input-trigger launcher it stays closed.
  const commandMenuOpen = $derived(Boolean(useMenuLauncher?.(source => source === 'command')));
  const uploadDenied = $derived(useAccess?.('fileUploads/upload') === false);
  const hasGoal = $derived(Boolean(useProjection?.('goal', goal => goal != null)));
  const imageLimits = $derived(useProjection?.('imageLimits'));
  // The Session's current input shell (a released binding's shell is replaced; the bar follows).
  const keyboard = $derived(snapshot(shared?.keyboardSource));
  const planActive = $derived(Boolean(useProjection?.('plan', plan => plan !== undefined && (plan.pending ? !plan.active : plan.active))));
  const live = $derived(input !== undefined && inputActions !== undefined);
  const locked = $derived(removed || inert || !live || blocked !== undefined);
  const modelSeatLocked = $derived(removed || inert || !live);
  // InputBar.tsx:173: the inert bar is the Workspace picker trigger while an owner asks for one.
  const workspaceTrigger = $derived(inert && !removed && onRequestWorkspace !== undefined
    ? {open:workspacePickerOpen, request:() => onRequestWorkspace()} : undefined);
  const notice = $derived(snapshot(shared?.notice));
  const model = $derived(snapshot(shared?.model));
  const composer = $derived(shared?.composer);
  const owned = $derived(sessionId !== undefined);
  const regions = $derived({
    overlay:owned ? overlay : undefined,
    attachments,
    permission:owned ? permission : undefined,
    plan:owned ? plan : undefined,
    left:owned && input !== undefined ? left : undefined,
    right:owned && input !== undefined ? right : undefined,
    model:owned ? modelSeat : undefined,
    activity:owned && input !== undefined ? activity : undefined,
    dock:variant === 'composer' && input !== undefined && owned ? dock : undefined,
  });
</script>

{#snippet overlay()}<ForwardSlot request={renderSlot('conversation.input.overlay', {})} />{/snippet}
{#snippet attachments(owner)}<ForwardSlot request={renderSlot('conversation.input.attachments', owner)} />{/snippet}
{#snippet permission()}<ForwardSlot request={renderSlot('conversation.input.permission', {locked})} />{/snippet}
{#snippet plan()}<ForwardSlot request={renderSlot('conversation.input.plan', {locked})} />{/snippet}
{#snippet left()}<ForwardSlot request={renderSlot('conversation.input.left', {})} />{/snippet}
{#snippet right()}<ForwardSlot request={renderSlot('conversation.input.right', {})} />{/snippet}
{#snippet picker()}
  {#if composer?.readCatalog}
    <ModelPicker language={composer.language} current={model} readCatalog={composer.readCatalog}
      selectModel={choice => composer.selectModel(choice)} onSelected={choice => shared.setModel(choice)} />
  {/if}
{/snippet}
{#snippet modelSeat()}<ForwardSlot request={renderSlot('conversation.input.model', {locked:modelSeatLocked})} fallback={picker} />{/snippet}
{#snippet activity(onActiveChange)}<ForwardSlot request={renderSlot('conversation.input.activity', {locked, onActiveChange})} />{/snippet}
{#snippet dock()}<ForwardSlot request={renderSlot('conversation.composer.dock', {})} />{/snippet}
<SessionComposer draft={shared?.draft ?? INERT_DRAFT} language={composer?.language ?? 'en'} {t} {running} {sessionId} {regions} {notice}
  {locked} blocked={blocked !== undefined} {placeholder} {workspaceTrigger} {promptDenied} {cancelDenied} {subagent} {planActive} {commandMenuOpen}
  queueLength={input?.queue?.length ?? 0}
  canUpload={!locked && Boolean(composer?.canUpload)} fileDrag={composer?.fileDrag} {keyboard} {imageLimits} {uploadDenied} {hasGoal}
  addFiles={shared === undefined ? undefined : (files, directories) => shared.addFiles(files, directories)} {occurrence}
  registerFileIntake={registerFileIntake ?? composerFileIntake()} {useProjection}
  toggleCommandMenu={shared?.launcher() !== undefined ? selection => shared.toggleCommandMenu(selection) : undefined}
  {renderSlotChain} />
