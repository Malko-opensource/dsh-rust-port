import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "./locales.js";
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "voice-input": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["voice-input"];
    }
}
import type { SpeechCatalog } from "../../../../../../gateway/declarations/packages/experimental/api-speech-to-text/src/types.js";
import type { SpeechProviderView } from "../../../../../../gateway/declarations/packages/experimental/speech-to-text/src/types.js";
import type { PropsLocale } from "../../../../client/ui-slots/src/client/index.js";
import type { NS } from "./locales.js";
export type VoiceGuidance = 'install' | 'install-or-sign-in' | 'sign-in' | 'unavailable';
export declare function selectedProvider(catalog: SpeechCatalog | null): SpeechProviderView | undefined;
export declare function localProvider(catalog: SpeechCatalog | null): SpeechProviderView | undefined;
export declare function canRecord(provider: SpeechProviderView | undefined): boolean;
export declare function voiceGuidance(catalog: SpeechCatalog | null, connected: boolean): VoiceGuidance | null;
export declare function providerLabel(provider: SpeechProviderView, t: PropsLocale<typeof NS>['t']): string;
export declare function offeredLanguages(catalog: SpeechCatalog | null, order: readonly string[]): string[];
