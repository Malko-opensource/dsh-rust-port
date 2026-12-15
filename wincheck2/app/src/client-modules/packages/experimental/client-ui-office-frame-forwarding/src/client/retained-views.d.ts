import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { PreviewProps } from "../../../../../../client-type-fragments/packages/experimental/client-ui-office-frame-forwarding/src/client/Preview.js";
export interface RetainedOfficeView {
    readonly key: number;
    readonly target: HTMLDivElement;
    readonly props: PreviewProps;
    readonly attached: boolean;
}
export declare class RetainedOfficeViews implements ObservableSnapshot<readonly RetainedOfficeView[]> {
    private readonly onError;
    private readonly held;
    private readonly listeners;
    private current;
    private nextKey;
    private disposed;
    constructor(onError?: (error: unknown) => void);
    readonly getSnapshot: () => readonly RetainedOfficeView[];
    readonly subscribe: (listener: () => void) => () => void;
    private notify;
    attach(signal: AbortSignal, mount: HTMLDivElement, props: PreviewProps): () => void;
    update(signal: AbortSignal, props: PreviewProps): void;
    dispose(): void;
}
