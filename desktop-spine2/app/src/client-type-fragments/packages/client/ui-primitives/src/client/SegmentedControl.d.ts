/// <reference types="react" preserve="true" />
export interface SegmentedControlOption<Value extends string> {
    /** The value the owner receives when this segment is chosen. */
    value: Value;
    /** Localized segment text. */
    label: string;
    /** Whether the segment refuses selection. */
    disabled?: boolean;
    /** Localized hover text, typically why the segment is locked. */
    title?: string;
}
export {};
