/// <reference types="react" preserve="true" />
import type { HostObservable } from "../../../../client/ui-slots/src/client/renderer.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ForgeExtensionState, ForgeLensId } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
import { type ChangesParams, type ChangesTarget } from "./changes-address.js";
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        forgeChanges: ForgeChangesService;
    }
}
export interface ForgeLensDescription {
    readonly id: ForgeLensId;
    readonly title: () => string;
    readonly order?: number;
}
export interface ForgeLineAnnotation {
    readonly key: string;
    readonly place: {
        readonly side: 'L' | 'R';
        readonly startLine: number;
        readonly endLine: number;
    } | 'file';
    readonly digest?: string;
    readonly version: string | number;
}
export interface ForgeAnnotationSource {
    readonly id: string;
    readonly order?: number;
    observe(target: ChangesTarget): HostObservable<ReadonlyMap<string, readonly ForgeLineAnnotation[]>>;
}
export interface ForgeChangesSidebar {
    readonly mounted: () => SessionId | undefined;
    readonly openResource: (address: string, params: ChangesParams | undefined) => void;
}
export declare class ForgeChangesService {
    private readonly sidebar;
    readonly extensions: HostObservable<ForgeExtensionState | null>;
    readonly kinds: {
        readonly changes: string;
    };
    readonly lenses: HostObservable<readonly ForgeLensDescription[]>;
    readonly annotationSources: HostObservable<readonly ForgeAnnotationSource[]>;
    private readonly lensEntries;
    private readonly sourceEntries;
    constructor(sidebar: ForgeChangesSidebar, extensions: HostObservable<ForgeExtensionState | null>, kinds: {
        readonly changes: string;
    });
    address(target: ChangesTarget): string;
    parse(address: string): ChangesTarget | undefined;
    open(target: ChangesTarget, params?: ChangesParams): void;
    describeLens(description: ForgeLensDescription): () => void;
    registerAnnotations(source: ForgeAnnotationSource): () => void;
}
