import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
export type { RemoteAccessAction, RemoteAccessEndpoint, RemoteAccessFrame, RemoteAccessGrant, RemoteAccessResource, TypertResourceKind, } from "../../../../../../gateway/declarations/packages/api/remote-access/src/types.js";
export type { AccessEffect, ClientRemoteAccess, RemoteEndpoint } from "./mount.js";
export declare const inject: string[];
export declare function apply(ctx: Context): Promise<() => Promise<void>>;
