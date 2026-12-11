/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
export {};
/// <reference types="react" preserve="true" />
import type { PropsLocale, PropsRuntime, PropsStore } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { createLanguageRowStore } from "../../../../../../ported/packages/client/locale/src/client/settings-store.ts";
export interface LanguageRowInjected {
    /** Switch the active locale (a registered locale id). */
    setLocale: (id: string) => void;
}
export type LanguageRowComponentProps = PropsRuntime<'settings.general.item'> & PropsStore<ReturnType<typeof createLanguageRowStore>> & PropsLocale<'settings.locale'> & LanguageRowInjected;
export {};
