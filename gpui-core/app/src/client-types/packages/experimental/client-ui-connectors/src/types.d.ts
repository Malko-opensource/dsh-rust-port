import type { JsonValue } from "../../../../../gateway/declarations/packages/util/values/src/index.js";
export type Transport = 'streamable-http' | 'stdio';
export type AuthKind = 'none' | 'token' | 'oauth';
export interface DraftRow {
    readonly key: string;
    readonly value: string;
    readonly secret: boolean;
    readonly ref?: string | undefined;
}
export interface ServerDraft {
    readonly name: string;
    readonly transport: Transport;
    readonly url: string;
    readonly headers: readonly DraftRow[];
    readonly command: string;
    readonly args: readonly string[];
    readonly env: readonly DraftRow[];
    readonly cwd: string;
    readonly auth: AuthKind;
    readonly token: string;
    readonly tokenRef?: string | undefined;
    readonly clientId: string;
    readonly scope: string;
}
export type DraftProblem = 'name-invalid' | 'name-taken' | 'url-invalid' | 'command-missing' | 'token-missing' | 'row-key-missing' | 'row-key-duplicate' | 'row-key-reserved' | 'row-secret-missing' | 'authorization-header' | 'name-oauth';
export interface DraftEntry {
    readonly entry: Readonly<Record<string, JsonValue>>;
    readonly secrets: readonly {
        readonly ref: string;
        readonly value: string;
    }[];
}
export type CustomServerStatus = {
    readonly state: 'on' | 'off';
} | {
    readonly state: 'failed';
    readonly error: string;
};
export type CustomServerView = CustomServerStatus & {
    readonly id: string;
    readonly name: string;
    readonly raw?: Readonly<Record<string, JsonValue>> | undefined;
    readonly inherited: boolean;
};
export type CustomServersList = {
    readonly available: false;
} | {
    readonly available: true;
    readonly revision: string;
    readonly servers: readonly CustomServerView[];
};
declare module "../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'connectors/conflict': {
            readonly server: string;
        };
        'connectors/refused': {
            readonly server: string;
        };
    }
}
