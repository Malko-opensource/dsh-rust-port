<!-- Port of Steps and StepIcon in client-ui-forge/src/client/WorktreeProgress.tsx: the steps of a creation or restoration. -->
<script>
  import StateDot from '../../primitives/StateDot.svelte';
  import { IconCheckOutlineRegular, IconCloseOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/WorktreeProgress.module.css';
  let { steps, phase, failed } = $props();
  function stepState(current, phase) {
    const at = steps.findIndex(step => step.phase === current);
    const index = steps.findIndex(step => step.phase === phase);
    if (index === at) return failed ? 'failed' : 'running';
    return index < at ? 'done' : 'waiting';
  }
</script>
<ul class={css.steps}>{#each steps as step (step.phase)}{@const state = stepState(phase, step.phase)}<li class={css.step} data-state={state} data-forge-step={step.phase}>{#if state === 'done'}<IconCheckOutlineRegular size={14} className={css.done} />{:else if state === 'running'}<StateDot state="ongoing" size={14} />{:else if state === 'failed'}<IconCloseOutlineRegular size={14} className={css.failed} />{:else}<span class={css.waiting} aria-hidden="true"></span>{/if}<span>{step.label}</span></li>{/each}</ul>
