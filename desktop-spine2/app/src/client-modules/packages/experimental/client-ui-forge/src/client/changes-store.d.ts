import { type EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ForgeBaseBranch, ForgeCommitRange, ForgeFileLayer, ForgeLocalScope } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
export interface ChangesHead {
    readonly ref: string;
    readonly name: string;
    readonly worktree: string | null;
}
export type ChangesLens = 'all' | ForgeFileLayer;
export interface ChangesTabState {
    scope: ForgeLocalScope['kind'];
    head: ChangesHead | null;
    base: ForgeBaseBranch | null;
    commits: ForgeCommitRange | null;
    lens: ChangesLens;
    filterLens: string | null;
    hideTests: boolean;
    split: boolean;
    wrap: boolean;
    navigated: number;
}
export interface ChangesState {
    byTab: Record<string, ChangesTabState>;
}
export type ChangesActions = {
    navigated: (draft: ChangesState, tabId: string, revision: number) => void;
    scoped: (draft: ChangesState, tabId: string, scope: ForgeLocalScope['kind']) => void;
    headed: (draft: ChangesState, tabId: string, head: ChangesHead | null) => void;
    rooted: (draft: ChangesState, tabId: string, worktree: string | null) => void;
    based: (draft: ChangesState, tabId: string, base: ForgeBaseBranch | null) => void;
    committed: (draft: ChangesState, tabId: string, commits: ForgeCommitRange | null) => void;
    lensed: (draft: ChangesState, tabId: string, lens: ChangesLens) => void;
    filtered: (draft: ChangesState, tabId: string, lens: string | null) => void;
    toggledTests: (draft: ChangesState, tabId: string) => void;
    toggledSplit: (draft: ChangesState, tabId: string) => void;
    toggledWrap: (draft: ChangesState, tabId: string) => void;
    forget: (draft: ChangesState, tabId: string) => void;
};
export declare const changesActions: ChangesActions;
export declare function createChangesStore(): EngineStoreHandle<ChangesState, ChangesActions>;
