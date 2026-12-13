// Port of packages/client/ui-tool/src/client/tool/toolviews/details-row.tsx: keyed recorded-result rows sharing the
// compact detail body (DetailsRow.svelte) and their registrant plugin.
import DetailsRow from './DetailsRow.svelte';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {DetailsRow};

const KEYS = ['create_goal', 'get_goal', 'update_goal', 'schedule_create', 'schedule_list', 'schedule_view', 'schedule_edit', 'schedule_delete',
  'schedule_update', 'cordis_inspect', 'cordis_inspect_list', 'cordis_inspect_query', 'cordis_inspect_self', 'workflow', 'ralph',
  'session_event_read', 'session_event_search', 'session_event_trace', 'session_search', 'session_trace', 'list_subagent_models', 'subagent',
  'subagent_fork', 'list_agents', 'send_message', 'session_send_message', 'interrupt_agent', 'job_list', 'job_output', 'job_kill',
  'terminal_open', 'terminal_read', 'terminal_list', 'terminal_signal', 'terminal_close', 'lsp', 'spawn_teammate', 'team_task_create',
  'team_task_get', 'team_task_update', 'team_task_list', 'wait_agent'];

/** Register recorded-result details through the standard atomic Tool slot. */
export const detailsToolview = {
  name:'details-toolview',
  inject:['slots'],
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', function* () {
      for (const key of KEYS) yield ctx.slots.register({name:'tool.call.toolview', key, locale:NS}, DetailsRow);
    });
  },
};
