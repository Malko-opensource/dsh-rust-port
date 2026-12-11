/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { DocumentZoomLabels } from "../../../../../../../ported/packages/client/ui-primitives/src/client/document-zoom.ts";
export type ZoomPreference = {
    readonly kind: 'fit-width';
} | {
    readonly kind: 'fixed';
    readonly scale: number;
};
export declare const FIT_WIDTH: ZoomPreference;
export interface ZoomLabels extends DocumentZoomLabels {
    readonly fitWidth: string;
}
