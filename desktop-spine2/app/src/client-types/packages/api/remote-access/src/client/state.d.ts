/// <reference types="react" preserve="true" />
import type { HostObservable } from "../../../../../../client-modules/packages/client/ui-slots/src/client/renderer.js";
import type { RemoteAccessFrame } from "../../../../../../gateway/declarations/packages/api/remote-access/src/types.js";
export type Baseline = Extract<RemoteAccessFrame, {
    type: 'baseline';
}>;
export declare function parseInjectedBaseline(value: unknown): Baseline | undefined;
export declare class ClientAccessState {
    private snapshot;
    constructor(initial?: Baseline);
    private readonly listeners;
    private readonly sources;
    global(action: string): HostObservable<boolean>;
    resource(kind: string, id: string, action: string): HostObservable<boolean>;
    replace(frame: Baseline): void;
    update(frame: Exclude<RemoteAccessFrame, {
        type: 'baseline';
    }>): void;
    get owner(): boolean;
    unavailable(): void;
    private cached;
    private publish;
}
