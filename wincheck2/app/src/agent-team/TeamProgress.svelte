<!-- Port of TeamProgress (packages/client/ui-agent-team/src/client/TeamBoard.tsx:181-188 @ 841f76d): the tasks'
     progress beside the section title, one line that clips; nothing without visible tasks. -->
<script>
  import { progressLabel, visibleTasks } from './board.js';
  import css from '../ported/packages/client/ui-agent-team/src/client/TeamBoard.module.css';

  let { useProjection, t } = $props();
  const team = $derived(useProjection('agentTeam'));
  const progress = $derived(team?.enabled ? progressLabel(visibleTasks(team), t) : '');
</script>
{#if progress !== ''}<span class={css.progress}>{progress}</span>{/if}
