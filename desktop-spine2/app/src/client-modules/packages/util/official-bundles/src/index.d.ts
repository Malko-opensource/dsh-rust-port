import type { DshBundleManifest, LocalizedText } from "../../../../../gateway/declarations/packages/util/package-manifest/src/index.js";
export { CONNECTOR_BUNDLES, DEFAULT_PROFILE_BUNDLES, INSTALLATION_OWNED_PROFILE_TUPLES, ON_DEMAND_BUNDLES, OPTIONAL_BUNDLES, PROFILE_TEMPLATES, RETIRED_BUNDLES, type ProfileTemplate, } from "./bundles.js";
export { DESKTOP_ONLY_BUNDLES, EXPERIMENTAL_BUNDLES, EXTENSION_BUNDLES, HIDDEN_BUNDLES, MORE_BUNDLES, PROTECTED_PLUGINS } from "./plugin-manager.js";
export interface OfficialBundleCatalogEntry {
    readonly packageName: string;
    readonly platforms?: DshBundleManifest['platforms'];
    readonly meta: {
        readonly title: Exclude<LocalizedText, string>;
        readonly description: Exclude<LocalizedText, string>;
        readonly icon: string;
    };
}
export { OFFICIAL_CONNECTOR_CATALOG, OFFICIAL_ON_DEMAND_CATALOG } from "./catalog.generated.js";
