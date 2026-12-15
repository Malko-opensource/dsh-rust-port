<!-- Port of QuestionToolRow (packages/client/ui-tool/src/client/tool/components/QuestionToolRow.tsx): a question with
     its answer-panel entry point, its summary and optional expanded record. `openPanel` returns whether a panel was
     there to show; without one the button toggles the row instead. -->
<script>
  import {untrack} from 'svelte';
  import DisclosureRow from '../../primitives/DisclosureRow.svelte';
  import InspectButton from '../../primitives/InspectButton.svelte';
  import TextShimmer from '../../primitives/TextShimmer.svelte';
  import {IconQuestionOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {formatToolBody} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  import AskQuestionCard from './AskQuestionCard.svelte';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/components/ToolRow.module.css';
  import questionCss from '../../ported/packages/client/ui-tool/src/client/tool/components/QuestionToolRow.module.css';
  let {useDisclosure, t, summary, bodyRaw, output, askQuestion, state, inspect, openPanel, panelLabel} = $props();
  const disclosure = untrack(() => useDisclosure());
  const toggle = () => disclosure.toggle();
  const expandable = $derived(bodyRaw != null || output != null || askQuestion != null);
  const open = $derived(disclosure.expanded && expandable);
</script>
{#snippet icon()}<IconQuestionOutlineRegular />{/snippet}
{#snippet collapsedContent()}{#if summary !== ''}<span class={css.sep} aria-hidden="true"></span><span class={css.summary}><TextShimmer
  active={state === 'running'} children={summary} /></span>{/if}<button type="button" class={questionCss.panelButton}
  onclick={event => { event.stopPropagation(); if (!openPanel()) toggle(); }}
  onkeydown={event => { if (event.key === 'Enter' || event.key === ' ') event.stopPropagation(); }}><IconQuestionOutlineRegular />{panelLabel}</button>{/snippet}
{#snippet body()}<div class={css.bodyWrap}>{#if askQuestion != null}<AskQuestionCard card={askQuestion} />{:else}<div class={css.ioCard}>{#if bodyRaw != null}<div
  class={css.ioSection}><span class={css.ioLabel}>{t('row.input')}</span><span class={css.ioText}>{formatToolBody('others', bodyRaw)}</span></div>{/if}{#if bodyRaw != null && output != null}<span
  class={css.ioDivider} aria-hidden="true"></span>{/if}{#if output != null}<div class={css.ioSection}><span class={css.ioLabel}>{t('row.output')}</span><span
  class={css.ioText}>{output}</span></div>{/if}</div>{/if}{#if inspect !== undefined}<InspectButton label={t('row.inspect')} onClick={inspect} />{/if}</div>{/snippet}
<div class={css.root} data-inspect-scope="true" data-variant="others" data-tool="ask_user_question" data-state={state}>{#if state === 'running'}<span
  class={css.visuallyHidden}>{t('row.running')}</span>{/if}<DisclosureRow rowClassName={css.row} leadingClassName={css.leading} titleClassName={css.title}
  chevronClassName={css.chevron} {icon} title={t('ask.rowTitle')} running={state === 'running'} {open} {expandable} keepContentWhenOpen onToggle={toggle}
  {collapsedContent} children={open ? body : undefined} /></div>
