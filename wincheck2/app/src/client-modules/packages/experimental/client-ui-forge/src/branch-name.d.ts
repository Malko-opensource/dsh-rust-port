export declare const LOCAL_REF_PREFIX = "refs/heads/";
export declare const REMOTE_REF_PREFIX = "refs/remotes/";
export type BranchNameProblem = 'empty' | 'space' | 'character' | 'leading-dash' | 'leading-slash' | 'trailing-slash' | 'double-slash' | 'double-dot' | 'trailing-dot' | 'at' | 'at-brace' | 'dot-segment' | 'lock-segment';
export declare function branchNameProblem(name: string): BranchNameProblem | null;
export declare function branchLabel(ref: string): string;
export declare function isRemoteRef(ref: string | null): boolean;
