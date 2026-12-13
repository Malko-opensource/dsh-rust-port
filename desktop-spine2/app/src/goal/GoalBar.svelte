<!-- Port of GoalBar (packages/client/ui-goal/src/client/GoalBar.tsx:42-186 @ 841f76d): the goal indicator docked above
     the message composer (input dock strip). A present goal shows a goal glyph, a phase label, the truncated objective,
     and icon actions — edit (inline form in the same strip), clear, then pause when armed (disabled until activation is
     known) or resume when active-disarmed, paused, or blocked. Goal creation lives on the `/goal` command, not here:
     loading (undefined), no goal (null), and complete goals render nothing. Durable state arrives as the projected whole
     snapshot; process-local activation arrives through the injected activation hook. -->
<script module>
  /** Strip label keys per visible phase; complete goals render nothing. */
  const PHASE_LABELS = {
    active:'phase.active',
    paused:'phase.paused',
    blocked:'phase.blocked',
  };

  /** Strip label for an active goal using its process-local activation. */
  function activeLabel(activation, t) {
    if (activation === 'disarmed') return t('phase.active.disarmed');
    return t(PHASE_LABELS.active);
  }
</script>

<script>
  import {untrack} from 'svelte';
  import InlineEditor from '../primitives/InlineEditor.svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import {
    IconCheckOutlineRegular, IconCloseOutlineRegular, IconEditOutlineRegular, IconGoalOutlineRegular,
    IconPauseOutlineRegular, IconPlayOutlineRegular, IconTrashOutlineRegular,
  } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-goal/src/client/GoalBar.module.css';

  /**
   * goal: current goal snapshot; undefined = capability absent or loading, null = no goal set.
   * activation: process-local continuation activation; absent while the live read is pending.
   */
  let {goal, activation, onEdit, onPause, onResume, onClear, t} = $props();
  let editing = $state(false);
  let draft = $state('');
  let pending = $state(false);
  let actionError = $state(null);
  let clearedGoalId = $state(null);
  // React state disables the controls on the next render; this flag closes the same-render window so rapid clicks
  // cannot submit the same CAS twice (GoalBar.tsx:49, :65-76).
  let pendingFlag = false;

  // A new goal identity (cleared/completed/replaced externally) invalidates the local edit state: without the reset a
  // surviving draft's Enter would write over the NEW goal (GoalBar.tsx:53-60).
  const goalId = $derived(goal?.id);
  let seenGoalId = untrack(() => goalId);
  $effect.pre(() => {
    const next = goalId;
    if (next === seenGoalId) return;
    seenGoalId = next;
    editing = false;
    actionError = null;
    clearedGoalId = null;
  });

  async function runAction(action) {
    if (pendingFlag) return undefined;
    pendingFlag = true;
    pending = true;
    actionError = null;
    const result = await action();
    pendingFlag = false;
    pending = false;
    if (!result.ok) actionError = `${result.error.message} (${result.error.code})`;
    return result;
  }

  async function handleEdit() {
    const trimmed = draft.trim();
    if (trimmed === '') return;
    const result = await runAction(() => onEdit(trimmed));
    if (result?.ok) editing = false;
  }

  async function handleClear(clearedId) {
    const result = await runAction(onClear);
    if (result?.ok) clearedGoalId = clearedId;
  }

  // Loading, absent, and complete goals have no strip at all.
  const hidden = $derived(goal === undefined || goal === null || goal.phase === 'complete' || goal.id === clearedGoalId);
  const title = $derived(goal?.phase === 'blocked' ? goal.blockedReason?.message : undefined);
  const label = $derived(hidden ? '' : goal.phase === 'active' ? activeLabel(activation, t) : t(PHASE_LABELS[goal.phase]));
  const resume = $derived(goal?.phase !== 'active' || activation === 'disarmed');
  const toggleLabel = $derived(t(resume ? 'action.resume' : 'action.pause'));
</script>

{#snippet iconButton(label, disabled, onclick, icon)}<Tooltip portal {label} side="bottom" delayMs={500}>{#snippet children(attach,
  events)}<button type="button" class={css.iconBtn} {disabled} aria-label={label} use:attach {...events({onclick})}>{@render icon()}</button
  >{/snippet}</Tooltip>{/snippet}
{#snippet check()}<IconCheckOutlineRegular size={14} />{/snippet}
{#snippet close()}<IconCloseOutlineRegular size={14} />{/snippet}
{#snippet edit()}<IconEditOutlineRegular size={14} />{/snippet}
{#snippet trash()}<IconTrashOutlineRegular size={14} />{/snippet}
{#snippet toggleIcon()}{#if resume}<IconPlayOutlineRegular size={14} />{:else}<IconPauseOutlineRegular size={14} />{/if}{/snippet}
{#if !hidden}{#if editing}<div class={css.dock} data-goal-bar="true"><div class={`${css.bar} ${css.editBar}`}><InlineEditor value={draft}
  label={t('objective.aria')} onChange={value => { draft = value; }} onSave={() => { void handleEdit(); }} onCancel={() => { editing = false; }}
  />{#if actionError !== null}<span class={css.error} role="alert">{actionError}</span>{/if}<div class={css.actions}>{@render iconButton(
  t('action.save'), pending || draft.trim() === '', () => { void handleEdit(); }, check)}{@render iconButton(t('action.cancel'), pending,
  () => { editing = false; }, close)}</div></div></div>{:else}<div class={css.dock} data-goal-bar="true"><div class={css.bar} {title}><span
  class={css.goalGlyph}><IconGoalOutlineRegular size={14} /></span><span class={css.label}>{label}</span><span
  class={css.objective}>{goal.objective}</span>{#if actionError !== null}<span class={css.error} role="alert">{actionError}</span>{/if}<div
  class={css.actions}>{@render iconButton(t('action.edit'), pending, () => { draft = goal.objective; editing = true; }, edit)}{@render iconButton(
  t('action.clear'), pending, () => { void handleClear(goal.id); }, trash)}<!-- Until activation arrives, an active goal keeps a disabled pause
  so edit and clear stay in place. -->{@render iconButton(toggleLabel, pending || (!resume && activation === undefined),
  () => { void runAction(resume ? onResume : onPause); }, toggleIcon)}</div></div></div>{/if}{/if}
