<script>
// Port of Details (Details.tsx): the active Task Tree or Timeline tab owns this detail page and its return history.
import ReportDetails from './ReportDetails.svelte';
import TaskDetails from './TaskDetails.svelte';
let { view, locale = 'en', target, decimals, back, open, requestTask, playback, setPriority, annotate, annotationDraft, t } = $props();
</script>
<div class="timeline-detail-page">{#if target.kind === 'report'}{#key target.report}<ReportDetails {locale} {view} reportId={target.report} openReport={(report) => { open({ kind: 'report', report }); }} {t} {back} {annotate} {annotationDraft} />{/key}{:else}{#key `${target.tree}:${target.task}`}<TaskDetails {locale} {view} {target} {decimals} {back} {requestTask} {playback} {setPriority} {annotate} {annotationDraft} {t} />{/key}{/if}</div>
