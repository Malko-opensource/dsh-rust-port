// Port of packages/client/ui-agent-team/src/client/mount.ts @ 841f76d: source-safe task-board browser registration.
// Types erased. The dictionaries and the board store are the carried copies (ported/.../ui-agent-team/src/client/
// locales.ts and team-board-store.ts, identical to the original apart from import paths).
import { createSnapshotStore } from '../ported/packages/client/store/src/index.ts';
import TeamDisableConfirmation from './TeamDisableConfirmation.svelte';
import TeamModePane from './TeamModePane.svelte';
import TeamModeToggle from './TeamModeToggle.svelte';
import TeamBoard from './TeamBoard.svelte';
import TeamProgress from './TeamProgress.svelte';
import { createTeamBoardStore } from '../ported/packages/client/ui-agent-team/src/client/team-board-store.ts';
import TeamCommandRow from './TeamCommandRow.svelte';
import { en, ja, es, fr, de, ru, pt, NS, zh } from '../ported/packages/client/ui-agent-team/src/client/locales.ts';

/** Required browser services for slots and localized copy. */
export const inject = ['slots', 'locale'];

/**
 * Register the task-board dictionaries and the Session panel's shared tasks section.
 * The section reads the root Session’s `agentTeam` projection through standard Session hooks.
 * @param ctx - Client Context carrying the injected locale and slot services.
 */
export function registerAgentTeamUi(ctx) {
  ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'client-ui-agent-team: dictionaries');
  const t = ctx.locale.bind(NS);
  ctx.slots.inject('conversation.chat.commandview', () => ctx.slots.register({
    name: 'conversation.chat.commandview', key: 'team', locale: NS,
  }, TeamCommandRow));
  ctx.inject(['remote', 'remote.agentTeams'], (scope) => {
    scope.slots.inject('shell.overlay', function* () {
      const disableRequest = createSnapshotStore(null);
      const selectTeamMode = async (sessionId, enabled) => {
        const response = await scope.remote.agentTeams.setEnabled(sessionId, enabled);
        return response.ok ? null : response.error.message;
      };
      yield () => { disableRequest.set(null); };
      yield scope.slots.register({
        name: 'shell.overlay', id: 'agent-team.disable', locale: NS,
        inject: () => ({
          hooks: { disableRequest },
          cancelDisable: (sessionId) => {
            if (disableRequest.getSnapshot()?.sessionId === sessionId) disableRequest.set(null);
          },
          disableTeam: sessionId => selectTeamMode(sessionId, false),
        }),
      }, TeamDisableConfirmation);
      yield scope.slots.inject('conversation.input.model.options', () => scope.slots.register({
        name: 'conversation.input.model.options',
        id: 'agent-team',
        locale: NS,
      }, TeamModeToggle));
      yield scope.slots.inject('conversation.input.model.pane', () => scope.slots.register({
        name: 'conversation.input.model.pane', key: 'agent-team', locale: NS,
        inject: (sessionId) => ({
          selectTeamMode: enabled => selectTeamMode(sessionId, enabled),
          requestDisableConfirmation: () => { disableRequest.set({ sessionId }); },
        }),
      }, TeamModePane));
    });
  });
  ctx.slots.inject('conversation.session.panel.section', function* () {
    yield ctx.slots.register({
      name: 'conversation.session.panel.section',
      id: 'shared-tasks',
      // After subagents (200), before background jobs (300).
      order: 250,
      label: () => t('tasks'),
      locale: NS,
      store: createTeamBoardStore(),
    }, TeamBoard);
    yield ctx.slots.register({
      name: 'conversation.session.panel.section.actions',
      key: 'shared-tasks',
      locale: NS,
    }, TeamProgress);
  });
}
