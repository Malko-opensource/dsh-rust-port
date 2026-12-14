/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { LexicalEditor } from 'lexical';
import type { QuoteSummary } from "../../../../../../../client-type-fragments/packages/client/ui-primitives/src/client/QuotePreview.js";
import type { InputState } from "./input.js";
import type { InputSubmitMode } from "./composer-submission.js";
export interface TokenSpan {
    readonly start: number;
    readonly end: number;
    readonly draftRev: number;
}
export interface ReferenceInsert {
    readonly source: string;
    readonly ref: string;
    readonly label: string;
    readonly appearance?: 'session' | 'file' | 'folder';
    readonly clipboardText: string;
}
export type DraftReference = Omit<Occurrence, 'occurrenceId'>;
export interface DraftQuote {
    readonly offset: number;
    readonly length: number;
    readonly text: string;
    readonly summary?: QuoteSummary | undefined;
}
export interface DraftCommand {
    readonly token: string;
}
export interface DraftSnapshot {
    readonly text: string;
    readonly references: readonly DraftReference[];
    readonly command?: DraftCommand;
    readonly quotes?: readonly DraftQuote[];
}
export type DraftInput = string | DraftSnapshot;
export type ArbitrateKey = 'up' | 'down' | 'enter' | 'escape' | 'tab' | 'tabBack';
export type ArbitrateOutcome = 'consumed' | 'pick-highlighted' | 'pass';
export interface ComposerKeyboard {
    readonly snapshot: InputState;
    readonly editor: LexicalEditor;
    submit(mode: InputSubmitMode, source?: 'click' | 'enter'): void;
    steerQueue(): void;
    paste(text: string): void;
    caretSpan(): EditSelection;
    arbitrate(key: ArbitrateKey, composing: boolean): ArbitrateOutcome;
    space(): boolean;
    dismissPopup(): void;
    recallHistory(direction: 'older' | 'newer'): boolean;
    bindFilePicker(picker: {
        available(): boolean;
        open(): void;
    }): () => void;
}
export interface EditSelection {
    readonly start: number;
    readonly end: number;
}
export interface Occurrence {
    readonly occurrenceId: number;
    readonly source: string;
    readonly ref: string;
    readonly offset: number;
    readonly length: number;
    readonly label: string;
    readonly appearance?: ReferenceInsert['appearance'];
    readonly clipboardText: string;
    readonly invalid?: boolean;
}
