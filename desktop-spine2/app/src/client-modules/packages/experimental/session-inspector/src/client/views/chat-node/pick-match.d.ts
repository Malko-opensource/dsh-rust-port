import type { InspectorChatTarget } from "../objects.js";
export interface InspectorPickTarget extends InspectorChatTarget {
    readonly anchorSeq?: number;
    readonly nodeKind?: string;
}
export interface InspectorElementMatch {
    readonly element: HTMLElement;
    readonly target: InspectorPickTarget;
}
export declare function matchChatElement(element: Element, root: HTMLElement): InspectorElementMatch | undefined;
export declare function matchChatNodeRow(target: InspectorPickTarget, rows: ReadonlyMap<string, InspectorChatTarget>): string | undefined;
