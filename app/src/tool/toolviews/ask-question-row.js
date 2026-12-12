// Port of packages/client/ui-tool/src/client/tool/toolviews/ask-question-row.tsx: the ask-user-question row
// (AskQuestionRow.svelte) and its registrant plugin.
import AskQuestionRow from './AskQuestionRow.svelte';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {AskQuestionRow};

/** Registers the ask-user-question conversation row. */
export const askQuestionToolview = {
  name:'ask-question-toolview',
  inject:['slots'],
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', () => ctx.slots.register({
      name:'tool.call.toolview', key:'ask_user_question', locale:NS,
      // Read per click, not per render: a composition with no question UI provides no panels, and the row then falls
      // back to its own record.
      inject:sessionId => ({
        revealPanel:callId => ctx.get('userQuestionPanels')?.reveal(sessionId, callId) ?? false,
        reviewPanel:(callId, record) => ctx.get('userQuestionPanels')?.review(sessionId, callId, record) ?? false,
      }),
    }, AskQuestionRow));
  },
};
