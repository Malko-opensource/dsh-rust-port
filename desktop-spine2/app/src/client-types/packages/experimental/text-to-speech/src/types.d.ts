import type { Branded } from "../../../util/brand/src/index.js";
export type SynthesisProviderId = Branded<'SynthesisProviderId'>;
export interface SynthesisAudioFormat {
    readonly encoding: 'pcm-s16le';
    readonly sampleRate: number;
}
export interface SynthesisProviderInfo {
    readonly id: SynthesisProviderId;
    readonly name: string;
    readonly location: 'host-local' | 'cloud';
    readonly audio: SynthesisAudioFormat;
    readonly maxCharacters: number;
    readonly voices: readonly string[];
}
export type SynthesisUnavailableReason = 'sign-in-required';
export type SynthesisAvailability = {
    readonly phase: 'ready';
} | {
    readonly phase: 'unavailable';
    readonly reason: SynthesisUnavailableReason;
} | {
    readonly phase: 'failed';
    readonly message: string;
};
export interface SynthesisAvailabilitySource {
    snapshot(): SynthesisAvailability;
    subscribe(listener: () => void): () => void;
}
export interface SynthesisProviderView extends SynthesisProviderInfo {
    readonly availability: SynthesisAvailability;
    readonly voice: string;
}
export interface SynthesisSnapshot {
    readonly providers: readonly SynthesisProviderView[];
    readonly selected: SynthesisProviderId;
}
export interface SynthesisSelectionPatch {
    readonly voice: string;
}
export type SynthesisFailureCode = 'sign-in-required' | 'api-key-invalid' | 'rate-limited' | 'quota-exceeded' | 'service-unavailable' | 'text-rejected' | 'timeout' | 'service-error';
export interface SynthesisInput {
    readonly text: string;
    readonly voice: string;
}
export interface SynthesisProvider {
    readonly info: SynthesisProviderInfo;
    readonly availability?: SynthesisAvailabilitySource;
    synthesize(input: SynthesisInput, signal: AbortSignal): AsyncIterable<Uint8Array>;
}
export interface SynthesisRequest {
    readonly text: string;
    readonly voice?: string;
}
export interface SynthesisSpec extends SynthesisInput {
    readonly provider: SynthesisProvider;
}
