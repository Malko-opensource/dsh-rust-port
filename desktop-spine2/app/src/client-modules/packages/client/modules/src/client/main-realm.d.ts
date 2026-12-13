import type { ScriptRealm } from "../../../script-realm/src/client/index.js";
export declare class MainScriptRealm implements Pick<ScriptRealm, 'id' | 'execute' | 'dispose'> {
    private readonly loadBundle;
    readonly id: ScriptRealm["id"];
    private readonly pending;
    private closed;
    private disposal;
    constructor(loadBundle?: (url: string) => Promise<void>);
    execute(script: Parameters<ScriptRealm['execute']>[0]): Promise<void>;
    dispose(): Promise<void>;
}
