/// <reference types="react" preserve="true" />
import type {} from "../../../../../../../../gateway/declarations/vendor/cordis/src/events.js";
/// <reference types="react" preserve="true" />
export {};
import type {} from "../../../../../../../../client-types/packages/client/ui-chat/src/client/index.js";
export interface ToolDetailItem {
    title?: string;
    subtitle?: string;
    description?: string;
    badge?: {
        label: string;
        tone: 'neutral' | 'info' | 'success' | 'warning' | 'error';
    };
    status?: {
        value: 'completed' | 'in_progress' | 'pending';
        label: string;
    };
    previousStatus?: string;
    change?: {
        value: 'added' | 'removed' | 'updated';
        label: string;
    };
    fields: readonly {
        label: string;
        value: string;
    }[];
    lines?: readonly string[];
    markdown?: string;
    code?: {
        text: string;
        language?: string;
    };
    location?: {
        path: string;
        line?: number;
    };
    groups?: readonly {
        label: string;
        items: readonly ToolDetailItem[];
    }[];
}
export interface ToolDetailsModel {
    items: readonly ToolDetailItem[];
    /** Tight spacing for recorded entity rows. */
    compact?: boolean;
    summary?: string;
    /** Header text while expanded, omitting a receipt status shown in the body. */
    expandedSummary?: string;
    empty?: string;
    caption?: string;
    unchanged?: {
        label: string;
        items: ToolDetailsModel['items'];
    };
}
export {};
