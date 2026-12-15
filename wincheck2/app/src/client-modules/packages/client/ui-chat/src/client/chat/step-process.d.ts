import type { ChatViewSlotProps } from "../contract/slots.js";
import type { ProcessActivitySummary } from "../contract/process-groups.js";
import type { ChatPresentationPolicy } from "../presentation-policy.js";
export declare function stepRunsGrouped(grouping: ChatPresentationPolicy['stepGrouping'], turnOpen: boolean, deferCollapse: boolean): boolean;
export declare function processTitle(summary: ProcessActivitySummary, t: ChatViewSlotProps['t']): string;
export declare function thinkingTitle(summary: ProcessActivitySummary, t: ChatViewSlotProps['t']): string;
