import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { BundleDetail } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
export type BundleDetailFailure = 'too-large' | 'network' | 'denied' | 'git-unavailable' | 'invalid' | 'other';
export type BundleDetailState = {
    readonly status: 'loading';
} | {
    readonly status: 'ready';
    readonly detail: BundleDetail;
} | {
    readonly status: 'error';
    readonly failure: BundleDetailFailure;
};
export type BundleDetailsState = Readonly<Record<string, BundleDetailState>>;
export declare function bundleDetailKey(name: string, version: string | undefined, language: string): string;
export declare class BundleDetailController {
    private readonly ctx;
    private readonly base;
    readonly store: SnapshotStore<BundleDetailsState>;
    private readonly reads;
    private sequence;
    private npmFileSources;
    private disposed;
    constructor(ctx: ClientContext, base: () => string);
    load(name: string, version: string | undefined, language: string, fromNpm: boolean): void;
    retry(name: string, version: string | undefined, language: string, fromNpm: boolean): void;
    image(name: string, document: string, destination: string, fromNpm: boolean): string | undefined;
    reset(): void;
    dispose(): void;
    private read;
    private publish;
}
