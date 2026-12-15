import type { Component as ProjectedComponent } from "svelte";
import type { ReactNode } from "../../../../../../../presentation-types.js";
export declare function observeStickyMenuGroups(viewport: HTMLElement): () => void;
export declare const MenuGroup: ProjectedComponent<{
    label: string;
    children?: ReactNode;
}>;
export {};
