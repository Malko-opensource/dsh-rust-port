<script>
  import ComposerAttachments from '../attachments/ComposerAttachments.svelte';
  import DocumentPortal from '../primitives/DocumentPortal.svelte';
  import Toast from '../primitives/Toast.svelte';
  import {untrack} from 'svelte';
  import DraftEditor from './input/editor/DraftEditor.svelte';
  import ContextMeter from './ContextMeter.svelte';
  import {focusDraftEditor, installDraftFilePicker, installDraftKeyboardDismissal, installDraftKeymap, installDraftWheel,
    keepDraftFocus, revealDraftSelection} from './input/editor/view-binding.js';
  import {snapshot} from '../sidebar-snapshot.js';
  import {IconWarningOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {IconPlusOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import * as locales from '../ported/packages/client/ui-conversation/src/client/locales.ts';
  import {attachmentErrorText, imageSizeText} from '../client-modules/packages/client/ui-conversation/src/client/image-labels.js';
  import {DEFAULT_BUSY_ENTER_BEHAVIOR, resolveSubmitMode} from '../client-modules/packages/client/ui-conversation/src/client/input/submission-policy.js';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/InputBar.module.css';

  // `regions` (set only when this body is the `conversation.composer.bar` slot entry, ComposerBar.svelte) hosts the
  // InputBar child slots at the original positions (skeleton/InputBar.tsx:441-607): the overlay anchor first in the
  // card (:470-472), the attachment rail (:474), permission/plan modes and the left list in `.tools` (:534-540), the
  // right list and the model seat in `.standardControls` (:543-548), the activity seat in `.trailing` (:549-551),
  // and the composer dock after the card (:602-606) with the ContextMeter beside its plugins while no activity shows. While the activity reports active, `.tools` and
  // `.standardControls` are hidden and the trailing cluster expands (:510, :542-543). Without `regions` the composer
  // renders today's product markup.
  // As the bar entry it also takes the InputBar lock (`locked`: removed, inert, absent input, or `blocked`), the owner
  // placeholder and the no-Session Workspace trigger (`workspaceTrigger` {open, request}), as InputBar.tsx:159-175 and
  // :431-438, :464-467, :499-503 use them: a locked bar neither edits, attaches nor submits; the trigger bar opens the
  // Workspace picker from the card click or Enter/Space on the editor.
  // Session facts (InputBar.tsx:64-70, :89, :158-178, :379-438): `promptDenied` / `cancelDenied` (the Session access
  // answers false) withdraw Send / Stop instead of disabling them; `subagent` (SessionSnapshot.subagent) withholds
  // steering and Stop from a non-continuable subagent child; `queueLength` and `planActive` pick the steer-queue and
  // plan placeholders; `commandMenuOpen` is the Session's command launcher state (absent launcher: closed).
  // `keyboard` is the Session's input shell (input/facade.ts SessionInputShell, apply.ts:504): its Lexical editor is the
  // text surface (DraftEditor), its keymap face takes the gestures (view-binding.ts installDraftKeymap) and its state is
  // the draft (InputState). `toggleCommandMenu` opens the command source over the caret (apply.ts:558-568); without
  // it the add button picks files.
  let {draft, keyboard, language, fileDrag, imageLimits, canUpload, running, modelControls, regions, t: seat, sessionId,
    notice, locked = false, blocked = false, placeholder, workspaceTrigger, promptDenied = false, cancelDenied = false,
    subagent = null, queueLength = 0, planActive = false, commandMenuOpen = false, toggleCommandMenu, renderSlotChain,
    addFiles, registerFileIntake, occurrence = 'main', hasGoal = false, uploadDenied = false, useProjection} = $props();
  const inputState = $derived(snapshot(keyboard?.state));
  const editor = $derived(keyboard?.editor ?? null);
  const draftText = $derived(inputState?.draft ?? '');
  const phase = $derived(inputState?.phase ?? 'plain');
  // A '/' line being adjudicated, a claim being submitted or a message being sent freezes the editor (machine.ts).
  const frozen = $derived(phase === 'adjudicating' || phase === 'submitting' || phase === 'sending');
  const editable = $derived(keyboard !== undefined && !locked && !frozen);
  // InputBar.tsx:412-414: a claim shows while its token still opens the draft (claimed, or submitting).
  const claimActive = $derived((phase === 'claimed' || phase === 'submitting') && inputState?.claim !== undefined
    && draftText.startsWith(inputState.claim.token));
  let picker = $state();
  let activity = $state(false);
  $effect.pre(() => { void sessionId; activity = false; });
  const words = $derived(locales[language] ?? locales.en);
  const own = (key, values) => (words[key] ?? locales.en[key] ?? key)
    .replace(/\{(\w+)\}/g, (token, name) => values && name in values ? String(values[name]) : token);
  const t = $derived(seat ?? own);
  const continuable = $derived(subagent?.address?.mode === 'continuable');
  // InputBar.tsx:281 canAcceptDrop. Uploads without the upload service are refused by addFiles; path chips are not
  // uploads, so the service is not part of the gate.
  const canAttach = $derived(!uploadDenied && (subagent === null || continuable) && !locked && !frozen
    && addFiles !== undefined);
  const editorDisabled = $derived(locked && workspaceTrigger === undefined);
  const hasContent = $derived(draftText.trim() !== '' || $draft.attachments.length > 0);
  // InputBar.tsx:103-108: every file and every staged image holds the send; an image without an upload sends inline.
  const uploadsPending = $derived($draft.attachments.some(item => (item.kind === 'file' || $draft.uploads[item.id] !== undefined)
    && $draft.uploads[item.id]?.status !== 'ready'));
  const canSend = $derived(!locked && !frozen && hasContent && !uploadsPending);
  const steeringAvailable = $derived(subagent === null || subagent?.address?.mode === 'continuable');
  // InputBar.tsx:177-178: an open command launcher (`commandMenuOpen`) suppresses the whole-queue steer hint.
  const canSteerQueue = $derived(!locked && !frozen && !commandMenuOpen && !hasContent && running && steeringAvailable
    && queueLength > 0);
  // InputBar.tsx:431-438: the steer hint outranks the plan placeholder.
  const placeholderText = $derived(placeholder ?? (locked ? t('placeholder.unavailable')
    : canSteerQueue ? t('placeholder.steerQueue') : planActive ? t('placeholder.plan') : t('placeholder.default')));
  const primaryStops = $derived(running && steeringAvailable && !frozen && (!hasContent || blocked));
  const interruptible = $derived(running && steeringAvailable && $draft.sending);
  const primaryMode = $derived(resolveSubmitMode(DEFAULT_BUSY_ENTER_BEHAVIOR, running, 'enter', steeringAvailable));
  const plainMessageDraft = $derived(hasContent && draftText !== '' && !draftText.trimStart().startsWith('/') && !claimActive);
  const primaryLabel = $derived(primaryStops ? 'input.stop' : $draft.sending ? 'input.sending'
    : running && steeringAvailable && !locked && !uploadsPending && plainMessageDraft
      ? (primaryMode === 'steer' ? 'input.send.steer' : 'input.send.queue') : 'input.send');
  const primaryShown = $derived(primaryStops ? !cancelDenied : !promptDenied);
  const dropLimits = $derived(imageLimits === undefined ? undefined : {
    count:imageLimits.maxImagesPerMessage,
    size:imageSizeText(imageLimits.maxImageBytes),
  });
  const preview = () => DocumentPortal;
  const readDrag = transfer => fileDrag?.read(transfer);
  // Error notices (queue failures, detached results) are a transient Toast keyed by the notice seq, as InputBar.tsx:109-
  // 119, :146-148 and :443-449 show them: each one holds then fades and is dismissed, and an equal repeated notice
  // restarts the cycle.
  // Prompt failures announce the same way (InputBar.tsx:120-145): writer contention has its own copy, an attachment
  // refusal names its reason, others show message and code. The draft keeps an unresolved failure, so a remounted
  // composer announces it once more. Image-intake rejections toast too.
  let toast = $state.raw(null);
  let toastSeq = 0;
  const showToast = text => { toast = {seq:++toastSeq, text}; };
  let card = $state(null);
  $effect.pre(() => {
    const value = notice;
    if (value?.level === 'error') untrack(() => showToast(value.text));
  });
  // The failure identity this mount announced: edits republish the draft with the same failure, which must not
  // restart the Toast (InputBar.tsx:135 keys its effect on promptError).
  let announced = null;
  $effect.pre(() => {
    const failure = $draft.failure;
    if (!failure || failure === announced) return;
    announced = failure;
    const {error} = failure;
    untrack(() => showToast(error.code === 'session/writer-held' ? t('error.sessionInUse')
      : error.code === 'session/attachment-invalid' || error.code === 'subagent/attachment-invalid'
        ? attachmentErrorText(t, error.details?.reason, imageLimits)
        : error.code === undefined ? error.message : `${error.message} (${error.code})`));
  });

  // InputBar.tsx:245-279 intake pre-check: a batch that would break a projected image limit is refused whole and
  // announced; a continuable subagent child takes images only; the rest goes to the Session's addFiles.
  const IMAGE_TYPES = ['image/png', 'image/jpeg', 'image/webp', 'image/gif'];
  function intakeFiles(files, directories) {
    files = [...files];
    if (uploadDenied || locked || frozen || (subagent !== null && !continuable) || addFiles === undefined || files.length === 0) return;
    const rejected = (() => {
      if (continuable && files.some(file => directories?.has(file) || !IMAGE_TYPES.includes(file.type))) return t('image.unsupportedType');
      if (imageLimits !== undefined) {
        const mediaTypes = imageLimits.mediaTypes ?? [];
        const images = files.filter(file => mediaTypes.includes(file.type));
        const imageAttachments = $draft.attachments.filter(item => item.kind === 'image');
        if (imageAttachments.length + images.length > imageLimits.maxImagesPerMessage) {
          return t('image.tooMany', {count:imageLimits.maxImagesPerMessage});
        }
        if (images.some(file => file.size > imageLimits.maxImageBytes)) {
          return t('image.fileTooLarge', {size:imageSizeText(imageLimits.maxImageBytes)});
        }
        const total = imageAttachments.reduce((sum, item) => sum + item.file.size, 0) + images.reduce((sum, file) => sum + file.size, 0);
        if (total > imageLimits.maxMessageImageBytes) return t('image.totalTooLarge', {size:imageSizeText(imageLimits.maxMessageImageBytes)});
      }
      return addFiles(files, directories);
    })();
    if (rejected !== null && rejected !== undefined) showToast(rejected);
  }
  const add = intakeFiles;

  function pick(event) {
    const picked = [...(event.currentTarget.files ?? [])];
    // Reset so picking the same file again re-fires the change event.
    event.currentTarget.value = '';
    if (picked.length > 0) intakeFiles(picked);
  }

  function stop() {
    if (cancelDenied) return;
    void draft.stop();
  }

  // InputBar.tsx:403-410: the primary button submits through the shell (or stops the running Turn).
  function submit(event) {
    event.preventDefault();
    if (primaryStops) { stop(); return; }
    if (!canSend || keyboard === undefined) return;
    keyboard.submit(primaryMode, 'click');
  }

  // The keymap and DOM bindings InputBar installs (view-binding.ts): the handlers read the live bar state through
  // `gate.current`.
  const uploadsHeldText = $derived.by(() => {
    const failed = $draft.attachments.map(item => $draft.uploads[item.id]).find(upload => upload?.status === 'error');
    return failed?.status !== 'error' ? t('file.stillUploading')
      : failed.reason === undefined ? t('file.uploadFailed') : attachmentErrorText(t, failed.reason, imageLimits);
  });
  const gate = {get current() {
    return {locked, machineBusy:frozen, canSteerQueue, running, steeringAvailable, busyEnter:DEFAULT_BUSY_ENTER_BEHAVIOR,
      intakeFiles:add, uploadsPending, uploadsHeldText, showToast, canAcceptDrop:canAttach};
  }};
  let scrollElement = $state(null);
  const scrollRef = {get current() { return scrollElement; }};
  const fileInputRef = {get current() { return picker ?? null; }};
  $effect(() => {
    if (editor === null || keyboard === undefined || workspaceTrigger !== undefined) return;
    return installDraftKeymap(editor, keyboard, gate);
  });
  $effect(() => {
    if (keyboard === undefined) return;
    return installDraftFilePicker(keyboard, gate, fileInputRef);
  });
  $effect(() => {
    if (editor === null) return;
    return installDraftKeyboardDismissal(editor, {get current() { return card; }});
  });
  $effect(() => { if (scrollElement !== null) return installDraftWheel(scrollRef); });
  const revealSelection = () => { revealDraftSelection(scrollRef); };
  // InputBar.tsx:350-358: the menu is a combobox over the editor, so the keyboard goes there first.
  function launchCommands() {
    if (keyboard === undefined) return;
    if (editor !== null) focusDraftEditor(editor, revealSelection);
    toggleCommandMenu?.(keyboard.caretSpan());
  }
  // InputBar.tsx:336-349: a press on the card outside the overlays, the scrollport and its controls moves the caret
  // back into the editor (a focused editor keeps its own caret).
  function onCardMouseDown(event) {
    if (!editable || editor === null || event.button !== 0 || event.defaultPrevented) return;
    const target = event.target;
    if (!event.currentTarget.contains(target)) return;
    if (target.closest?.('[data-composer-overlay]') !== null) return;
    if (scrollElement?.contains(target)) return;
    const control = target.closest?.('button, a, input, select, textarea, [role="button"], [contenteditable], [tabindex]');
    if (control != null && control !== event.currentTarget && event.currentTarget.contains(control)) return;
    event.preventDefault();
    if (document.activeElement !== editor.getRootElement()) focusDraftEditor(editor, revealSelection);
  }
  // InputBar.tsx:320-326: the composer's card joins the document paste router (non-editor file pastes).
  $effect(() => {
    if (card === null || registerFileIntake === undefined) return;
    return registerFileIntake({card, occurrence, accepts:() => canAttach, add:(files, directories) => { intakeFiles(files, directories); }});
  });
  // InputBar.tsx:415-429: the claim's ghost hint while its arguments are blank, the per-command translation first.
  const hint = $derived.by(() => {
    const claim = inputState?.claim;
    if (!claimActive || claim?.hint === undefined || draftText.slice(claim.token.length).trim() !== '') return null;
    const key = `hint.${claim.name === 'goal' && hasGoal ? 'goal.active' : claim.name}`;
    const translated = t(key);
    return translated !== key ? translated : claim.hint;
  });
  function workspaceKeyDown(event) {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      workspaceTrigger?.request();
    }
  }

  const attachmentOwner = $derived({attachments:$draft.attachments, canAcceptDrop:canAttach, onAddFiles:add,
    onRemoveAttachment:id => draft.remove(id), uploads:$draft.uploads, onRetryFile:id => draft.retry(id),
    uploadFailureText:reason => attachmentErrorText(t, reason, imageLimits), dropLimits});
</script>

{#snippet warning()}<IconWarningOutlineRegular />{/snippet}
<form class={css.root} onsubmit={submit}>
  {#if toast}{#key toast.seq}<Toast text={toast.text} icon={warning} anchor={card} onDone={() => { toast = null; }} />{/key}{/if}
  <!-- An informational notice stays as a status line above the card until the next notice (InputBar.tsx:451-455). -->
  {#if notice?.level === 'info'}<div class={css.notice} role="status">{notice.text}</div>{/if}
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div bind:this={card} class={[css.card, workspaceTrigger && css.cardWorkspaceTrigger]} data-composer-card="true"
    onclick={workspaceTrigger ? () => workspaceTrigger.request() : undefined}
    onmousedown={workspaceTrigger ? undefined : onCardMouseDown}
    onpointerdown={workspaceTrigger ? event => { event.stopPropagation(); } : undefined}>
    {#if regions}
      {#if regions.overlay}<div class={css.overlayAnchor} data-composer-overlay="true">{@render regions.overlay()}</div>{/if}
      {@render regions.attachments(attachmentOwner)}
    {:else}
      <ComposerAttachments attachments={$draft.attachments} uploads={$draft.uploads} canAcceptDrop={canAttach}
        onAddFiles={add} onRemoveAttachment={id => draft.remove(id)} onRetryFile={id => draft.retry(id)}
        uploadFailureText={reason => attachmentErrorText(t, reason, imageLimits)}
        readFileDrag={readDrag} useDocumentPortal={preview} {t} {dropLimits} />
    {/if}
    <DraftEditor classNames={css} {editor} bind:scrollElement {editable} {editorDisabled} {phase} {hint}
      placeholderText={placeholderText} ariaLabel={workspaceTrigger ? t('hero.chooseWorkspace') : placeholderText}
      workspaceTrigger={workspaceTrigger !== undefined} workspacePickerOpen={workspaceTrigger?.open ?? false}
      onWorkspaceKeyDown={workspaceKeyDown} showPlaceholder={draftText === '' && $draft.attachments.length === 0 && !claimActive}
      placeholderSessionId={editable && !canSteerQueue ? sessionId : undefined} {renderSlotChain} />
    <div class={css.row}>
      <div class={css.tools} hidden={regions ? activity : undefined}>
        {#if toggleCommandMenu !== undefined}
          <button class={css.add} type="button" aria-label={t('input.commands')} aria-haspopup="listbox" aria-expanded={commandMenuOpen}
            disabled={locked} onmousedown={event => keepDraftFocus(event, editor)} onclick={launchCommands}>
            <IconPlusOutlineRegular size={16} />
          </button>
        {:else}
          <button class={css.add} type="button" aria-label={t('input.file')} disabled={!canAttach} onclick={() => picker?.click()}>
            <IconPlusOutlineRegular size={16} />
          </button>
        {/if}
        <input type="file" bind:this={picker} onchange={pick} multiple accept={continuable ? IMAGE_TYPES.join(',') : undefined}
          disabled={!canAttach} hidden />
        {#if regions}
          <div class={css.modes}>{@render regions.permission?.()}{@render regions.plan?.()}</div>
          {@render regions.left?.()}
        {:else}
          {@render modelControls?.()}
        {/if}
      </div>
      <div class={regions && activity ? [css.trailing, css.trailingActive] : css.trailing}>
        {#if regions}
          <div class={css.standardControls} hidden={activity}>{@render regions.right?.()}{@render regions.model?.()}</div>
          {#if regions.activity}
            <div class={activity ? css.activityExpanded : css.activity}>{@render regions.activity(value => { activity = value; })}</div>
          {/if}
        {/if}
        {#if interruptible && !cancelDenied}
          <button class={css.primary} type="button" disabled={$draft.stopping} aria-label={t('input.stop')} onclick={stop}>
            <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><rect x="4" y="4" width="8" height="8" rx="1" fill="currentColor" /></svg>
          </button>
        {/if}
        {#if primaryShown}
        <button class={css.primary} type="submit" disabled={primaryStops ? $draft.stopping : !canSend}
          aria-busy={$draft.sending} data-sending={$draft.sending ? '' : undefined} aria-label={t(primaryLabel)}
          onmousedown={event => keepDraftFocus(event, editor)}>
          <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
            {#if primaryStops}
              <rect x="4" y="4" width="8" height="8" rx="1" fill="currentColor" />
            {:else}
              <path fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" d="M8 13V3m-4 4 4-4 4 4" />
            {/if}
          </svg>
        </button>
        {/if}
      </div>
    </div>
  </div>
  {#if regions}<div class={css.dock} data-composer-dock="true">{@render regions.dock?.()}{#if !activity && useProjection
    !== undefined}<ContextMeter {useProjection} {t} Portal={DocumentPortal} />{/if}</div>{/if}
</form>

<style>
</style>
