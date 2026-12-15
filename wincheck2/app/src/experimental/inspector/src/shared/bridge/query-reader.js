// Generated port of packages/experimental/inspector/src/shared/bridge/query-reader.ts @841f76d (TypeScript types stripped, imports
// pointed at the product's carried copies under app/src/client-modules and app/src/ported). Logic unchanged.
/** Query-backed adapter for the transport-independent Cordis tree reader. */
/**
 * Create a reader that obtains the tree through the typed Inspector query protocol.
 * @param requester - Active Host or Client query connection.
 * @returns A non-CDP Cordis tree reader.
 */
export function createQueryCordisRuntimeTreeReader(requester) {
    return {
        async getTree() {
            const result = await requester.request({ op: 'cordis-tree/get' });
            return result.tree;
        },
    };
}
