/// <reference types="react" preserve="true" />
import type {} from "../../../ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
import type {} from "../../../../../../gateway/declarations/vendor/cordis/src/events.js";
import type {} from "../../../locale/src/client/index.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SnapshotSelectorHook } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { ConfigForm } from "../../../../../../client-modules/packages/client/ui-settings/src/client/config-form-types.js";
import { type IconReplacements } from "./icon-sprite.js";
import { type ThemeKey } from "../../../../../../ported/packages/client/ui-theme/src/client/locales.ts";
import { type FontFamilies, type FontRole, type FontSizes, type ThemePreference, type ThemeSettings } from "../theme-settings.js";
export type { AppearanceRowComponentProps, AppearanceRowInjected } from "../../../../../../client-type-fragments/packages/client/ui-theme/src/client/AppearanceRow.js";
export type { FontSettingsGroupProps, FontSettingsInjected } from "../../../../../../client-type-fragments/packages/client/ui-theme/src/client/FontSettingsGroup.js";
export type { AppearanceRowState, FontRowState } from "./settings-store.js";
export type { ThemeKey } from "../../../../../../ported/packages/client/ui-theme/src/client/locales.ts";
export type { FontFamilies, FontRole, FontSizes, ThemePreference, ThemeSettings } from "../theme-settings.js";
export declare const SETTINGS_NS = "settings.theme";
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        'settings.theme': ThemeKey;
    }
    interface GlobalStandardProps {
        useTheme: SnapshotSelectorHook<ThemeSnapshot>;
    }
}
export type ThemeTokens = Record<string, string>;
export interface ThemeTokenModes {
    light: string;
    dark: string;
}
export type ThemeTokenOverrides = Record<string, ThemeTokenModes>;
export interface ThemeDefinition {
    id: string;
    colorScheme: 'light' | 'dark';
    tokens: ThemeTokens;
    icons?: IconReplacements | undefined;
}
export interface ThemeSnapshot {
    preference: ThemePreference;
    fontSizes: FontSizes;
    fontFamilies: FontFamilies;
    active: ThemeDefinition;
    themes: readonly ThemeDefinition[];
    revision: number;
}
export interface ThemeTokenInspection {
    name: string;
    description: string;
    valueType: string;
    requiresLightAndDark: boolean;
    cssVariable?: string;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        theme: ThemeRuntime;
    }
    interface Events {
        'theme/change'(snapshot: ThemeSnapshot): void;
    }
}
export declare class ThemeRuntime {
    private readonly ctx;
    private readonly host;
    private themes;
    private preference;
    private fontSizes;
    private fontFamilies;
    private revision;
    private pendingWrites;
    private snapshot;
    private readonly media;
    private readonly overrides;
    private overrideSeq;
    constructor(ctx: ClientContext, host: ConfigForm<ThemeSettings>);
    getTheme(): ThemeSnapshot;
    exportInspectTokens(): ThemeTokenInspection[];
    setTheme(id: string): void;
    setFontSize(role: FontRole, px: number): void;
    private adjustFontSizes;
    setFontFamily(role: FontRole, value: string): void;
    private write;
    private adopt;
    register(definition: ThemeDefinition): () => void;
    overrideTokens(source: string, tokens: ThemeTokenOverrides): () => void;
    private buildSnapshot;
    private composeActive;
    private publish;
}
export declare const inject: string[];
export declare function apply(ctx: ClientContext): void;
