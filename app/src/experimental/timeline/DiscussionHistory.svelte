<script>
// Port of DiscussionHistory (Annotations.tsx): one read-only Session history shared by the main pages, newest first;
// collapsed content stays unmounted.
import Annotations from './Annotations.svelte';
import { formatPeriod, savedPeriod } from './periods.js';
let { view, locale = 'en', open, onToggle, t } = $props();
const targetTitle = (target) => {
  if (target.kind === 'report') {
    const report = view.reports.find(item => item.id === target.report);
    return report === undefined
      ? t('detailUnavailable')
      : `${t('levelSummary', { level: report.level + 1, period: formatPeriod(savedPeriod(report) ?? report.end - report.start) })}: ${new Date(report.start).toLocaleString(locale)} – ${new Date(report.end).toLocaleString(locale)}`;
  }
  const tree = view.trees.find(item => item.id === target.tree);
  return target.kind === 'tree'
    ? `${t('tasks')}: ${tree?.title ?? t('detailUnavailable')}`
    : `${tree?.title ?? ''} · ${tree?.tasks.find(item => item.id === target.task)?.title ?? t('detailUnavailable')}`;
};
</script>
{#if view.annotations.length > 0}<details class="timeline-discussion-history" {open} ontoggle={(event) => { if (event.currentTarget.open !== open) onToggle(event.currentTarget.open); }}><summary>{t('discussionHistory')} <span class="timeline-tab-count">{view.annotations.length}</span></summary>{#if open}<Annotations {locale} annotations={view.annotations.toReversed().sort((a, b) => b.createdAt - a.createdAt)} {targetTitle} {t} />{/if}</details>{/if}
