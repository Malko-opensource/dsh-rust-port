<script module>
const controlStatuses = {
  applied: { labelKey: 'controlApplied', tone: 'success' },
  completed: { labelKey: 'taskCompleted', tone: 'success' },
  unavailable: { labelKey: 'controlUnavailable', tone: 'warning' },
  answered: { labelKey: 'controlAnswered', tone: 'warning' },
  superseded: { labelKey: 'controlSuperseded', tone: 'neutral' },
  waiting: { labelKey: 'controlWaiting', tone: 'info' },
  unknown: { labelKey: 'controlDeliveryUnknown', tone: 'warning' },
};
function annotationStatus(annotation) {
  if (annotation.control !== undefined)
    return controlStatuses[annotation.control.outcome?.status ?? (annotation.control.delivery === 'unknown' ? 'unknown' : 'waiting')];
  return annotation.reply === null ? { labelKey: 'annotationOpen', tone: 'info' } : { labelKey: 'annotationResolved', tone: 'success' };
}
</script>
<script>
// Port of Annotations (Annotations.tsx): append-only user feedback with one agent resolution.
// targetTitle returns text (the original's targets are text only).
import Tag from '../../primitives/Tag.svelte';
import Markdown from './Markdown.svelte';
let { annotations, locale = 'en', targetTitle, t } = $props();
const label = $props.id();
</script>
<section class="timeline-annotations" aria-labelledby={label}><h3 id={label}>{t('annotations')} <span class="timeline-muted">{annotations.length}</span></h3>{#if annotations.length === 0}<p class="timeline-muted">{t('emptyAnnotations')}</p>{:else}<ol class="timeline-annotation-list" aria-live="polite">{#each annotations as annotation (annotation.id)}<li class="timeline-annotation" data-resolved={String(annotation.reply !== null)}>{#if targetTitle !== undefined}<p class="timeline-annotation-target">{targetTitle(annotation.target)}</p>{/if}<div class="timeline-annotation-heading"><strong>{t(annotation.control === undefined ? 'annotationUser' : 'controlRequest')}</strong><time datetime={new Date(annotation.createdAt).toISOString()}>{new Date(annotation.createdAt).toLocaleString(locale)}</time><Tag tone={annotationStatus(annotation).tone}>{t(annotationStatus(annotation).labelKey)}</Tag></div><Markdown text={annotation.text} {t} />{#if annotation.reply !== null}<div class="timeline-annotation-reply"><div class="timeline-annotation-heading"><strong>{t('annotationAgent')}</strong><time datetime={new Date(annotation.reply.createdAt).toISOString()}>{new Date(annotation.reply.createdAt).toLocaleString(locale)}</time></div><Markdown text={annotation.reply.text} {t} /></div>{/if}</li>{/each}</ol>{/if}</section>
