/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
export {};
/// <reference types="react" preserve="true" />
import type { PropsLocale, PropsRuntime, PropsStore } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { ThemePreference } from "../../../../../../client-types/packages/client/ui-theme/src/theme-settings.js";
import type { createAppearanceRowStore } from "../../../../../../client-types/packages/client/ui-theme/src/client/settings-store.js";
export interface AppearanceRowInjected {
    /** Switch the theme preference. */
    setTheme: (id: ThemePreference) => void;
}
export type AppearanceRowComponentProps = PropsRuntime<'settings.general.item'> & PropsStore<ReturnType<typeof createAppearanceRowStore>> & PropsLocale<'settings.theme'> & AppearanceRowInjected;
export {};
