<script>
  import ComposerAttachments from '../attachments/ComposerAttachments.svelte';
  import DocumentPortal from '../primitives/DocumentPortal.svelte';
  import {IconPlusOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import * as locales from '../ported/packages/client/ui-conversation/src/client/locales.ts';
  import {attachmentErrorText, imageSizeText} from '../client-modules/packages/client/ui-conversation/src/client/image-labels.js';
  import {DEFAULT_BUSY_ENTER_BEHAVIOR, resolveSubmitMode} from '../client-modules/packages/client/ui-conversation/src/client/input/submission-policy.js';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/InputBar.module.css';

  let {draft, language, fileDrag, imageLimits, canUpload, running, modelControls} = $props();
  let picker = $state();
  let localError = $state('');
  const words = $derived(locales[language] ?? locales.en);
  const t = (key, values) => (words[key] ?? locales.en[key] ?? key)
    .replace(/\{(\w+)\}/g, (token, name) => values && name in values ? String(values[name]) : token);
  const canAttach = $derived(canUpload && !$draft.sending);
  const hasContent = $derived($draft.text.trim() !== '' || $draft.attachments.length > 0);
  const canSend = $derived(!$draft.sending && hasContent
    && $draft.attachments.every(item => $draft.uploads[item.id]?.status === 'ready'));
  const primaryStops = $derived(running && !hasContent && !$draft.sending);
  const primaryMode = $derived(resolveSubmitMode(DEFAULT_BUSY_ENTER_BEHAVIOR, running, 'enter', true));
  const primaryLabel = $derived(primaryStops ? 'input.stop' : $draft.sending ? 'input.sending'
    : running && canSend ? (primaryMode === 'steer' ? 'input.send.steer' : 'input.send.queue') : 'input.send');
  const dropLimits = $derived(imageLimits === undefined ? undefined : {
    count:imageLimits.maxImagesPerMessage,
    size:imageSizeText(imageLimits.maxImageBytes),
  });
  const preview = () => DocumentPortal;
  const readDrag = transfer => fileDrag?.read(transfer);

  function add(files, directories) {
    if (!canAttach) return;
    if (directories?.size) {
      localError = t('attachment.pathUnavailable');
      return;
    }
    localError = '';
    draft.add([...files]);
  }

  function pick(event) {
    add(event.currentTarget.files ?? []);
    event.currentTarget.value = '';
  }

  function send(mode) {
    if (!canSend) return;
    localError = '';
    void draft.send(mode);
  }

  function stop() {
    localError = '';
    void draft.stop();
  }

  function submit(event) {
    event.preventDefault();
    if (primaryStops) stop();
    else send(primaryMode);
  }

  function keydown(event) {
    if (event.isComposing || event.key !== 'Enter' || event.shiftKey) return;
    event.preventDefault();
    const gesture = event.ctrlKey || event.metaKey ? 'accelerated' : 'enter';
    send(resolveSubmitMode(DEFAULT_BUSY_ENTER_BEHAVIOR, running, gesture, true));
  }
</script>

<form class={css.root} onsubmit={submit}>
  {#if localError || $draft.error}<div class={css.notice} role="alert">{localError || $draft.error}</div>{/if}
  <div class={css.card} data-composer-card>
    <ComposerAttachments attachments={$draft.attachments} uploads={$draft.uploads} canAcceptDrop={canAttach}
      onAddFiles={add} onRemoveAttachment={id => draft.remove(id)} onRetryFile={id => draft.retry(id)}
      uploadFailureText={reason => attachmentErrorText(t, reason, imageLimits)}
      readFileDrag={readDrag} useDocumentPortal={preview} {t} {dropLimits} />
    <div class={css.scroll}>
      <textarea class={css.input} rows="2" aria-label={t('input.send')} readonly={$draft.sending}
        value={$draft.text} oninput={event => draft.setText(event.currentTarget.value)} onkeydown={keydown}></textarea>
    </div>
    <div class={css.row}>
      <div class={css.tools}>
        <button class={css.add} type="button" aria-label={t('input.file')} disabled={!canAttach} onclick={() => picker?.click()}>
          <IconPlusOutlineRegular size={16} />
        </button>
        <input type="file" bind:this={picker} onchange={pick} multiple hidden />
        {@render modelControls?.()}
      </div>
      <div class={css.trailing}>
        {#if running && $draft.sending}
          <button class={css.primary} type="button" disabled={$draft.stopping} aria-label={t('input.stop')} onclick={stop}>
            <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><rect x="4" y="4" width="8" height="8" rx="1" fill="currentColor" /></svg>
          </button>
        {/if}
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
      </div>
    </div>
  </div>
</form>

<style>
  textarea { display:block; width:100%; border:0; background:transparent; color:inherit; font:inherit; resize:vertical; box-sizing:border-box; }
</style>
