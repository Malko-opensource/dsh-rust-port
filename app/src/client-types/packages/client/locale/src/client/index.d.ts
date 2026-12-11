/// <reference types="react" preserve="true" />
import type {} from "../../../ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
import type {} from "../../../ui-renderer/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { LocalizedText } from "../../../../../../gateway/declarations/packages/util/package-manifest/src/types.js";
import { type LocaleDictOf, type LocaleNamespaceMap, type Translate, type TranslateNS } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { ConfigForm } from "../../../../../../client-modules/packages/client/ui-settings/src/client/config-form-types.js";
import { type LocaleBootstrap } from "../../../../../../ported/packages/client/locale/src/client/bootstrap.ts";
import { type BuiltInLocaleId, type LocaleId, type LocaleSettings } from "../locale-settings.js";
import type { CommonKey } from "../../../../../../ported/packages/client/locale/src/locales/zh.ts";
import { type SettingsLocaleKey } from "../../../../../../ported/packages/client/locale/src/locales/settings.ts";
export type { LanguageRowComponentProps, LanguageRowInjected } from "../../../../../../client-type-fragments/packages/client/locale/src/client/LanguageRow.js";
export type { LanguageOptionRow, LanguageRowState } from "../../../../../../ported/packages/client/locale/src/client/settings-store.ts";
export type { CommonKey } from "../../../../../../ported/packages/client/locale/src/locales/zh.ts";
export type { BuiltInLocaleId, LocaleId, LocaleSettings } from "../locale-settings.js";
export type { Translate, TranslateNS } from "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        common: CommonKey;
        'settings.locale': SettingsLocaleKey;
    }
}
export type LocaleDict = Record<string, string>;
export interface LanguageRegistration {
    id: LocaleId;
    label: string;
    fallback: LocaleId;
}
export interface LocaleDefinition {
    readonly id: LocaleId;
    readonly label: string;
    readonly fallback?: LocaleId;
}
export interface LocaleSnapshot {
    active: LocaleId;
    locales: readonly LocaleDefinition[];
    revision: number;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        locale: LocaleRuntime;
    }
    interface Events {
        'locale/change'(snapshot: LocaleSnapshot): void;
    }
}
export declare const FALLBACK_LOCALE: BuiltInLocaleId;
export declare const COMMON_NS = "common";
export declare const SETTINGS_NS = "settings.locale";
export declare class LocaleRuntime {
    private readonly bootstrap?;
    private dicts;
    private bound;
    private catalog;
    private fallbackChains;
    private snapshot;
    private listeners;
    private readonly ctx;
    private readonly host;
    private provisional;
    private preference;
    constructor(ctx: ClientContext, host?: ConfigForm<LocaleSettings>, bootstrap?: LocaleBootstrap);
    getLocale(): LocaleSnapshot;
    resolveText(text: LocalizedText): string;
    getSnapshot(): LocaleSnapshot;
    subscribe(fn: () => void): () => void;
    setLocale(id: string): void;
    addLanguage(input: LanguageRegistration): () => void;
    private adopt;
    private publishCatalog;
    private resolveActive;
    private localeList;
    private assertFallbackChain;
    private fallbackChain;
    register<N extends Extract<keyof LocaleNamespaceMap, string>>(ns: N, dicts: Record<BuiltInLocaleId, LocaleDictOf<N>> & Record<LocaleId, LocaleDictOf<N>>): () => void;
    register(ns: string, locale: string, dict: LocaleDict): () => void;
    bind<N extends Extract<keyof LocaleNamespaceMap, string>>(ns: N): TranslateNS<N>;
    bind(ns: string): Translate;
    private translate;
    private lookup;
    private publish;
}
export declare const inject: string[];
export declare function apply(ctx: ClientContext): Promise<void>;
