export interface ProfileTemplate {
    bundles: readonly string[];
}
export declare const PROFILE_TEMPLATES: Record<string, ProfileTemplate>;
export declare const INSTALLATION_OWNED_PROFILE_TUPLES: Readonly<Record<string, readonly string[]>>;
export declare const RETIRED_BUNDLES: ReadonlySet<string>;
export declare const DEFAULT_PROFILE_BUNDLES: readonly string[];
export declare const OPTIONAL_BUNDLES: readonly string[];
export declare const ON_DEMAND_BUNDLES: readonly string[];
export declare const CONNECTOR_BUNDLES: readonly string[];
