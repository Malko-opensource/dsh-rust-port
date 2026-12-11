import type { RuntimeScriptKey } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/cdp/ids.js";
import type { RuntimeStackTrace } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/cdp/index.js";
export type ClientScriptKeyResolver = (url: string) => RuntimeScriptKey | undefined;
export declare function captureClientConsoleStack(resolveScript: ClientScriptKeyResolver): RuntimeStackTrace | undefined;
export declare function clientErrorStack(value: unknown, resolveScript?: ClientScriptKeyResolver): RuntimeStackTrace | undefined;
export declare function parseClientStack(stack: string | undefined, resolveScript: ClientScriptKeyResolver, skipFrames: number): RuntimeStackTrace | undefined;
