import type { SessionProjectionMap } from "../../../../../../../gateway/declarations/packages/session/session-projection/src/types.js";
import type { SessionSeqCursor } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
export type { SessionProjectionMap } from "../../../../../../../gateway/declarations/packages/session/session-projection/src/types.js";
export type UseProjection = {
    <K extends Extract<keyof SessionProjectionMap, string>>(key: K): SessionProjectionMap[K] | undefined;
    <K extends Extract<keyof SessionProjectionMap, string>, S>(key: K, selector: (value: SessionProjectionMap[K] | undefined) => S, eq?: (a: S, b: S) => boolean): S;
};
export interface ProjectionsBaseline {
    asOfSeq: SessionSeqCursor;
    values: Readonly<Record<string, unknown>>;
}
export declare class ProjectionValueStore {
    private readonly rows;
    private readonly channels;
    private valuesCache;
    private readonly anyNotifier;
    faceOf(key: string): ObservableSnapshot<unknown>;
    get(key: string): unknown;
    seqOf(key: string): SessionSeqCursor | undefined;
    values(): Readonly<Partial<SessionProjectionMap>>;
    subscribeAny(listener: () => void): () => void;
    apply(key: string, value: unknown, seq: SessionSeqCursor): void;
    applyCached(values: Readonly<Record<string, unknown>>): void;
    seed(baseline: ProjectionsBaseline): void;
    clear(): void;
    private changed;
    private channel;
}
