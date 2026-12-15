import type { ChatViewSlotProps } from "../contract/slots.js";
export declare function formatTokens(value: number, t: ChatViewSlotProps['t']): string;
export declare function formatExactTokens(value: number, t: ChatViewSlotProps['t']): string;
export declare function formatCacheHitPercent(cacheReadTokens: number, promptTokens: number, decimalPlaces?: 0 | 1): string | null;
