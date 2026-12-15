// Port of packages/client/ui-goal/src/client/index.ts @ 841f76d (client entry of '@deepseek-ai/dsh-client-ui-goal');
// types erased. The non-React modules are the carried client-modules copies (activation-source, goal-command-input,
// user-text-rules), whose runtime matches the original; the dictionaries are the carried locales.ts.
/**
 * Goal surface plugin, browser half: the GoalBar entry in the
 * conversation.input.dock strip. The durable goal arrives through
 * `useProjection('goal')`. A registrant-private activation hook source owns
 * the live Remote read and event subscription; the inject face carries that
 * hook plus the four mutation verbs through the generated Goal Remote API.
 * Activation reads retain the Client Session through completion and wait
 * for its initial history open to succeed before contacting the Host.
 * This plugin does not create goals; deployments may expose /goal separately.
 */
import {createGoalActivationSource} from '../client-modules/packages/client/ui-goal/src/client/activation-source.js';
import {GoalDock} from './GoalBar.js';
import {GoalCommandInputView} from './GoalCommandInputView.js';
import {GoalCommandReference} from './GoalCommandReference.js';
import {goalCommandInputDefinition} from '../client-modules/packages/client/ui-goal/src/client/goal-command-input.js';
import {goalCommandReferenceRule} from '../client-modules/packages/client/ui-goal/src/client/user-text-rules.js';
import {en, ja, es, fr, de, ru, pt, zh} from '../ported/packages/client/ui-goal/src/client/locales.ts';

export {GoalBar, GoalDock} from './GoalBar.js';
export const name = '@deepseek-ai/dsh-client-ui-goal';

/** Dictionary namespace owned by this plugin. */
const NS = 'goal';

/** Required services for the Goal dock, command-input projection, Remote mutations, and copy. */
export const inject = ['slots', 'sessions', 'remote', 'remote.goals', 'locale', 'uiConversation'];

/**
 * Client plugin body: the GoalBar dock entry with its mutation verbs.
 * @param ctx - client root context.
 */
export function apply(ctx) {
  ctx.uiConversation.events.register(goalCommandInputDefinition);
  ctx.uiConversation.userText.register(goalCommandReferenceRule);
  ctx.effect(() => ctx.locale.register(NS, {zh, en, ja, es, fr, de, ru, pt}), 'ui-goal: dictionaries');

  ctx.slots.inject('conversation.user.text.node', () => ctx.slots.register({
    name:'conversation.user.text.node',
    key:'command',
    priority:100,
  }, GoalCommandReference));

  ctx.slots.inject('conversation.chat.node', () => ctx.slots.register({
    name:'conversation.chat.node',
    key:'command-input',
    locale:NS,
  }, GoalCommandInputView));

  const sessions = ctx.sessions;

  /** The session's current projected CAS ref, read at verb call time (no staleness fence: the RPC's CAS is the guard). */
  const refOf = (sessionId) => {
    const face = sessions.binding(sessionId)?.session.projections.faceOf('goal');
    const projection = face?.getSnapshot();
    if (projection == null) return undefined;
    return {id:projection.goal.id, revision:projection.goal.revision};
  };

  const noCurrentGoal = {
    ok:false,
    error:{code:'no-current-goal', message:'no current goal to mutate'},
  };

  ctx.slots.inject('conversation.input.dock', () => ctx.slots.register({
    name:'conversation.input.dock',
    id:'goal',
    order:10,
    locale:NS,
    inject:(sessionId) => {
      const binding = sessions.binding(sessionId);
      if (binding === undefined) throw new Error(`ui-goal: session "${sessionId}" is unavailable`);
      const goalActivation = createGoalActivationSource({
        projection:binding.session.projections.faceOf('goal'),
        session:binding.session,
        getGoal:async () => {
          if (sessions.binding(sessionId) !== binding) {
            throw new Error(`ui-goal: session "${sessionId}" is unavailable`);
          }
          return sessions.using(sessionId, {source:'goalActivation'}, async (reference) => {
            const state = reference.binding.session.getSnapshot();
            if (state.openState !== 'open') {
              throw state.openError ?? new Error(`session "${sessionId}" is not open`);
            }
            return ctx.remote.goals.get(sessionId);
          });
        },
        subscribeActivation:listener => ctx.remote.$on('goal/activation-changed', (event) => {
          if (event.sessionId === sessionId) listener(event.goal);
        }),
        subscribeReset:listener => ctx.on('connection/reset', listener),
      });
      return {
        hooks:{goalActivation},
        onEdit:async (objective) => {
          const ref = refOf(sessionId);
          if (ref === undefined) return noCurrentGoal;
          return await ctx.remote.goals.edit(sessionId, ref, {objective});
        },
        onPause:async () => {
          const ref = refOf(sessionId);
          if (ref === undefined) return noCurrentGoal;
          return await ctx.remote.goals.pause(sessionId, ref);
        },
        onResume:async () => {
          const ref = refOf(sessionId);
          if (ref === undefined) return noCurrentGoal;
          return await ctx.remote.goals.resume(sessionId, ref);
        },
        onClear:async () => {
          const ref = refOf(sessionId);
          if (ref === undefined) return noCurrentGoal;
          return await ctx.remote.goals.clear(sessionId, ref);
        },
      };
    },
  }, GoalDock));
}
