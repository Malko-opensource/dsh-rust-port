// Port of packages/client/ui-settings-session-log/src/client/index.ts @ 841f76d: the General settings companion of the
// Host's Session-log upload configuration. Same inject list, slots, ids, order, locale namespace and effects as the
// original: the row is registered while the Host serves the `session-log-deepseek` form, the shell notice always.
import { UploadPreference } from '../../client-modules/packages/client/ui-settings-session-log/src/client/upload-preference.js';
import { de, en, es, fr, ja, pt, ru, zh } from '../../ported/packages/client/ui-settings-session-log/src/client/locales.ts';
import UploadRow from './UploadRow.svelte';
import UploadToast from './UploadToast.svelte';

export const name = '@deepseek-ai/dsh-client-ui-settings-session-log';
/** Services used by the browser companion. */
export const inject = ['slots', 'locale', 'configForms'];

/**
 * Register the preference while its Host configuration is available.
 * @param ctx - browser plugin context.
 */
export function apply(ctx) {
  const locale = 'settings.sessionLog';
  const namespace = 'session-log-deepseek';
  ctx.effect(() => ctx.locale.register(locale, { en, zh, ja, es, fr, de, ru, pt }));
  const form = ctx.configForms.get(namespace);
  const preference = new UploadPreference(form);
  const face = () => ({
    hooks: { upload: form, mutation: preference.state },
    setEnabled: enabled => preference.setEnabled(enabled),
    dismiss: () => { preference.dismiss(); },
  });
  ctx.effect(() => ctx.configForms.whileServed([namespace], () => ctx.slots.inject('settings.general.group.data.item', () =>
    ctx.slots.register({ name: 'settings.general.group.data.item', id: namespace, order: 90, locale, inject: face }, UploadRow))));
  ctx.slots.inject('shell.overlay', () => ctx.slots.register({
    name: 'shell.overlay', id: 'session-log-upload-toast', locale, inject: face,
  }, UploadToast));
}
