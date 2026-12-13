import { LocaleRuntime } from '../../app/src/product-locale.js';
import * as browser from '../../app/src/ported/packages/client/ui-sidebar-browser/src/client/locales.js';
import type { LocaleDictOf, PropsLocale } from '../../app/src/ported/packages/client/ui-slots/src/client/locale-types.js';

declare const locale: LocaleRuntime;
const translate = locale.bind('sidebarBrowser');
translate('load.failed.detail', { code: -1, description: 'failed' });
translate('retry');
locale.register('sidebarBrowser', browser);
locale.register('languagePack', 'fr-CA', { extra: 'Texte' });
const injected: PropsLocale<'sidebarBrowser'> = { t: translate };
injected.t('type.label');

// @ts-expect-error Known feature translators reject another feature's key.
translate('language.title');
// @ts-expect-error Each typed registration needs both baseline languages.
locale.register('sidebarBrowser', { en: browser.en });
// @ts-expect-error A shared lookup key does not become a dictionary-owned key.
const extra: LocaleDictOf<'settings.locale'> = { 'language.title': 'Language', retry: 'Retry' };
// @ts-expect-error A typed registration must supply the feature key in every baseline language.
locale.register('settings.locale', { zh: {}, en: {} });
void extra;
