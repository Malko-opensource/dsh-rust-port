/// <reference types="react" preserve="true" />
import type { HostObservable } from "../../../../client/ui-slots/src/client/renderer.js";
import type { ChangesTarget } from "./changes-address.js";
import type { ForgeAnnotationSource, ForgeLineAnnotation } from "./changes-service.js";
export interface SourcedAnnotation {
    readonly source: string;
    readonly annotation: ForgeLineAnnotation;
}
export type ViewAnnotations = ReadonlyMap<string, readonly SourcedAnnotation[]>;
export declare class AnnotationView implements HostObservable<ViewAnnotations> {
    private readonly sources;
    private readonly target;
    private snapshot;
    private readonly listeners;
    private followed;
    private stopSources;
    constructor(sources: HostObservable<readonly ForgeAnnotationSource[]>, target: ChangesTarget);
    readonly getSnapshot: () => ViewAnnotations;
    readonly subscribe: (listener: () => void) => (() => void);
    private sync;
    private follow;
    private merge;
}
