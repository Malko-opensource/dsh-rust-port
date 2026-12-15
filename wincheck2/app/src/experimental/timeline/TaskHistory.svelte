<script>
// Port of TaskHistory (TaskHistory.tsx): read-only revisions stay folded and unmounted until opened.
import Tag from '../../primitives/Tag.svelte';
import { formatProgress, formatWeight } from '../../projected-ui/packages/experimental/timeline/src/client/Progress/values.js';
import { statusTones } from '../../ported/packages/experimental/timeline/src/client/status.ts';
import Markdown from './Markdown.svelte';
let { task, decimals, locale = 'en', t } = $props();
let open = $state(false);
const change = revision => revision.previousProgress === null ||
  formatProgress(revision.previousProgress, decimals) === formatProgress(revision.progress, decimals)
  ? '' : `${formatProgress(revision.previousProgress, decimals)}% → `;
</script>
<details class="timeline-task-history" {open} ontoggle={(event) => { open = event.currentTarget.open; }}><summary>{t('taskHistory')} <span class="timeline-tab-count">{task.history.length}</span></summary>{#if !open}{:else if task.history.length === 0}<p class="timeline-muted">{t('emptyTaskHistory')}</p>{:else}<ol class="timeline-annotation-list">{#each task.history.toReversed() as revision, index (task.history.length - index)}<li class="timeline-annotation"><div class="timeline-annotation-heading"><time datetime={new Date(revision.at).toISOString()}>{new Date(revision.at).toLocaleString(locale)}</time><Tag tone={statusTones[revision.status]}>{t(revision.status)}</Tag></div>{#if revision.title !== task.title}<p>{revision.title}</p>{/if}<dl class="timeline-task-metrics"><div><dt>{t('progress')}</dt><dd>{change(revision)}{formatProgress(revision.progress, decimals)}%</dd></div><div><dt>{t('durationWeight')}</dt><dd>{formatWeight(revision.weight)}</dd></div></dl>{#if revision.description}<Markdown text={revision.description} {t} />{/if}{#if revision.note}<Markdown text={revision.note} {t} />{/if}{#if revision.details}<Markdown text={revision.details} {t} />{/if}</li>{/each}</ol>{/if}</details>
