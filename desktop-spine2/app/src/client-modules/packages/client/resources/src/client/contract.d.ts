import type { RemoteFailure, RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ResourceProtocolMap } from "../../../ui-slots/src/client/index.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface GlobalStandardProps {
        useResource: UseResource;
    }
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        resources: Resources;
    }
}
export type ResourceProtocol = Extract<keyof ResourceProtocolMap, string>;
export type ResourceStatus = 'none' | 'loading' | 'live' | 'failed';
export interface ResourceSnapshot<Value> {
    readonly status: ResourceStatus;
    readonly value: Value | undefined;
    readonly failure: RemoteFailure | undefined;
}
export type UseResource = <P extends ResourceProtocol>(address: string) => ResourceSnapshot<ResourceProtocolMap[P]>;
export interface ResourceOpenContext {
    readonly signal: AbortSignal;
}
export interface ResourceProvider<P extends ResourceProtocol> {
    readonly protocol: P;
    open(address: string, ctx: ResourceOpenContext): AsyncIterable<RemoteResult<ResourceProtocolMap[P]>>;
}
export interface Resources {
    register<P extends ResourceProtocol>(provider: ResourceProvider<P>): () => void;
    pin(address: string, signal: AbortSignal): void;
    source(address: string): ObservableSnapshot<ResourceSnapshot<unknown>>;
}
