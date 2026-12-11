import type { InspectorChatTarget } from "../objects.js";
export declare function displayed(element: HTMLElement): boolean;
export declare function mainChatRoot(): HTMLElement | undefined;
export declare function inChat(element: Element, root: HTMLElement): boolean;
export declare function findChatTargets(root: HTMLElement, targets: readonly InspectorChatTarget[]): readonly HTMLElement[];
