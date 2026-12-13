/// <reference types="react" preserve="true" />
import type {} from "../../../../../../gateway/declarations/packages/api/remote-access/src/__generated_remote_client__.js";
import type {} from "../../../../client/ui-renderer/src/client/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { HostObservable } from "../../../../../../client-modules/packages/client/ui-slots/src/client/renderer.js";
import type { TypertRemoteContribution, TypertRemoteMap, TypertResourceKind } from "../../../../../../gateway/declarations/packages/typert/protocol/src/types.js";
import { type Baseline } from "./state.js";
import { type AccessEffect } from "../../../../../../client-modules/packages/api/remote-access/src/client/when-allowed.js";
export type { AccessEffect } from "../../../../../../client-modules/packages/api/remote-access/src/client/when-allowed.js";
export type RemoteEndpoint = Extract<keyof TypertRemoteMap, string>;
export interface ClientRemoteAccess {
    source(kind: TypertResourceKind, id: string, action: string): HostObservable<boolean>;
    whenAccess(action: RemoteEndpoint, callback: () => AccessEffect): () => void;
    whenResourceAccess(kind: TypertResourceKind, id: string, action: RemoteEndpoint, callback: () => AccessEffect): () => void;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        remoteAccess: ClientRemoteAccess;
    }
}
declare module "../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
    interface GlobalStandardProps {
        useRemoteAccess: (action: RemoteEndpoint) => boolean;
    }
}
export declare function mountAccess(ctx: Context, contribution: TypertRemoteContribution, initial?: Baseline): Promise<() => Promise<void>>;
