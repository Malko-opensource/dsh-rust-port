import type {} from "./ported/packages/client/locale/src/client/index.locale.js";
import type { LocaleBootstrap } from "./ported/packages/client/locale/src/client/bootstrap.ts";
type LocalizedText = string | { readonly en: string; readonly [locale: string]: string }

import type { LocaleDictOf, LocaleNamespaceMap, Translate, TranslateNS } from "./ported/packages/client/ui-slots/src/client/locale-types.js";
export type { Translate, TranslateNS } from "./ported/packages/client/ui-slots/src/client/locale-types.js";
declare const LOCALE_IDS: readonly ["zh", "en"];
export type BuiltInLocaleId = typeof LOCALE_IDS[number]
export type LocaleId = string
export interface LocaleSettings {
  /** Explicit locale selection; absence delegates to the browser. */
  preference?: LocaleId
}

export type LocaleDict = Record<string, string>
export interface LanguageRegistration {
  /** Stable BCP 47-style id stored as the locale preference. */
  id: LocaleId
  /** Display name written in the represented language. */
  label: string
  /** Registered language consulted when this language lacks a dictionary key. */
  fallback: LocaleId
}
export interface LocaleDefinition {
  /** Stable id persisted by {@link LocaleRuntime.setLocale}. */
  readonly id: LocaleId
  /** Display name written in the represented language. */
  readonly label: string
  /** Next language in the per-key fallback chain; absent only for English. */
  readonly fallback?: LocaleId
}
export interface LocaleSnapshot {
  /** Active locale id. */
  active: LocaleId
  /** Selectable locales in display order. */
  locales: readonly LocaleDefinition[]
  /** Monotonic change counter (registry or active changes). */
  revision: number
}

interface ConfigFormSnapshot<T> { value: T | undefined; }
interface ConfigForm<T> { getSnapshot(): ConfigFormSnapshot<T>; subscribe(listener: () => void): () => void; set(field: string, value: unknown): Promise<boolean>; }
interface ClientContext { effect(install: () => () => void, label: string): unknown; emit(event: 'locale/change', snapshot: LocaleSnapshot): unknown; }
interface DesktopLocaleContext extends ClientContext { provide(name: 'locale', locale: LocaleRuntime): unknown; }
export declare const FALLBACK_LOCALE: BuiltInLocaleId;
export declare const COMMON_NS: "common";
export declare const SETTINGS_NS: "settings.locale";
export declare class LocaleRuntime {
  constructor(ctx: ClientContext, host?: ConfigForm<LocaleSettings>, bootstrap?: LocaleBootstrap);
  getLocale(): LocaleSnapshot;
  resolveText(text: LocalizedText): string;
  getSnapshot(): LocaleSnapshot;
  subscribe(fn: () => void): () => void;
  setLocale(id: string): void;
  addLanguage(input: LanguageRegistration): () => void;
  register<N extends Extract<keyof LocaleNamespaceMap, string>>(
    ns: N,
    dicts: Record<BuiltInLocaleId, LocaleDictOf<N>> & Record<LocaleId, LocaleDictOf<N>>,
  ): () => void;
  register(ns: string, locale: string, dict: LocaleDict): () => void;
  bind<N extends Extract<keyof LocaleNamespaceMap, string>>(ns: N): TranslateNS<N>;
  bind(ns: string): Translate;
}
export declare function installProductLocale(ctx: DesktopLocaleContext, bootstrap?: LocaleBootstrap): LocaleRuntime;
