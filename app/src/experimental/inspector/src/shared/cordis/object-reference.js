// Generated port of packages/experimental/inspector/src/shared/cordis/object-reference.ts @841f76d (TypeScript types stripped, imports
// pointed at the product's carried copies under app/src/client-modules and app/src/ported). Logic unchanged.
/** Opaque references to live objects retained inside an observation source realm. */
import { exactObject, wireId } from '../../../../../client-modules/packages/experimental/inspector/src/shared/validation.js';
/**
 * Decode one source-local live-object reference.
 * @param value - Untrusted wire value.
 * @returns The validated opaque reference.
 */
export function parseInspectorObjectReference(value) {
    const record = exactObject(value, ['registryId', 'handle'], 'object reference');
    return {
        registryId: wireId(record.registryId, 'registryId'),
        handle: wireId(record.handle, 'handle'),
    };
}
