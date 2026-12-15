<!-- Port of StartedSkillRow in packages/client/ui-skill/src/client/SkillRow.tsx: a started `skill` call's row, with
     the instructions disclosure when the call has output. -->
<script>
  import TextShimmer from '../primitives/TextShimmer.svelte';
  import InspectButton from '../primitives/InspectButton.svelte';
  import {IconChevronDownOutlineRegular, IconSkillOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-skill/src/client/SkillRow.module.css';
  import {skillRowModel, stateStatus} from './skill-row-model.js';

  let {block, inspect, t} = $props();
  const model = $derived(skillRowModel(block));
  let expanded = $state(false);
  const expandable = $derived(model.output !== null);
  const open = $derived(expanded && expandable);
  const status = $derived(stateStatus(model.state, t));
  const running = $derived(model.state === 'running');
  const summary = $derived(model.state === 'stopped' ? t('row.stopped') : model.errorSummary ?? model.name);
  const toggleExpand = () => {
    expanded = !expanded;
  };
  const toggleFromKeyboard = (event) => {
    if (!expandable || (event.key !== 'Enter' && event.key !== ' ')) return;
    event.preventDefault();
    toggleExpand();
  };
  const disclosureProps = $derived(expandable ? {
    role: 'button',
    tabindex: 0,
    'aria-expanded': open,
    onclick: toggleExpand,
    onkeydown: toggleFromKeyboard,
  } : {});
  const summaryClass = $derived(`${css.summary}${
    model.state === 'error' ? ` ${css.errorSummary}`
      : model.state === 'stopped' ? ` ${css.stoppedSummary}` : ''
  }`);
</script>

<!-- Leading disclosure slot: state icon at rest, chevron on hover or while open. -->
{#snippet leading()}{#if open}<IconChevronDownOutlineRegular className={css.chevron} />{:else if !expandable}<IconSkillOutlineRegular
  size={14} />{:else}<span class={css.iconIdle}><IconSkillOutlineRegular size={14} /></span><IconChevronDownOutlineRegular
  className={`${css.chevron} ${css.chevronHover}`} />{/if}{/snippet}
{#snippet body()}<span class={css.title}><TextShimmer children={t('row.title')} /></span><span class={css.separator}
  data-shimmer-decoration="true" aria-hidden="true"></span><span class={summaryClass}><TextShimmer children={summary} /></span>{/snippet}
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class={css.card} data-inspect-scope="true" data-tool="skill" data-state={model.state}><div class={css.row}
  data-expandable={expandable ? 'true' : undefined} {...disclosureProps}><span class={css.leading}>{@render leading()}</span>{#if status !== null}<span
  class={css.visuallyHidden}>{status}</span>{/if}<TextShimmer active={running} children={body} /></div>{#if open}<div
  class={css.bodyWrap}><section class={css.instructionsCard} aria-label={t('row.instructions')}><div class={css.instructionsHeader}>{t('row.instructions')}</div><pre
  class={css.instructions} data-error={model.state === 'error' ? 'true' : undefined}>{model.output}</pre></section>{#if inspect !== undefined}<InspectButton
  label={t('row.inspect')} onClick={inspect} />{/if}</div>{/if}</div>
