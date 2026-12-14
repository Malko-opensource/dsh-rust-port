import type {Component} from "svelte";
import type {CodeToolbarLabels} from "./generated/CodeToolbarLabels.js";
export interface ReadBlockLine {
    number: number;
    text: string;
}
export interface ReadBlockProps {
    label?: string | undefined;
    lines: readonly ReadBlockLine[];
    labels: ReadBlockLabels;
    totalLines: number;
    lang?: string | undefined;
    maxLines?: number | undefined;
    className?: string | undefined;
}
export interface ReadBlockLabels extends CodeToolbarLabels {
    window: (shown: number, total: number) => string;
    copy: string;
    copied: string;
    collapseAria: string;
    expandAria: (hidden: number) => string;
    collapse: string;
    expand: (hidden: number) => string;
}
export declare const DEFAULT_READ_MAX_LINES: 16;
declare const ReadBlock: Component<ReadBlockProps>;
export default ReadBlock;
