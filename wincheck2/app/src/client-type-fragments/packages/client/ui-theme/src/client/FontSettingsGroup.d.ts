/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
export {};
/// <reference types="react" preserve="true" />
import type { PropsLocale, PropsRuntime, PropsStore } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { FontRole } from "../../../../../../client-types/packages/client/ui-theme/src/theme-settings.js";
import type { createFontRowStore } from "../../../../../../client-types/packages/client/ui-theme/src/client/settings-store.js";
export interface FontSettingsInjected {
    /** Change one role's font list (normalized by the theme service). */
    setFontFamily: (role: FontRole, value: string) => void;
    /** Change one role's font size (integer px within its FONT_SIZE_SPECS range). */
    setFontSize: (role: FontRole, px: number) => void;
}
export type FontSettingsGroupProps = PropsRuntime<'settings.general.item'> & PropsStore<ReturnType<typeof createFontRowStore>> & PropsLocale<'settings.theme'> & FontSettingsInjected;
export {};
