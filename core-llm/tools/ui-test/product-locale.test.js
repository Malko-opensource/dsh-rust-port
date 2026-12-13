import { afterEach, expect, it } from 'vitest';
import { Context } from '../../app/src/ported/vendor/cordis/src/index.js';
import { installProductLocale, SETTINGS_NS } from '../../app/src/product-locale.js';
import * as settings from '../../app/src/ported/packages/client/locale/src/locales/settings.ts';
import * as common from '../../app/src/ported/packages/client/locale/src/locales/index.ts';

let ctx;
afterEach(async () => {
  await ctx?.fiber.dispose();
  ctx = undefined;
});

it('installs settings labels for every shipped language and retains the shared lookup and owner lifetime', async () => {
  ctx = new Context();
  const locale = installProductLocale(ctx, { languages: ['en'], preference: null });
  const translate = locale.bind(SETTINGS_NS);
  for (const { id } of locale.getSnapshot().locales) {
    locale.setLocale(id);
    expect(translate('language.title')).toBe(settings[id]['language.title']);
    expect(translate('retry')).toBe(common[id].retry);
  }
  locale.setLocale('en');
  const plugin = ctx.plugin(scope => {
    scope.effect(() => locale.register('feature', 'en', { own: 'Feature label' }), 'feature: dictionaries');
  });
  const feature = locale.bind('feature');
  expect(feature('own')).toBe('Feature label');
  await plugin.ctx.fiber.dispose();
  expect(feature('own')).toBe('own');
  expect(translate('language.title')).toBe('Language');
});
