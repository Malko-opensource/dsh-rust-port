import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import { type FontFamilies, type FontSizes, type ThemePreference } from "../theme-settings.js";
export interface AppearanceRowState {
    preference: ThemePreference;
    revision: number;
}
type AppearanceRowActions = {
    sync: (draft: AppearanceRowState, preference: ThemePreference, revision: number) => void;
};
export declare function createAppearanceRowStore(): EngineStoreHandle<AppearanceRowState, AppearanceRowActions>;
export interface FontRowState {
    fontSizes: FontSizes;
    fontFamilies: FontFamilies;
    revision: number;
}
type FontRowActions = {
    sync: (draft: FontRowState, fontSizes: FontSizes, fontFamilies: FontFamilies, revision: number) => void;
};
export declare function createFontRowStore(): EngineStoreHandle<FontRowState, FontRowActions>;
export {};
