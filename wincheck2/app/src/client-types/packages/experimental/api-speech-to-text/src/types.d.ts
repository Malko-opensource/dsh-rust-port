import type { SpeechFailureCode, SpeechProviderId, SpeechSnapshot } from "../../speech-to-text/src/types.js";
declare module "../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'speech/invalid-audio': {
            readonly reason: string;
        };
        'speech/transcription-failed': {
            readonly reason: string;
            readonly code?: SpeechFailureCode;
        };
    }
}
export interface TranscriptionRequest {
    readonly audioBase64: string;
    readonly providerId?: SpeechProviderId;
    readonly language?: string;
}
export interface SpeechCatalog extends SpeechSnapshot {
    readonly maxAudioBytes: number;
    readonly maxDurationSeconds: number;
}
