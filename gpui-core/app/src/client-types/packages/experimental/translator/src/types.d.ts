import type { SessionId, SessionSeq } from "../../../../../gateway/declarations/packages/core/session/src/types.js";
export type AnonymousTranslationProvider = 'google' | 'bing';
export type PaidTranslationProvider = 'deepseek-account' | 'deepseek-official';
export type TranslationProvider = AnonymousTranslationProvider | PaidTranslationProvider;
export interface TranslationRequest {
    readonly text: string;
    readonly targetLanguage: string;
    readonly sourceLanguage?: string;
    readonly provider?: TranslationProvider;
    readonly sessionId?: SessionId;
}
interface TranslationSpecFields {
    readonly text: string;
    readonly targetLanguage: string;
    readonly sourceLanguage: string;
    readonly sessionId?: SessionId;
}
export interface AnonymousTranslationSpec extends TranslationSpecFields {
    readonly provider: AnonymousTranslationProvider;
}
export interface PaidTranslationSpec extends TranslationSpecFields {
    readonly provider: PaidTranslationProvider;
    readonly sessionId: SessionId;
}
export type TranslationSpec = AnonymousTranslationSpec | PaidTranslationSpec;
export interface TranslationIdentity {
    readonly provider: string;
    readonly text: string;
    readonly sourceLanguage: string;
    readonly targetLanguage: string;
    readonly recipe: string;
}
export interface TranslationRequestRecord extends TranslationIdentity {
    readonly metadata?: Record<string, unknown>;
}
export interface TranslationResultRecord {
    readonly requestSeq: SessionSeq;
    readonly text: string;
}
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface PluginRecordMap {
        'plugin:translator/request': TranslationRequestRecord;
        'plugin:translator/result': TranslationResultRecord;
    }
}
export type TranslationErrorCode = 'TRANSLATION_TEXT_LIMIT' | 'TRANSLATION_HTTP_ERROR' | 'TRANSLATION_INVALID_RESPONSE' | 'TRANSLATION_RESPONSE_LIMIT' | 'TRANSLATION_REQUEST_FAILED' | 'TRANSLATION_TIMEOUT' | 'TRANSLATION_SESSION_REQUIRED' | 'TRANSLATION_SESSION_INACTIVE' | 'TRANSLATION_STORAGE_ERROR' | 'TRANSLATION_UNAVAILABLE';
export {};
