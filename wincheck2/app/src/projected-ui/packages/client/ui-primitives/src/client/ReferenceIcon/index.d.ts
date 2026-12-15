import type { Component as ProjectedComponent } from "svelte";
import type { IconProps } from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/props.js";
export type ReferenceIconKind = 'session' | 'file' | 'folder';
export interface ReferenceIconProps extends IconProps {
    kind: ReferenceIconKind;
}
export declare const ReferenceIconRegular: ProjectedComponent<ReferenceIconProps>;
export declare const ReferenceIconMedium: ProjectedComponent<ReferenceIconProps>;
export {};
