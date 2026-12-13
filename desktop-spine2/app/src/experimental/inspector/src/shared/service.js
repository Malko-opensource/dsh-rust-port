// Generated port of packages/experimental/inspector/src/shared/service.ts @841f76d (TypeScript types stripped, imports
// pointed at the product's carried copies under app/src/client-modules and app/src/ported). Logic unchanged.
/** Cordis service API shared by the Host and Client plugin faces. */
import { createQueryCordisRuntimeTreeReader } from './bridge/query-reader.js';
/**
 * Create the shared service façade without exposing the carrier implementation.
 * @param connection - Realm-local observation and query transport.
 * @returns The Cordis service value.
 */
export function createInspectorService(connection) {
    return {
        publish: (topic, payload, monotonicMs) => { connection.publish(topic, payload, monotonicMs); },
        cordis: createQueryCordisRuntimeTreeReader(connection),
    };
}
