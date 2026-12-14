// Port of packages/client/ui-tool/src/client/tool/toolviews/todo-row.tsx: the todo row (TodoRow.svelte) and its
// registrant plugin, which also registers the todo history Definitions on the UI Conversation service.
import TodoRow from './TodoRow.svelte';
import {registerTodoHistory} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/todo-history.js';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {TodoRow};

/** Registers the todo conversation row. */
export const todoToolview = {
  name:'todo-toolview',
  inject:['slots', 'uiConversation'],
  apply(ctx) {
    registerTodoHistory(ctx);
    ctx.slots.inject('tool.call.toolview', () =>
      ctx.slots.register({
        name:'tool.call.toolview', key:'todo_write', locale:NS,
        inject:sessionId => ({
          hooks:{todoHistory:ctx.uiConversation.binding(sessionId).target('tool-todo-history')},
        }),
      }, TodoRow));
  },
};
