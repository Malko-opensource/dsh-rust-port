// Generated port of packages/experimental/inspector/src/client/cdp/index.ts @841f76d (TypeScript types stripped, imports
// pointed at the product's carried copies under app/src/client-modules and app/src/ported). Logic unchanged.
/** Source-side CDP capability declarations for the browser Client realm. */
import { consoleBridgeCapability } from '../../../../../client-modules/packages/experimental/inspector/src/client/cdp/console.js';
import { debuggerBridgeCapability } from '../../../../../client-modules/packages/experimental/inspector/src/client/cdp/debugger.js';
import { heapProfilerBridgeCapability } from '../../../../../client-modules/packages/experimental/inspector/src/client/cdp/heap-profiler.js';
import { profilerBridgeCapability } from '../../../../../client-modules/packages/experimental/inspector/src/client/cdp/profiler.js';
import { runtimeBridgeCapability } from './runtime.js';
import { sourcesBridgeCapability } from '../../../../../client-modules/packages/experimental/inspector/src/client/cdp/sources.js';
/**
 * Describe Client operations that require Worker-to-page bridge messages.
 * @param origin - Origin assigned to the synthetic execution context.
 * @param hasSources - Whether the Client bundle source was discovered.
 * @returns Capabilities included in the Client source handshake.
 */
export function bridgeCapabilities(origin, hasSources) {
    return [
        runtimeBridgeCapability(origin),
        consoleBridgeCapability(),
        sourcesBridgeCapability(hasSources),
        debuggerBridgeCapability(),
        profilerBridgeCapability(),
        heapProfilerBridgeCapability(),
    ].filter((capability) => capability !== undefined);
}
