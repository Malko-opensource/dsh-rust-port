<!-- Port of WorkflowRunPanel (packages/client/ui-workflow-run/src/client/WorkflowRunPanel.tsx:356-489): the keyed
     `conversation.chat.node` renderer 'workflow-run'. One durable workflow run with status-driven run and phase
     disclosure: a clean (all completed) run or phase starts folded, a running or abnormal one starts open; a new
     activity cycle reopens it, the first abnormal edge opens it once, and a completion folds it once, deferred while
     focus is inside its content. Running members listed under this Session with a subagent identity open their child
     Session through the injected `openSession`. RunHeader (:207-243) and PhaseSection (:298-353) are snippets here;
     MemberRow is WorkflowMemberRow.svelte. -->
<script>
  import {untrack} from 'svelte';
  import DisclosureRow from '../primitives/DisclosureRow.svelte';
  import StateDot from '../primitives/StateDot.svelte';
  import {IconChevronRightOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {shallowEqual} from '../ported/packages/client/store/src/index.ts';
  import WorkflowMemberRow from './WorkflowMemberRow.svelte';
  import {
    STATUS_KEYS, advanceDisclosureState, collapsePending, dotState, existingPhaseState, focusIsWithin,
    initialDisclosureState, memberCount, navigableMembers, phaseDisclosureFacts, phaseStatusSummary,
    preventPendingHeaderFocus, readablePhase, runDisclosureFacts,
  } from './run-panel-state.js';
  import css from '../ported/packages/client/ui-workflow-run/src/client/WorkflowRunPanel.module.css';

  let {node, sessionId, useSessions, useSessionStatus, openSession, t} = $props();

  // useMemo over node.data.phases / node.data.status (:358-364): deriveds propagate only on a changed identity.
  const phases = $derived(node.data.phases);
  const status = $derived(node.data.status);
  const phaseFacts = $derived(phases.map(phase => [phase.key, phaseDisclosureFacts(phase)]));
  const runFacts = $derived(runDisclosureFacts(status, phaseFacts));
  const totalMembers = $derived(runFacts.activityCount);
  let disclosures = $state.raw(untrack(() => ({
    run: initialDisclosureState(runFacts),
    phases: new Map(phaseFacts.map(([key, facts]) => [key, initialDisclosureState(facts)])),
  })));
  let runContent = null;
  const phaseContents = new Map();
  const statuses = $derived(useSessionStatus(value => value));
  const navigable = $derived(useSessions(sessions => navigableMembers(sessions, phases, sessionId, statuses), shallowEqual));
  const runOpen = $derived(disclosures.run.open);

  // Outer hiding unmounts Phase content without a dependable blur event, so this edge settles deferred closes.
  // (useLayoutEffect over [disclosures.run.open, phaseFacts, runFacts], :375-402.)
  $effect(() => {
    void runOpen;
    const factsOfPhases = phaseFacts, factsOfRun = runFacts;
    untrack(() => {
      const current = disclosures;
      const next = new Map();
      let phasesChanged = current.phases.size !== factsOfPhases.length;
      let phaseStartedCycle = false;
      for (const [key, facts] of factsOfPhases) {
        const previous = current.phases.get(key);
        const value = previous === undefined
          ? initialDisclosureState(facts)
          : advanceDisclosureState(previous, facts, focusIsWithin(phaseContents.get(key)));
        next.set(key, value);
        if (value !== previous) phasesChanged = true;
        if (previous?.mode === 'clean'
          && (facts.mode !== 'clean' || facts.activityCount !== previous.activityCount)) {
          phaseStartedCycle = true;
        }
      }
      const advancedRun = advanceDisclosureState(current.run, factsOfRun, focusIsWithin(runContent));
      const run = phaseStartedCycle && factsOfRun.mode !== 'clean' && !advancedRun.open
        ? {...advancedRun, open: true, pendingCleanCollapse: false}
        : advancedRun;
      if (run !== current.run || phasesChanged) disclosures = {run, phases: next};
    });
  });

  const toggleRun = () => {
    disclosures = {...disclosures, run: {...disclosures.run, open: !disclosures.run.open, pendingCleanCollapse: false}};
  };
  const togglePhase = key => {
    const next = new Map(disclosures.phases);
    const phase = existingPhaseState(next, key);
    next.set(key, {...phase, open: !phase.open, pendingCleanCollapse: false});
    disclosures = {...disclosures, phases: next};
  };
  const settleRunBlur = event => {
    if (event.currentTarget.contains(event.relatedTarget)) return;
    const run = collapsePending(disclosures.run);
    if (run !== disclosures.run) disclosures = {...disclosures, run};
  };
  const settlePhaseBlur = (key, event) => {
    if (event.currentTarget.contains(event.relatedTarget)) return;
    const phase = existingPhaseState(disclosures.phases, key);
    const next = collapsePending(phase);
    if (next === phase) return;
    const map = new Map(disclosures.phases);
    map.set(key, next);
    disclosures = {...disclosures, phases: map};
  };
  const contentRef = key => element => {
    phaseContents.set(key, element);
    return () => { if (phaseContents.get(key) === element) phaseContents.delete(key); };
  };
  const runRef = element => {
    runContent = element;
    return () => { if (runContent === element) runContent = null; };
  };
</script>

{#snippet chevron()}<IconChevronRightOutlineRegular />{/snippet}
{#snippet runCollapsed()}<span class={css.separator} aria-hidden="true"></span><span class={css.runSummary}>{memberCount(totalMembers, t)}</span><span
  class={css.statusTail} data-status={status}><StateDot state={dotState(status)} /><span>{t(STATUS_KEYS[status])}</span></span>{/snippet}
{#snippet phaseSection(phase)}
  {@const facts = phaseDisclosureFacts(phase)}
  {@const disclosure = disclosures.phases.get(phase.key) ?? initialDisclosureState(facts)}
  {#snippet phaseCollapsed()}<span class={css.separator} aria-hidden="true"></span><span class={css.phaseCount}
    data-phase-count="true">{memberCount(phase.members.length, t)}</span><span class={css.phaseStatus}
    data-phase-status-text="true">{phaseStatusSummary(phase.members, t)}</span>{/snippet}
  {#snippet members()}<div {@attach contentRef(phase.key)} class={css.members} onfocusout={event => { settlePhaseBlur(phase.key, event); }}>{#each phase.members as member (member.seq)}<WorkflowMemberRow
    {member} mode={navigable.get(member.childId)} {openSession} parentSessionId={sessionId} {t} />{/each}</div>{/snippet}
  <div class={css.phase} onmousedowncapture={disclosure.pendingCleanCollapse ? preventPendingHeaderFocus : undefined}><DisclosureRow
    icon={chevron} title={readablePhase(phase.phase, t)} open={disclosure.open} onToggle={() => { togglePhase(phase.key); }}
    expandOnRowClick previewChevron={false} keepContentWhenOpen expandable
    rowClassName={css.phaseHeader} contentClassName={css.headerContent} contentLayoutClassName={css.headerContentLayout}
    leadingClassName={css.phaseLeading} titleClassName={css.phaseTitle} collapsedContent={phaseCollapsed} children={members} /></div>
{/snippet}
{#snippet runBody()}<div {@attach runRef} class={css.phaseList} onfocusout={settleRunBlur}>{#if phases.length === 0}<span
  class={css.empty}>{t('run.empty')}</span>{:else}{#each phases as phase (phase.key)}{@render phaseSection(phase)}{/each}{/if}</div>{/snippet}
<section class={css.root} data-workflow-run="true" data-run-status={status}
  onmousedowncapture={disclosures.run.pendingCleanCollapse ? preventPendingHeaderFocus : undefined}><DisclosureRow
  icon={chevron} title={t('run.title', {name: node.data.name})} open={disclosures.run.open} onToggle={toggleRun}
  expandOnRowClick previewChevron={false} keepContentWhenOpen expandable
  rowClassName={css.runHeader} contentClassName={css.headerContent} contentLayoutClassName={css.headerContentLayout}
  leadingClassName={css.runLeading} titleClassName={css.runTitle} collapsedContent={runCollapsed} children={runBody} /></section>
