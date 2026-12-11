import type { Root, RootContent } from 'mdast';
export interface PositionedBlock {
    readonly node: RootContent;
    readonly key: number;
}
export interface IncrementalBlocks {
    readonly frozen: readonly PositionedBlock[];
    readonly tail: readonly PositionedBlock[];
    readonly generation: number;
}
export declare class IncrementalMarkdownParser {
    private readonly parse;
    private prevText;
    private tailStart;
    private frozen;
    private generation;
    private cached;
    private openFence;
    constructor(parse: (text: string) => Root);
    private fenceValue;
    private openFenceState;
    private updateOpenFence;
    update(text: string): IncrementalBlocks;
}
