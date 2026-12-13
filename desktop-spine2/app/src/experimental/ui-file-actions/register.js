// Port of packages/client/ui-file-actions/src/client/index.ts @ 841f76d: original-file actions independent of menu or
// image component ownership. Same provided service, inject list, slots, icon keys, menus and effect labels as the
// original; the desktop adapter is the `window.dshDesktop.fileActions` bridge, when the shell supplies one.
import { IconCopyOutlineRegular, IconDownloadOutlineRegular, IconSaveOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { BrowserFileActions } from '../../client-modules/packages/client/ui-file-actions/src/client/files.js';
import { de, en, es, fr, ja, pt, ru, zh } from '../../ported/packages/client/ui-file-actions/src/client/locales.ts';
import { registerFileMenus } from './context-menus.js';

export const name = '@deepseek-ai/dsh-client-ui-file-actions';
/** The native adapter is optional; Web uses its own download and save capabilities. */
export const inject = [];

/** @param ctx - plugin-owned Client context. */
export function apply(ctx) {
  const desktop = window.dshDesktop?.fileActions;
  const actions = new BrowserFileActions(desktop);
  ctx.provide('fileActions', actions);
  ctx.effect(() => () => { actions.dispose(); }, 'file actions: lifetime');
  ctx.inject(['contextMenus', 'slots', 'locale', 'remote', 'remote.workspaceFiles', 'remote.session'], (child) => {
    child.effect(() => child.locale.register('fileActions', { zh, en, ja, es, fr, de, ru, pt }), 'file actions: locale');
    child.slots.inject('contextMenu.icon', function* () {
      for (const [key, Icon] of Object.entries({
        'file-actions.copy': IconCopyOutlineRegular, 'file-actions.download': IconDownloadOutlineRegular,
        'file-actions.save': IconSaveOutlineRegular,
      })) yield child.slots.register({ name: 'contextMenu.icon', key }, Icon);
    });
    registerFileMenus(child, actions, child.locale.bind('fileActions'));
  });
}
