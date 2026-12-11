export interface DshPackageManifest {
    name: string;
    version: string;
    description?: string;
    icon?: string;
    private?: boolean;
    dependencies?: Record<string, string>;
    optionalDependencies?: Record<string, string>;
    peerDependencies?: Record<string, string>;
    engines?: DshEnginesManifest;
    dsh?: DshManifest;
}
export interface DshManifest {
    manifestVersion?: 1;
    bundle?: DshBundleManifest;
    profile?: DshProfileManifest;
    client?: DshClientManifest;
}
export type LocalizedText = string | {
    readonly en: string;
    readonly [locale: string]: string;
};
export interface PluginLocalizedMeta {
    readonly title?: LocalizedText;
    readonly description?: LocalizedText;
    readonly icon?: string;
    readonly error?: string;
}
export interface DshEnginesManifest {
    dsh?: string;
    node?: string;
    npm?: string;
    [engine: string]: string | undefined;
}
export interface DshBundleManifest {
    platforms?: string[];
    patch: string | string[];
    listedByDefault?: boolean;
}
export interface DshProfileManifest {
    bundles?: string[];
}
export interface DshClientManifest {
    platform: string;
    inject?: string[];
    immediately?: boolean;
    external?: string[];
}
