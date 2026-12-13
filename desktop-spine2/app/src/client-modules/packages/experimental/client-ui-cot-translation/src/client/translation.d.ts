import type { TranslationRequest } from "../../../../../../gateway/declarations/packages/experimental/translator/src/types.js";
interface Fragment {
    text: string;
    suffix: string;
    complete: boolean;
}
export interface TranslationState {
    text: string;
    pending: boolean;
    failed: boolean;
}
export type TranslateText = (request: TranslationRequest, signal: AbortSignal) => Promise<string>;
export declare function reasoningFragments(text: string, running: boolean, maxTextChars: number): Fragment[];
export declare class ReasoningTranslation {
    private readonly selection;
    private readonly maxTextChars;
    private readonly translate;
    private readonly publish;
    private readonly controller;
    private readonly cache;
    private fragments;
    private pending;
    private failed;
    constructor(selection: Pick<TranslationRequest, 'provider' | 'targetLanguage'>, maxTextChars: number, translate: TranslateText, publish: (state: TranslationState) => void);
    update(text: string, running: boolean): void;
    retry(): void;
    dispose(): void;
    private isDisposed;
    private emit;
    private run;
}
export {};
