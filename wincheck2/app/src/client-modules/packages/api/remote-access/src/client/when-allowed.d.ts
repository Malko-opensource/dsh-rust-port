import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { HostObservable } from "../../../../client/ui-slots/src/client/index.js";
export type AccessEffect = (() => void) | Iterable<() => void, void, void>;
export declare function whenAllowed(ctx: Context, answer: HostObservable<boolean>, callback: () => AccessEffect, label: string): () => void;
