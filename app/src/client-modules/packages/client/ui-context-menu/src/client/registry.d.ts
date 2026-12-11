import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { MenuContribution, MenuResolution, ContextMenuTarget, ContextMenuTargetMap } from "./types.js";
export declare class MenuRegistry {
    private readonly failed;
    private readonly timeoutMs;
    private readonly kindsSource;
    readonly registeredKinds: ObservableSnapshot<readonly (keyof ContextMenuTargetMap)[]>;
    private readonly providers;
    private readonly occurrences;
    private disposed;
    constructor(failed: (message?: string) => void, timeoutMs?: () => number | undefined);
    register<K extends keyof ContextMenuTargetMap>(input: MenuContribution<K>): () => void;
    resolve(target: ContextMenuTarget): MenuResolution;
    dispose(): void;
    private publishKinds;
}
