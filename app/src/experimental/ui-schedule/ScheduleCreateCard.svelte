<!-- Port of packages/client/ui-schedule/src/client/ScheduleCreateCard.tsx: one `schedule_create` call rendered as the
     created task's card. A settled result yields the title, the localized frequency and the open action; a running call,
     a failed creation or a replayed result with no complete task renders its title and raw result text with no action. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import { IconClockOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { formatScheduleFrequency, taskName } from './schedule-format.js';
  import { scheduleCreateCardModel } from './schedule-create-card.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/ScheduleCreateCard.module.css';
  let { block, toolName, openTaskDetail, t, currentTask } = $props();
  const model = $derived(scheduleCreateCardModel(block, toolName));
  const task = $derived(currentTask ?? model.task);
  const deleted = $derived(currentTask === null);
  const title = $derived(currentTask === undefined || currentTask === null ? model.title : taskName(currentTask));
  const openable = $derived(task !== undefined && !deleted);
</script>
<div class={css.card} data-tool="schedule_create">{#if openable}<button type="button" class={css.cardOpen} aria-label={t('card.openLabel', { title })} onclick={() => { openTaskDetail(task.id); }}></button>{/if}<div class={css.row}><span class={css.leading}><IconClockOutlineRegular size={18} /></span><span class={css.body}><span class={css.title}>{title}</span>{#if task !== undefined}<span class={css.frequency}>{deleted ? t('card.deleted') : formatScheduleFrequency(task, t)}</span>{/if}</span>{#if openable}<Button variant="outline" size="sm" className={css.openButton} onClick={() => { openTaskDetail(task.id); }}>{t('card.open')}</Button>{/if}</div>{#if task === undefined && model.output !== null}<pre class={css.fallback}>{model.output}</pre>{/if}</div>
