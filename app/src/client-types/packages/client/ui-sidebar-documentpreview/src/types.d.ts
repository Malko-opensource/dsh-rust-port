import type {} from "../../../../../gateway/declarations/vendor/cordis/src/events.js";
import type { Volatile } from "../../../../../gateway/declarations/vendor/cosmokit/src/volatile.js";
export interface OfficeLimits {
    maxCachedEntries: number;
    maxCachedBytes: number;
    maxPending: number;
    maxReaders: number;
}
export interface ExcelLimits {
    maxBytes: number;
    maxCells: number;
    timeoutMs: number;
}
export interface DocumentPreviewConfig {
    office: Volatile<OfficeLimits>;
    excel: Volatile<ExcelLimits>;
}
