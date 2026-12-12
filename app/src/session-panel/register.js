// Port of packages/client/ui-session-panel/src/client/index.ts @ 841f76d (client entry of
// '@deepseek-ai/dsh-client-ui-session-panel'): a Session header toggle and a floating panel in the Chat View's aside.
// The panel draws the titles of the sections other plugins register, lays out the rows they mark, offers the fold
// control their lists end with and the details their rows show on hover, and ships the Environment section with the
// working folder row. Same services, slots, Factories, ids, orders and effect labels as the original.
import { SessionPanelState } from '../client-modules/packages/client/ui-session-panel/src/client/visibility.js';
import { ENVIRONMENT_SECTION_ID, sectionSource } from './sections.js';
import { de, en, es, fr, ja, NS, pt, ru, zh } from '../ported/packages/client/ui-session-panel/src/client/locales.ts';
import EnvironmentSection from './EnvironmentSection.svelte';
import PanelDetails from './PanelDetails.svelte';
import PanelFold from './PanelFold.svelte';
import ProjectRow from './ProjectRow.svelte';
import SessionPanel from './SessionPanel.svelte';
import SessionPanelToggle from './SessionPanelToggle.svelte';

export const name = '@deepseek-ai/dsh-client-ui-session-panel';

/**
 * Required services: the slot registry, dictionaries, the Host facts of the Remote carrier, and the `uiResponsive`
 * owner of the panel's `useMediaQuery` prop.
 */
export const inject = ['slots', 'locale', 'remote', 'uiResponsive'];

/**
 * Client plugin body: register the dictionaries, the fold control and row details Factories, the header toggle, the
 * panel, and the Environment section with its project row.
 * @param ctx - client root context.
 */
export function apply(ctx) {
  ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'ui-session-panel: dictionaries');
  const t = ctx.locale.bind(NS);
  const state = new SessionPanelState();
  ctx.effect(() => () => { state.dispose(); }, 'ui-session-panel: overlay follower and dock probes');
  const sections = sectionSource(ctx);
  const host = {
    getSnapshot: () => ctx.remote.$host,
    subscribe: listener => ctx.on('connection/reset', listener),
  };

  ctx.slots.registerFactory({ name: 'conversation.session.panel.fold', scope: 'root' }, PanelFold);
  ctx.slots.registerFactory({ name: 'conversation.session.panel.details', scope: 'root' }, PanelDetails);

  ctx.slots.inject('conversation.session.header.utilities', () => ctx.slots.register({
    name: 'conversation.session.header.utilities',
    id: 'session-panel',
    // The first utility: left of change requests, sharing, and the schedule catalog.
    order: -10,
    locale: NS,
    children: {
      'conversation.session.panel.indicator': { kind: 'list', scope: 'session', inline: true },
    },
    inject: () => ({
      hooks: { visibility: state.visibility, dockable: state.dockable },
      toggle: (sessionId) => { state.toggle(sessionId); },
    }),
  }, SessionPanelToggle));

  ctx.slots.inject('conversation.chat.aside', () => ctx.slots.register({
    name: 'conversation.chat.aside',
    locale: NS,
    children: {
      'conversation.session.panel.section': { kind: 'list', scope: 'session' },
      'conversation.session.panel.section.actions': { kind: 'keyed', scope: 'session' },
    },
    inject: () => ({
      hooks: { visibility: state.visibility, sections, probes: state.probes },
      createProbeRef: (sessionId, probe) => state.createProbeRef(sessionId, probe),
      closeOverlay: (sessionId) => { state.closeOverlay(sessionId); },
      moveSection: (id, target, placement) => { sections.move(id, target, placement); },
    }),
  }, SessionPanel));

  ctx.slots.inject('conversation.session.panel.section', () => ctx.slots.register({
    name: 'conversation.session.panel.section',
    id: ENVIRONMENT_SECTION_ID,
    order: 0,
    label: () => t('section.environment'),
    children: {
      'conversation.session.panel.environment.row': { kind: 'list', scope: 'session' },
    },
  }, EnvironmentSection));

  ctx.slots.inject('conversation.session.panel.environment.row', () => ctx.slots.register({
    name: 'conversation.session.panel.environment.row',
    id: 'project',
    order: 0,
    locale: NS,
    inject: () => ({ hooks: { host } }),
  }, ProjectRow));
}
