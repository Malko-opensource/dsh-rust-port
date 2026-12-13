import { type ScriptRealm, type ScriptRealmCreateOptions, type ScriptRealmFactory, type ScriptRealmId, type ScriptRealmScript } from "../../../script-realm/src/client/index.js";
export interface IFrameScriptRealmOptions {
    readonly document: Document;
}
export declare class IFrameScriptRealm implements ScriptRealm {
    private readonly frame;
    readonly window: Window;
    readonly document: Document;
    private readonly pageDocument;
    private readonly options;
    readonly id: ScriptRealmId;
    private closed;
    private disposal;
    private readonly pending;
    private readonly abort;
    constructor(frame: HTMLIFrameElement, window: Window, document: Document, pageDocument: Document, options: ScriptRealmCreateOptions);
    expose(bindings: Readonly<Record<string, unknown>>): Promise<void>;
    execute(script: ScriptRealmScript): Promise<void>;
    dispose(): Promise<void>;
    private close;
    private assertLive;
    private executionError;
}
export declare function createIFrameScriptRealmFactory(options: IFrameScriptRealmOptions): ScriptRealmFactory<IFrameScriptRealm>;
