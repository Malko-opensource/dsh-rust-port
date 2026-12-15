import type { PaneId } from "../contract/types.js";
import type { HalvesFit } from "../engine/geometry.js";
export declare function paneElements(root: HTMLElement): readonly (readonly [PaneId, HTMLElement])[];
export declare function measurePaneFits(root: HTMLElement, splitHiddenWhenBlocked?: boolean): ReadonlyMap<PaneId, HalvesFit>;
export declare function fitOf(fits: ReadonlyMap<PaneId, HalvesFit>, paneId: PaneId): HalvesFit;
export declare function sameFits(a: ReadonlyMap<PaneId, HalvesFit>, b: ReadonlyMap<PaneId, HalvesFit>): boolean;
