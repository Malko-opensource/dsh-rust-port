// Port of packages/client/ui-shortcuts/src/client/index.ts: the reference command, the General Settings row and the
// single shell overlay; commands and entry points share one declared store. Same inject list, slots, ids, command and
// effect labels as the original.
import { closeTopModal } from '../../primitives/modal-layer.ts';
import { createShortcutsStore } from '../../ported/packages/client/ui-shortcuts/src/client/store.ts';
import { de, en, es, fr, ja, pt, ru, zh } from '../../ported/packages/client/ui-shortcuts/src/client/locales.ts';
import { fixedCommands } from '../../client-modules/packages/client/ui-shortcuts/src/client/fixed.js';
import ShortcutReference from './ShortcutReference.svelte';
import ShortcutsRow from './ShortcutsRow.svelte';

export const name = '@deepseek-ai/dsh-client-ui-shortcuts';
/** Required command, locale, and slot services. */
export const inject = ['shortcuts', 'locale', 'slots'];

/**
 * Register the reference command, settings row, and single shell overlay.
 * @param ctx - plugin-owned client context.
 */
export function apply(ctx) {
  ctx.effect(() => ctx.locale.register('shortcuts', { zh, en, ja, es, fr, de, ru, pt }), 'shortcuts: dictionaries');
  const t = ctx.locale.bind('shortcuts');
  const handle = createShortcutsStore();
  const instance = handle.create();
  const store = { ...handle, create: () => instance };
  const edit = (...args) => ctx.shortcuts.edit(...args);
  const recording = (active) => ctx.shortcuts.recording(active);
  const describeBinding = binding => ctx.shortcuts.describeBinding(binding);
  for (const command of fixedCommands(t)) {
    ctx.effect(() => ctx.shortcuts.registerFixed(command), `shortcuts: ${command.id}`);
  }
  const injected = () => ({ platform: ctx.shortcuts.platform, runtime: ctx.shortcuts.runtime, edit, recording, describeBinding,
    hooks: { catalog: ctx.shortcuts.catalog, config: ctx.shortcuts.config, fixedCatalog: ctx.shortcuts.fixedCatalog } });
  ctx.slots.inject('settings.general.group.interaction.item', () => ctx.slots.register({
    name: 'settings.general.group.interaction.item', id: 'shortcuts', order: 20, locale: 'shortcuts', store,
    inject: injected,
  }, ShortcutsRow));
  ctx.slots.inject('shell.overlay', () => {
    const disposeCommand = ctx.shortcuts.register({
      id: 'shortcuts.open', label: () => t('open'), aliases: ['shortcuts', 'keyboard shortcuts'],
      defaults: {
        'desktop:macos': { code: 'Slash', modifiers: ['primary'] },
        'desktop:windows': { code: 'Slash', modifiers: ['primary'] },
        'desktop:linux': { code: 'Slash', modifiers: ['primary'] },
        'web:macos': { code: 'Slash', modifiers: ['primary'] },
        'web:windows': { code: 'Slash', modifiers: ['primary'] },
        'web:linux': { code: 'Slash', modifiers: ['primary'] },
      },
      regions: ['page', 'editable', 'terminal'], modals: ['settings', 'shortcuts'],
      resolve: ({ modal }) => {
        if (modal !== null && modal !== 'settings' && modal !== 'shortcuts') return { status: 'blocked', reason: 'modal' };
        return { status: 'handled', run: () => {
          if (modal === 'shortcuts') closeTopModal(document);
          else instance.actions.open();
        } };
      },
    });
    const disposeSlot = ctx.slots.register({
      name: 'shell.overlay', id: 'shortcuts', locale: 'shortcuts', store,
      inject: injected,
    }, ShortcutReference);
    return () => { disposeCommand(); disposeSlot(); };
  });
}
