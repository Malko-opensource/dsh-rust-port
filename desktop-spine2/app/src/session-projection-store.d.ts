import type { SessionProjectionMap } from '@deepseek-ai/dsh-session-projection/types';
import type { SessionSeqCursor } from '@deepseek-ai/dsh-session/types';
import type { ObservableSnapshot } from '@deepseek-ai/dsh-client-store';
export type { SessionProjectionMap } from '@deepseek-ai/dsh-session-projection/types';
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
