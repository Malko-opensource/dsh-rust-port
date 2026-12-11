import type { RuntimeRemoteObject } from "./remote-object.js";
export interface RuntimePropertyDescriptor<Handle extends string> {
    readonly name: string;
    readonly value?: RuntimeRemoteObject<Handle>;
    readonly writable?: boolean;
    readonly get?: RuntimeRemoteObject<Handle>;
    readonly set?: RuntimeRemoteObject<Handle>;
    readonly configurable: boolean;
    readonly enumerable: boolean;
    readonly wasThrown?: boolean;
    readonly isOwn?: boolean;
    readonly symbol?: RuntimeRemoteObject<Handle>;
}
export interface RuntimeInternalPropertyDescriptor<Handle extends string> {
    readonly name: string;
    readonly value?: RuntimeRemoteObject<Handle>;
}
export interface RuntimePrivatePropertyDescriptor<Handle extends string> {
    readonly name: string;
    readonly value?: RuntimeRemoteObject<Handle>;
    readonly get?: RuntimeRemoteObject<Handle>;
    readonly set?: RuntimeRemoteObject<Handle>;
}
