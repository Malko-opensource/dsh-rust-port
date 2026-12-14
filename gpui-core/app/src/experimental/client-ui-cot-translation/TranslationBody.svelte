<!-- Port of client-ui-cot-translation/src/client/TranslationBody.tsx: translated reasoning for one expanded reasoning
     body, retaining the complete original until a failed request is retried. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import FactoryOutlet from '../../FactoryOutlet.svelte';
  import { IconLoadingOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-cot-translation/src/client/Translation.module.css';
  import { ReasoningTranslation } from '../../client-modules/packages/experimental/client-ui-cot-translation/src/client/translation.js';
  let { text, running, translate, t, renderFactorySlot, usePreferences, useTranslationLocale, useTranslationLimit } = $props();
  const preferences = $derived(usePreferences(value => value));
  const locale = $derived(useTranslationLocale(value => value.active));
  const maxTextChars = $derived(useTranslationLimit(value => value));
  const targetLanguage = $derived(preferences.targetLanguage === 'auto' ? locale : preferences.targetLanguage);
  let state = $state.raw({ text: (() => text)(), pending: false, failed: false });
  let original = $state(false);
  let translation;
  $effect(() => {
    const controller = new ReasoningTranslation({ provider: preferences.provider, targetLanguage }, maxTextChars, translate,
      (next) => { state = next; });
    translation = controller;
    return () => { controller.dispose(); translation = undefined; };
  });
  $effect(() => {
    const next = text, live = running;
    void preferences.provider; void targetLanguage; void maxTextChars; void translate;
    translation?.update(next, live);
  });
  const labels = $derived({ code: { copyLabel: t('copy'), copiedLabel: t('copied'),
    toolbarLabels: { codeLabel: t('codeTitle'), wrapLabel: t('wrap'), unwrapLabel: t('unwrap') } }, footnotes: t('footnotes') });
  const showOriginal = $derived(original || state.failed);
  const actionLabel = $derived(t(showOriginal ? 'translation' : 'original'));
</script>
<div data-cot-translation="true" data-translation-state={state.failed ? 'failed' : state.pending ? 'pending' : 'ready'}
  data-translation-view={showOriginal ? 'original' : 'translated'}><div class={css.toolbar}><Button className={css.viewToggle} size="sm" variant="ghost" disabled={state.failed}
  onClick={() => { original = !showOriginal; }}>{actionLabel}</Button>{#if state.pending}<span role="status" aria-label={t('translating')}><IconLoadingOutlineRegular size={14} className={css.spinner} /></span>{/if}{#if state.failed}<span class={css.failure} role="status">{t('failed')}</span><Button size="sm" variant="ghost" onClick={() => { translation?.retry(); }}>{t('retry')}</Button>{/if}</div><FactoryOutlet request={renderFactorySlot('conversation.chat.reasoning.content', { text: showOriginal ? text : state.text, running, labels })} /></div>
