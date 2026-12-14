import type { Branded } from "../../../../../../client-types/packages/util/brand/src/index.js";
export type ScriptRealmId = Branded<'ScriptRealmId'>;
export interface ScriptRealmScript {
    readonly url: string;
}
export interface ScriptRealm {
    readonly id: ScriptRealmId;
    expose(bindings: Readonly<Record<string, unknown>>): Promise<void>;
    execute(script: ScriptRealmScript): Promise<void>;
    dispose(): Promise<void>;
}
export interface ScriptRealmCreateOptions {
    readonly id: ScriptRealmId;
    readonly signal: AbortSignal;
}
export interface ScriptRealmFactory<R extends ScriptRealm = ScriptRealm> {
    create(options: ScriptRealmCreateOptions): Promise<R>;
}
