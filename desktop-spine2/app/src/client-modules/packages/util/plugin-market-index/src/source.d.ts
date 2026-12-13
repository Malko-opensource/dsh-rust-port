export interface GitMarketIndexSource {
    readonly url: string;
    readonly repository: string;
    readonly path: string;
    readonly ref?: string;
}
export declare function isGitMarketIndexSourceAddress(input: string): boolean;
export declare function parseGitMarketIndexSource(input: string): GitMarketIndexSource;
export declare function gitMarketIndexSource(input: string, path?: string, ref?: string): string;
