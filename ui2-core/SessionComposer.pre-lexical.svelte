<script>
  import ComposerAttachments from '../attachments/ComposerAttachments.svelte';
  import DocumentPortal from '../primitives/DocumentPortal.svelte';
  import Toast from '../primitives/Toast.svelte';
  import {untrack} from 'svelte';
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
  // and the composer dock after the card (:602-605; the ContextMeter beside it is not ported). While the activity reports active, `.tools` and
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
  let {draft, language, fileDrag, imageLimits, canUpload, running, modelControls, regions, t: seat, sessionId, attachEditor,
    notice, locked = false, blocked = false, placeholder, workspaceTrigger, promptDenied = false, cancelDenied = false,
    subagent = null, queueLength = 0, planActive = false, commandMenuOpen = false, steerQueue, triggers, attachFilePicker,
    submitDraft} = $props();
  // A '/' line being adjudicated or a claim being submitted freezes the editor as a send does (machine.ts phases).
  const frozen = $derived($draft.sending || ($draft.commandPhase ?? null) !== null);
  // `triggers` is the Session's input-trigger face (conversation-session.js): the editor feeds the controller its text
  // and caret after every edit or caret move, and the menu keys go to its arbitration first (keymap.ts). With a
  // controller the add button is the command launcher (InputBar.tsx:510-521) and file picking is the 'file' command;
  // without one the add button picks files, as before.
  const launcher = $derived(triggers?.available() === true);
  let picker = $state();
  let activity = $state(false);
  $effect.pre(() => { void sessionId; activity = false; });
  const words = $derived(locales[language] ?? locales.en);
  const own = (key, values) => (words[key] ?? locales.en[key] ?? key)
    .replace(/\{(\w+)\}/g, (token, name) => values && name in values ? String(values[name]) : token);
  const t = $derived(seat ?? own);
  const canAttach = $derived(canUpload && !$draft.sending && !locked);
  const editorDisabled = $derived(locked && workspaceTrigger === undefined);
  const hasContent = $derived($draft.text.trim() !== '' || $draft.attachments.length > 0);
  // InputBar.tsx:103-108: every file and every staged image holds the send; an image without an upload sends inline.
  const uploadsPending = $derived($draft.attachments.some(item => (item.kind === 'file' || $draft.uploads[item.id] !== undefined)
    && $draft.uploads[item.id]?.status !== 'ready'));
  const canSend = $derived(!locked && !frozen && hasContent && !uploadsPending);
  const steeringAvailable = $derived(subagent === null || subagent?.address?.mode === 'continuable');
  // InputBar.tsx:177-178: an open command launcher (`commandMenuOpen`) suppresses the whole-queue steer hint.
  const canSteerQueue = $derived(!locked && !$draft.sending && !commandMenuOpen && !hasContent && running && steeringAvailable
    && queueLength > 0);
  // InputBar.tsx:431-438: the steer hint outranks the plan placeholder.
  const placeholderText = $derived(placeholder ?? (locked ? t('placeholder.unavailable')
    : canSteerQueue ? t('placeholder.steerQueue') : planActive ? t('placeholder.plan') : t('placeholder.default')));
  const primaryStops = $derived(running && steeringAvailable && !$draft.sending && (!hasContent || blocked));
  const interruptible = $derived(running && steeringAvailable && $draft.sending);
  const primaryMode = $derived(resolveSubmitMode(DEFAULT_BUSY_ENTER_BEHAVIOR, running, 'enter', steeringAvailable));
  const plainMessageDraft = $derived(hasContent && $draft.text !== '' && !$draft.text.trimStart().startsWith('/'));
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

  function add(files, directories) {
    if (!canAttach) return;
    if (directories?.size) {
      showToast(t('attachment.pathUnavailable'));
      return;
    }
    draft.add([...files]);
  }

  function pick(event) {
    add(event.currentTarget.files ?? []);
    event.currentTarget.value = '';
  }

  function send(mode) {
    if (!canSend) return;
    // With the Session's shared object the submission goes through its input machine (claims, '/' adjudication,
    // reference serialization); otherwise the draft sends as before.
    if (submitDraft !== undefined) void submitDraft(mode);
    else void draft.send(mode);
  }

  function stop() {
    if (cancelDenied) return;
    void draft.stop();
  }

  function submit(event) {
    event.preventDefault();
    if (primaryStops) stop();
    else send(primaryMode);
  }

  const ARBITRATED = {ArrowUp:'up', ArrowDown:'down'};
  const CARET_KEYS = new Set(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown']);
  function keydown(event) {
    if (workspaceTrigger !== undefined) {
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        workspaceTrigger.request();
      }
      return;
    }
    const composing = isComposingEvent(event);
    // keymap.ts:242-249, :294-297: an open menu takes the arrows and Tab (Shift+Tab leaves it); a passed key keeps its
    // native meaning (caret motion, focus traversal).
    const arrow = event.key === 'Tab' ? (event.shiftKey ? 'tabBack' : 'tab') : ARBITRATED[event.key];
    if (arrow !== undefined) {
      if (triggers !== undefined && triggers.arbitrate(arrow, composing) !== 'pass') event.preventDefault();
      return;
    }
    // keymap.ts:299-307: Escape closes the command popup, then the menu consumes it while open.
    if (event.key === 'Escape') {
      triggers?.dismissPopup();
      if (triggers !== undefined && triggers.arbitrate('escape', composing) === 'consumed') event.preventDefault();
      return;
    }
    // The command token is atomic as the chip is: Backspace right after it or Delete before it removes it whole and
    // releases the claim.
    if ((event.key === 'Backspace' || event.key === 'Delete') && !composing && triggers !== undefined
      && event.currentTarget.selectionStart === event.currentTarget.selectionEnd
      && triggers.deleteCommandToken(event.currentTarget.selectionStart, event.key === 'Backspace' ? 'backward' : 'forward')) {
      event.preventDefault();
      return;
    }
    // keymap.ts:308-316: Space settles a just-typed leading token when a source claims it.
    if (event.key === ' ') {
      if (!composing && triggers !== undefined && triggers.space()) event.preventDefault();
      return;
    }
    if (event.key !== 'Enter') return;
    // keymap.ts:318-336: Alt/AltGraph, Ctrl+Cmd and Shift with Ctrl/Cmd neither send nor break the line; plain
    // Shift+Enter keeps its line break; the IME owns a composing Enter; a held-down Enter does not repeat the send.
    if (event.altKey || event.getModifierState?.('AltGraph') || (event.ctrlKey && event.metaKey)
      || (event.shiftKey && (event.ctrlKey || event.metaKey))) {
      event.preventDefault();
      return;
    }
    if (composing || event.shiftKey) return;
    // keymap.ts:328-332: an open menu picks its highlight (or holds the key while it refines); no highlight passes.
    if (triggers !== undefined && triggers.arbitrate('enter', false) !== 'pass') {
      event.preventDefault();
      return;
    }
    event.preventDefault();
    if (event.repeat) return;
    const gesture = event.ctrlKey || event.metaKey ? 'accelerated' : 'enter';
    // view-binding.ts:147-152: the empty-draft accelerated Enter steers every queued message into the running Turn
    // (the Session object's steerQueue, input/hub.ts:388) instead of submitting the empty draft.
    if (gesture === 'accelerated' && canSteerQueue) {
      void steerQueue?.();
      return;
    }
    send(resolveSubmitMode(DEFAULT_BUSY_ENTER_BEHAVIOR, running, gesture, steeringAvailable));
  }

  // The editor's update listener (facade.ts:245-262): after an edit or a caret move the trigger re-tracks.
  function keyup(event) { if (CARET_KEYS.has(event.key)) triggers?.track(); }
  // reference-activation.ts: a primary single click at a collapsed caret on a reference opens its preview.
  function clicked(event) {
    const element = event.currentTarget;
    if (triggers !== undefined && event.button === 0 && event.detail <= 1 && element.selectionStart === element.selectionEnd) {
      triggers.activate(element.selectionStart);
    }
    triggers?.track();
  }
  // The edit the textarea is about to apply (beforeinput): its replaced range of the current text, so reference
  // occurrences follow the edit the user made, not a guess from the resulting text (projection.ts keeps chip identity).
  let pendingRegion;
  function beforeEdit(event) {
    const element = event.currentTarget;
    const start = element.selectionStart ?? 0, end = element.selectionEnd ?? start;
    const type = event.inputType ?? '';
    // An undo or redo restores an earlier document, references included (draft-pool.js history).
    if (type === 'historyUndo' || type === 'historyRedo') {
      pendingRegion = {history:true, redo:type === 'historyRedo', before:element.value};
      return;
    }
    // A collapsed delete removes before (backward) or after (forward) the caret; the length comes from the result.
    pendingRegion = {start, end, collapsedDelete:start === end && type.startsWith('delete')
      ? (type.includes('Backward') ? 'backward' : 'forward') : undefined, before:element.value};
  }
  function regionOf(previous, next) {
    const region = pendingRegion;
    pendingRegion = undefined;
    if (region === undefined || region.before !== previous) return undefined;
    if (region.history) return {history:true, redo:region.redo};
    if (region.collapsedDelete === undefined) return {start:region.start, end:region.end};
    const removed = previous.length - next.length;
    return region.collapsedDelete === 'backward' ? {start:region.start - removed, end:region.start}
      : {start:region.start, end:region.start + removed};
  }
  function edited(event) {
    if (locked) return;
    const next = event.currentTarget.value;
    draft.setText(next, regionOf($draft.text, next));
    triggers?.track();
  }
  // keymap.ts:56-60: an Enter that closes an IME composition is not a key gesture: isComposing, keyCode 229, or the
  // short interval after compositionend in which Safari delivers it.
  let composingNow = false;
  let composingUntil = 0;
  const recentlyComposing = () => composingNow || Date.now() < composingUntil;
  const isComposingEvent = event => event.isComposing || event.keyCode === 229 || recentlyComposing();
  function toggleCommandMenu() {
    // InputBar.tsx:350-358: the menu is a combobox over the editor, so the keyboard goes there first.
    textarea?.focus({preventScroll:true});
    triggers?.toggleCommandMenu();
  }
  let textarea = $state();
  $effect(() => attachFilePicker?.({open:() => picker?.click(), accepts:() => canAttach}));

  function editor(element) {
    textarea = element;
    const release = attachEditor?.(element);
    return {destroy() { release?.(); }};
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
    <div class={css.scroll}>
      {#if regions}
        <textarea class={[css.input, editorDisabled && css.inputDisabled]} rows="2" placeholder={placeholderText}
          aria-label={workspaceTrigger ? t('hero.chooseWorkspace') : placeholderText} aria-disabled={editorDisabled || undefined}
          role={workspaceTrigger ? 'combobox' : undefined} aria-haspopup={workspaceTrigger ? 'menu' : undefined} aria-expanded={workspaceTrigger ? workspaceTrigger.open : undefined}
          readonly={frozen || locked} disabled={editorDisabled} value={$draft.text}
          onbeforeinput={beforeEdit} oninput={edited} oncompositionstart={() => { composingNow = true; }}
          oncompositionend={() => { composingNow = false; composingUntil = Date.now() + 10; }} onkeydown={keydown} onkeyup={keyup} onclick={clicked} use:editor></textarea>
      {:else}
        <textarea class={css.input} rows="2" placeholder={placeholderText} aria-label={placeholderText} readonly={frozen}
          value={$draft.text} onbeforeinput={beforeEdit} oninput={edited} oncompositionstart={() => { composingNow = true; }}
          oncompositionend={() => { composingNow = false; composingUntil = Date.now() + 10; }} onkeydown={keydown} onkeyup={keyup} onclick={clicked} use:editor></textarea>
      {/if}
    </div>
    <div class={css.row}>
      <div class={css.tools} hidden={regions ? activity : undefined}>
        {#if launcher}
          <button class={css.add} type="button" aria-label={t('input.commands')} aria-haspopup="listbox" aria-expanded={commandMenuOpen}
            disabled={locked} onmousedown={event => event.preventDefault()} onclick={toggleCommandMenu}>
            <IconPlusOutlineRegular size={16} />
          </button>
        {:else}
          <button class={css.add} type="button" aria-label={t('input.file')} disabled={!canAttach} onclick={() => picker?.click()}>
            <IconPlusOutlineRegular size={16} />
          </button>
        {/if}
        <input type="file" bind:this={picker} onchange={pick} multiple hidden />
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
          aria-busy={$draft.sending} data-sending={$draft.sending ? '' : undefined} aria-label={t(primaryLabel)}>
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
  {#if regions}<div class={css.dock} data-composer-dock="true">{@render regions.dock?.()}</div>{/if}
</form>

<style>
  textarea { display:block; width:100%; border:0; background:transparent; color:inherit; font:inherit; resize:vertical; box-sizing:border-box; }
</style>
