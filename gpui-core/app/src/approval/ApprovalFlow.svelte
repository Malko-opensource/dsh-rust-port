<!-- Port of ApprovalFlow in packages/client/ui-approval/src/client/ApprovalCard.tsx: one decision with caller-owned
     actions, an optional persistent choice, Enter/Escape answers, and a synchronous lock while an answer is pending. -->
<script>
import { onMount } from 'svelte';
import Button from '../primitives/Button.svelte';
import StateDot from '../primitives/StateDot.svelte';
import ForwardSlot from '../ForwardSlot.svelte';
import ApprovalWarning from './ApprovalWarning.svelte';
import css from '../ported/packages/client/ui-approval/src/client/ApprovalPanel.module.css';

let props = $props();
const { requestKey, title, description, subject, warning, allowLabel, canAnswer, onAllow, onReject, onAlways, t } = $derived(props);
const detail = $derived(props.callId === undefined ? null : props.renderSlot('conversation.approval.detail', { callId: props.callId }));
const Portal = $derived(props.useDocumentPortal());
let answered = $state(false);
let waiting = false;
let active = true;
let composing = false;
let compositionEnded = false;
onMount(() => {
  active = true;
  return () => { active = false; };
});
const answer = send => {
  if (waiting || !canAnswer()) return;
  waiting = true;
  answered = true;
  void send().catch(() => {
    if (!active || !canAnswer()) return;
    waiting = false;
    answered = false;
  });
};
const keydown = event => {
  const element = event.target;
  if (event.defaultPrevented || !event.currentTarget.contains(document.activeElement)
    || element.closest('input, textarea, select, [contenteditable="true"], [contenteditable=""]') !== null) return;
  if (event.key !== 'Enter' && event.key !== 'Escape') return;
  if (event.key === 'Enter' && element.closest('button, a[href], [role="button"]') !== null) return;
  if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
  event.preventDefault();
  event.stopPropagation();
  // IME 229 covers engines without isComposing.
  if (event.repeat || composing || compositionEnded || event.isComposing || event.keyCode === 229) return;
  answer(event.key === 'Enter' ? onAllow : onReject);
};
</script>
{#snippet rejectText()}{t('reject')}{/snippet}
{#snippet allowText()}{allowLabel ?? t('allowOnce')}{/snippet}
{#snippet alwaysText()}{t('allowAlways')}{/snippet}
<!-- svelte-ignore a11y_no_static_element_interactions (the original listens for Enter/Escape on the card root) -->
<div class={css.root} data-approval-key={requestKey} aria-busy={answered}
  onkeydown={keydown}
  onkeyupcapture={() => { compositionEnded = false; }}
  oncompositionstartcapture={() => { composing = true; }}
  oncompositionendcapture={() => { composing = false; compositionEnded = true; }}
><div class={subject === undefined ? css.card : `${css.card} ${css.withSubject}`}
><div class={css.strip}><StateDot state={answered ? 'ongoing' : 'warning'} />{t('waiting')}</div
><!-- svelte-ignore a11y_no_noninteractive_tabindex (the original keeps the scrolling detail keyboard reachable) --><div class={css.body} data-approval-scroll="" tabindex="0" role="group" aria-label={t('detail.aria')}
>{#if subject !== undefined}<div class={css.subject}
>{#if subject.icon !== undefined}<img src={subject.icon} alt="" width={40} height={40} draggable={false} />{/if}<strong>{subject.name}</strong></div
>{/if}<div class={css.heading}><div class={css.headline}>{title}</div
>{#if warning !== undefined}<ApprovalWarning {warning} {Portal} />{/if}</div
>{#if description !== undefined}<p class={css.description}>{description}</p>{/if
}{#if detail !== null}<div class={css.command}><ForwardSlot request={detail} /></div>{/if}</div
><div class={css.actionRow}
><Button variant="outline" className={css.reject} disabled={answered} onClick={() => { answer(onReject); }} children={rejectText}
/><Button variant={onAlways === undefined ? 'primary' : 'outline'} disabled={answered} onClick={() => { answer(onAllow); }} children={allowText}
/>{#if onAlways !== undefined}<Button variant="primary" disabled={answered} onClick={() => { answer(onAlways); }} children={alwaysText} />{/if}</div
></div></div>
