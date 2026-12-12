<!-- Port of packages/client/ui-schedule/src/client/ScheduleTaskTabTitle.tsx: the task tab's chip, the clock glyph and the
     named task's stored title, or the detail label without a catalog row. -->
<script>
  import { IconClockOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { taskName } from './schedule-format.js';
  import { createTaskTabTarget } from './task-tab-target.svelte.js';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let props = $props();
  const tab = $derived(props.useTabInfo().tab);
  const target = createTaskTabTarget(() => props.sessionId, () => tab, () => props.taskBindings);
  const records = $derived(props.useCatalog(snapshot => snapshot.records));
  const record = $derived(target.params === undefined ? undefined : records.find(item => item.id === target.params.id));
</script>
<IconClockOutlineRegular size={16} className={css.tabTitleIcon} />{record === undefined ? props.t('detail.label') : taskName(record)}
