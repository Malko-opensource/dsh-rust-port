<script>
// Port of TaskDetails (Details.tsx, internal): one task's detail page with its notes, revisions and actions.
import Button from '../../primitives/Button.svelte';
import Tag from '../../primitives/Tag.svelte';
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconQuestionOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { statusTones } from '../../ported/packages/experimental/timeline/src/client/status.ts';
import { formatProgress, formatWeight } from '../../projected-ui/packages/experimental/timeline/src/client/Progress/values.js';
import AnnotationEditor from './AnnotationEditor.svelte';
import Annotations from './Annotations.svelte';
import DetailHeader from './DetailHeader.svelte';
import Markdown from './Markdown.svelte';
import TaskActions from './TaskActions.svelte';
import TaskHistory from './TaskHistory.svelte';
import { useAnnotationDraft } from './annotation-draft.svelte.js';
import { measureAll } from './tasks.js';
let { view, locale = 'en', target, decimals, back, requestTask, playback, setPriority, annotate, annotationDraft, t } = $props();
const draft = useAnnotationDraft(() => annotationDraft);
const noteOpen = $derived(draft.draft.open);
const tree = $derived(view.trees.find(item => item.id === target.tree));
const task = $derived(tree?.tasks.find(item => item.id === target.task));
const measure = $derived(tree === undefined || task === undefined ? undefined : measureAll(tree.tasks).get(task.id));
const group = $derived(tree !== undefined && task !== undefined && tree.tasks.some(child => child.parent === task.id && child.status !== 'retired'));
</script>
{#if tree === undefined || task === undefined}<DetailHeader title={t('details')} {back} {t} /><p role="status">{t('detailUnavailable')}</p>{:else}<article class="timeline-detail-layout" aria-label={t('details')}><DetailHeader title={task.title} {back} {t}><Tag tone={statusTones[measure?.status ?? task.status]}>{t(measure?.status ?? task.status)}</Tag></DetailHeader><div class="timeline-detail-scroll"><p class="timeline-eyebrow">{tree.title}</p>{#if task.description}<Markdown text={task.description} {t} />{/if}{#if task.note}<Markdown text={task.note} {t} />{/if}<dl class="timeline-task-metrics"><div><dt>{t('progress')}</dt><dd>{formatProgress(measure?.progress ?? 0, decimals)}%</dd></div><div><dt>{t('durationWeight')}<Tooltip label={t('weightHint')} side="top" maxWidth={320} portal openOnClick>{#snippet children(attach, events)}<Button className="timeline-icon-button timeline-estimate-help" aria-label={t('weightHint')} {attach} {...events({})}><IconQuestionOutlineRegular size={14} /></Button>{/snippet}</Tooltip></dt><dd>{formatWeight(task.timeShare)}</dd></div>{#if !group}<div><dt>{t('completedUnits')}</dt><dd>{`${task.done[0]} / ${task.done[1]}`}</dd></div>{/if}</dl>{#if task.details}<Markdown text={task.details} {t} />{/if}<Annotations {locale} annotations={view.annotations.filter(annotation => annotation.target.kind === 'task' && annotation.target.tree === tree.id && annotation.target.task === task.id)} {t} /><TaskHistory {locale} {task} {decimals} {t} /></div><footer class="timeline-detail-actions"><AnnotationEditor target={{ kind: 'task', tree: tree.id, task: task.id }} draft={draft.draft} update={draft.update} save={annotate} {t} />{#key `${tree.id}:${task.id}`}<TaskActions {playback} {tree} {task} status={measure?.status ?? task.status} request={requestTask} setPriority={priority => setPriority({ tree: tree.id, task: task.id, priority })} annotationOpen={noteOpen} annotate={() => { draft.update({ open: !noteOpen }); }} {t} />{/key}</footer></article>{/if}
