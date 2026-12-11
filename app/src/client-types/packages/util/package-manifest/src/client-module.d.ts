export interface ClientModuleMeta {
    readonly stylesheets?: Readonly<Record<string, ClientModuleStylesheetDescriptor>>;
}
export interface ClientModuleStylesheetDescriptor {
    readonly text: (context: ClientModuleStyleContext) => string;
}
export interface ClientModuleStyleContext {
    asset(reference: string): string;
}
export type ClientModuleMetaFactory = () => ClientModuleMeta;
export interface ClientBundleRequire {
    (specifier: string): unknown;
    async(specifier: string, options?: ClientAsyncRequireOptions): Promise<unknown>;
    asset(reference: string): string;
}
export interface ClientAsyncRequireOptions {
    readonly deps?: readonly string[];
}
export type ClientModuleFactory = (require: ClientBundleRequire) => Record<string, unknown>;
export interface DshClientModuleManifest {
    readonly id: string;
    readonly chunk?: string;
    readonly deps?: readonly string[];
    readonly factory: ClientModuleFactory;
    readonly meta?: ClientModuleMetaFactory;
}
