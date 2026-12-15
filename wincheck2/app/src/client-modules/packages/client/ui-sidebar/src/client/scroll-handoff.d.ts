import type { RefCallback } from "../../../../../../presentation-types.js";
import type { UseSectionScroller } from "./contract/slots.js";
export interface ScrollHandoff {
    readonly bindViewportRef: RefCallback<HTMLElement>;
    readonly useSectionScroller: UseSectionScroller;
}
export declare function createScrollHandoff(): ScrollHandoff;
