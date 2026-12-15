// Port of packages/client/ui-workflow-run/src/client/index.ts @ 841f76d: the browser plugin for durable workflow-run
// Conversation Nodes. Package '@deepseek-ai/dsh-client-ui-workflow-run' (client entry).
// The Definition is workflow-definition.js; the keyed Chat renderer is WorkflowRunPanel.svelte; the dictionaries are the
// carried locales (ported/packages/client/ui-workflow-run/src/client/locales.ts).
import WorkflowRunPanel from './WorkflowRunPanel.svelte';
import {en, ja, es, fr, de, ru, pt, NS, zh} from '../ported/packages/client/ui-workflow-run/src/client/locales.ts';
import {workflowRunDefinition} from './workflow-definition.js';

export const name = '@deepseek-ai/dsh-client-ui-workflow-run';

/**
 * Required services for Definition, keyed renderer, navigation, and copy. `uiSession.sessionStatus` provides the
 * `useSessionStatus` hook the run panel renders with, so the plugin unloads and reloads with it.
 */
export const inject = ['uiConversation', 'uiWorkspace', 'slots', 'sessions', 'locale', 'uiSession.sessionStatus'];

/** Register the workflow Definition, dictionary, and keyed Chat renderer. */
export function apply(ctx) {
  ctx.uiConversation.events.register(workflowRunDefinition);
  ctx.effect(() => ctx.locale.register(NS, {zh, en, ja, es, fr, de, ru, pt}), 'ui-workflow-run: dictionaries');
  ctx.slots.inject('conversation.chat.node', () => ctx.slots.register({
    name: 'conversation.chat.node',
    key: 'workflow-run',
    locale: NS,
    inject: () => ({
      openSession: (target) => { ctx.uiWorkspace.openSession(target); },
    }),
  }, WorkflowRunPanel));
}
