import { type InspectorPickTarget } from "./pick-match.js";
export declare class InspectorChatPicker {
    private readonly getRoot;
    private readonly owner;
    private readonly picked;
    private readonly cancelled;
    private readonly released;
    private mask;
    private overlay;
    private root;
    private observing;
    private resizing;
    constructor(getRoot: () => HTMLElement | undefined, owner: HTMLElement, picked: (target: InspectorPickTarget) => boolean, cancelled: () => void, released: () => void);
    start(): boolean;
    dispose(): void;
    private currentRoot;
    private readonly position;
    private readonly verify;
    private hit;
    private readonly hide;
    readonly cancel: () => void;
    private readonly move;
    private readonly suppress;
    private readonly click;
    private readonly wheel;
    private readonly keydown;
}
