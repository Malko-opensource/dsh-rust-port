import type { RuntimeScriptKey } from "../../../cdp/ids.js";
import type { RuntimeScript } from "../../../cdp/index.js";
export type ClientScriptDescriptor = Omit<RuntimeScript, 'executionContextId'>;
export type ClientSourceContentKind = 'source' | 'source-map';
export type ClientSourceCommand = {
    readonly op: 'list-scripts';
} | {
    readonly op: 'get-content-chunk';
    readonly scriptKey: RuntimeScriptKey;
    readonly content: ClientSourceContentKind;
    readonly offset: number;
    readonly maxBytes: number;
};
export type ClientSourceResult = {
    readonly op: 'list-scripts';
    readonly scripts: readonly ClientScriptDescriptor[];
} | {
    readonly op: 'get-content-chunk';
    readonly scriptKey: RuntimeScriptKey;
    readonly content: ClientSourceContentKind;
    readonly available: false;
} | {
    readonly op: 'get-content-chunk';
    readonly scriptKey: RuntimeScriptKey;
    readonly content: ClientSourceContentKind;
    readonly available: true;
    readonly offset: number;
    readonly nextOffset: number;
    readonly data: string;
    readonly eof: boolean;
};
export interface ClientSourceError {
    readonly code: 'invalid-request' | 'script-not-found' | 'load-failed' | 'result-too-large' | 'internal-error';
    readonly message: string;
}
