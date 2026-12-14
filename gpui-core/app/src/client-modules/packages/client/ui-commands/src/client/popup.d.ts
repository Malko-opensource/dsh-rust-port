import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { TokenSpan } from "../../../../../../client-types/packages/client/ui-input-trigger/src/client/index.js";
import type { PopupSearchLabels, PopupSelectSpec, SelectOption } from "./contract.js";
export type TokenSegment = {
    readonly via: 'menu';
    readonly span: TokenSpan;
} | {
    readonly via: 'enter';
    readonly token: string;
};
export interface PopupSpec<TCtx> extends Pick<PopupSelectSpec, 'searchLabels'> {
    options(context: TCtx, signal: AbortSignal): Promise<readonly SelectOption[]>;
    onSelect(option: SelectOption, context: TCtx): void | Promise<void>;
}
export interface PopupSelectDeps {
    consume(segment: TokenSegment): boolean;
    focusComposer(): void;
}
export interface PopupState {
    readonly open: boolean;
    readonly command: string | null;
    readonly status: 'pending' | 'ready' | 'failed';
    readonly options: readonly SelectOption[];
    readonly search: string;
    readonly searchLabels: PopupSearchLabels | null;
    readonly active: number;
    readonly submitting: boolean;
    readonly confirming: SelectOption | null;
    readonly acknowledged: boolean;
    readonly error: string | null;
}
export declare function filterOptions(options: readonly SelectOption[], search: string): readonly SelectOption[];
export declare class PopupSelectController<TCtx = unknown> {
    private readonly deps;
    readonly state: SnapshotStore<PopupState>;
    private binding;
    constructor(deps: PopupSelectDeps);
    open(command: string, spec: PopupSpec<TCtx>, context: TCtx, segment: TokenSegment): void;
    private load;
    retry(): void;
    setSearch(search: string): void;
    move(dir: 1 | -1): void;
    highlight(index: number): void;
    select(index: number): Promise<void>;
    acknowledge(acknowledged: boolean): void;
    cancelConfirmation(): void;
    confirm(): Promise<void>;
    private settle;
    dismiss(opts?: {
        readonly focusComposer?: boolean;
    }): void;
    dispose(): void;
}
