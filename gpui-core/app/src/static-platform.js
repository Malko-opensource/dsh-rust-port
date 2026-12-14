import * as Cordis from './ported/vendor/cordis/src/index.js';
import * as Zod from 'zod';
import * as ClientStore from "./ported/packages/client/store/src/client/index.ts";
import { STATIC_MODULE_MANIFEST_EXPORT } from "./ported/packages/client/web/src/platform.ts";
function platform(id, exports) {
    return { id, factory: () => exports };
}
function compiledModule(id, namespace) {
    const manifest = Reflect.get(namespace, STATIC_MODULE_MANIFEST_EXPORT);
    if (typeof manifest !== 'object' || manifest === null
        || !('id' in manifest) || manifest.id !== id
        || !('factory' in manifest) || typeof manifest.factory !== 'function'
        || ('meta' in manifest && manifest.meta !== undefined && typeof manifest.meta !== 'function')) {
        throw new Error(`web boot: ${id} must be built with staticLinked before shell assembly`);
    }
    return manifest;
}
export function getStaticModules() {
    return [platform('@deepseek-ai/cordis', Cordis), platform('zod', Zod),
        STATIC_MODULE_MANIFEST_EXPORT in ClientStore ? compiledModule('@deepseek-ai/dsh-client-store', ClientStore) : platform('@deepseek-ai/dsh-client-store', ClientStore)];
}
