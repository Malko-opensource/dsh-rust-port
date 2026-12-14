import type { Branded } from "../../../util/brand/src/index.js";
export type SpeechProviderId = Branded<'SpeechProviderId'>;
export interface SpeechSetupEstimate {
    readonly recommendedDiskBytes: number;
    readonly expectedMemoryBytes: number;
    readonly minimumMinutes: number;
    readonly maximumMinutes: number;
}
export interface SpeechProviderInfo {
    readonly id: SpeechProviderId;
    readonly name: string;
    readonly location: 'host-local' | 'cloud';
    readonly languages: readonly string[];
    readonly setupEstimate?: SpeechSetupEstimate;
    readonly downloadSources?: readonly string[];
}
export type SpeechPreparationStepKind = 'check' | 'model' | 'vad' | 'verify' | 'load';
export interface SpeechPreparationStep {
    readonly kind: SpeechPreparationStepKind;
    readonly status: 'pending' | 'running' | 'complete' | 'failed' | 'cancelled';
    readonly startedAt?: number;
}
export interface SpeechDownloadFailure {
    readonly resource: string;
    readonly source: string;
    readonly reason: 'network' | 'dns' | 'timeout' | 'certificate' | 'http' | 'integrity' | 'storage' | 'unknown';
    readonly code?: string;
    readonly status?: number;
}
export type SpeechUnavailableReason = 'sign-in-required';
export type SpeechPreparationState = ({
    readonly phase: 'unprepared' | 'ready' | 'standby' | 'cancelled';
} | {
    readonly phase: 'unavailable';
    readonly reason: SpeechUnavailableReason;
} | {
    readonly phase: 'downloading';
    readonly resource: string;
    readonly completedBytes: number;
    readonly totalBytes?: number;
} | {
    readonly phase: 'checking' | 'loading' | 'waking' | 'cancelling';
    readonly startedAt: number;
} | {
    readonly phase: 'failed';
    readonly message: string;
    readonly download?: SpeechDownloadFailure;
}) & {
    readonly step?: SpeechPreparationStepKind;
    readonly steps?: readonly SpeechPreparationStep[];
};
export interface SpeechProviderView extends SpeechProviderInfo {
    readonly preparation: SpeechPreparationState;
}
export type SpeechAutomaticChoice = 'auto';
export interface SpeechSelection {
    readonly mode: 'auto' | 'explicit';
    readonly providerId: SpeechProviderId;
    readonly language: string;
}
export interface SpeechSelectionPatch {
    readonly providerId?: SpeechProviderId | SpeechAutomaticChoice;
    readonly language?: string;
}
export type SpeechFailureCode = 'sign-in-required' | 'api-key-invalid' | 'rate-limited' | 'quota-exceeded' | 'service-unavailable' | 'invalid-audio' | 'timeout' | 'service-error';
export interface SpeechSnapshot {
    readonly providers: readonly SpeechProviderView[];
    readonly selection: SpeechSelection;
}
export interface SpeechPreparationOptions {
    readonly downloadSource?: string;
}
export interface SpeechPreparation {
    snapshot(): SpeechPreparationState;
    subscribe(listener: () => void): () => void;
    prepare(options?: SpeechPreparationOptions): void;
    cancel(): Promise<void>;
}
export interface SpeechInput {
    readonly audio: Uint8Array;
    readonly language: string;
}
export interface Transcript {
    readonly text: string;
    readonly audioSeconds: number;
    readonly inferenceSeconds: number;
}
export interface SpeechProvider {
    readonly info: SpeechProviderInfo;
    readonly preparation?: SpeechPreparation;
    transcribe(input: SpeechInput, signal: AbortSignal): Promise<Transcript>;
}
export interface SpeechRequest {
    readonly audio: Uint8Array;
    readonly providerId?: SpeechProviderId;
    readonly language?: string;
}
export interface SpeechSpec extends SpeechInput {
    readonly provider: SpeechProvider;
}
