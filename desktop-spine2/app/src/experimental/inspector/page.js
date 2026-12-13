// Port of registerInspectorPage (packages/experimental/inspector/src/client/bottom/page.tsx): bottom content and its
// window-local toggle command for one Client source. Same slot, locale namespace, shortcut id, defaults and regions.
import { createSnapshotStore } from '../../ported/packages/client/store/src/client/index.ts';
import { bindInspectorKeyboard } from '../../client-modules/packages/experimental/inspector/src/client/bottom/keyboard.js';
import { de, en, es, fr, ja, pt, ru, zh } from '../../client-modules/packages/experimental/inspector/src/client/bottom/locales.js';
import InspectorPage from './InspectorPage.svelte';

const ID = 'inspector.toggle';
const BINDING = { code: 'Period', modifiers: ['primary', 'shift'] };

/**
 * @param ctx - Inspector context owning the registrations (needs slots, shortcuts, locale).
 * @param sourceId - Claimed identity of the embedding page's Client source.
 */
export function registerInspectorPage(ctx, sourceId) {
  const query = new URLSearchParams({ disableLocaleInfoBar: 'true', clientSourceId: sourceId });
  const frontendUrl = `inspector/devtools/devtools_app.html?${query}`;
  ctx.effect(() => ctx.locale.register('inspectorPanel', { zh, en, ja, es, fr, de, ru, pt }));
  const t = ctx.locale.bind('inspectorPanel');
  ctx.slots.inject('shell.bottom', function* () {
    const panel = createSnapshotStore('unopened');
    let opener;
    const close = () => {
      if (panel.getSnapshot() !== 'visible') return;
      panel.set('hidden');
      if (opener?.isConnected) opener.focus();
    };
    yield ctx.shortcuts.register({
      id: ID, label: () => t('toggle'), aliases: ['inspector', 'nodejs', 'devtools'],
      defaults: {
        'desktop:macos': BINDING, 'desktop:windows': BINDING, 'desktop:linux': BINDING,
        'web:macos': BINDING, 'web:windows': BINDING, 'web:linux': BINDING,
      },
      regions: ['page', 'editable', 'terminal'], modals: [],
      resolve: ({ target }) => ({ status: 'handled', run: () => {
        if (panel.getSnapshot() === 'visible') close();
        else {
          opener = target instanceof HTMLElement ? target : undefined;
          panel.set('visible');
        }
      } }),
    });
    yield ctx.slots.register({
      name: 'shell.bottom', locale: 'inspectorPanel',
      inject: () => ({
        frontendUrl, close, hooks: { panel },
        bindFrame: frame => bindInspectorKeyboard(frame, () => ctx.shortcuts.catalog.getSnapshot().find(row => row.id === ID)?.binding),
      }),
    }, InspectorPage);
  });
}
