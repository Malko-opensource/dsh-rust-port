<!-- MemberRow of packages/client/ui-workflow-run/src/client/WorkflowRunPanel.tsx:245-296: one started member. A
     navigable member (running, listed under this parent with a subagent identity) is a button that opens its child
     Session; a focused member that stops being navigable keeps its (aria-disabled) button until it loses focus. -->
<script>
  import StateDot from '../primitives/StateDot.svelte';
  import {STATUS_KEYS, dotState, readableMember} from './run-panel-state.js';
  import css from '../ported/packages/client/ui-workflow-run/src/client/WorkflowRunPanel.module.css';

  let {member, mode, openSession, parentSessionId, t} = $props();
  const navigable = $derived(mode !== undefined);
  const name = $derived(readableMember(member.label, t));
  let focused = $state(false);
  const renderButton = $derived(navigable || focused);
</script>

{#snippet content()}<span class={css.dotSlot}><StateDot state={dotState(member.status)} /></span><span class={css.memberLabelWrap}
  data-member-label-wrap="true"><span class={css.memberLabel} data-member-label="true">{name}</span></span><span class={css.memberStatus}
  data-member-status-text="true">{t(STATUS_KEYS[member.status])}</span>{/snippet}
{#if !renderButton}<div class={css.memberRow} data-member-status={member.status}>{@render content()}</div>{:else}<button
  type="button"
  class={navigable ? css.memberButton : css.memberRow}
  data-member-status={member.status}
  aria-disabled={navigable ? undefined : true}
  aria-label={navigable ? t('member.open', {name}) : name}
  tabindex={navigable ? undefined : -1}
  onfocusin={() => { focused = true; }}
  onfocusout={() => { focused = false; }}
  onclick={mode !== undefined
    ? () => { openSession({parentSessionId, childSessionId:member.childId, mode}); }
    : undefined}
>{@render content()}</button>{/if}
