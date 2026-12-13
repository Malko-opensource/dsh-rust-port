import { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { CordisTreeSnapshot } from "./snapshot.js";
import { type CordisTreeLimits } from "./collector.js";
export type CordisTreeSnapshotListener = (snapshot: CordisTreeSnapshot) => void;
export declare function observeCordisTree(ctx: Context, listener: CordisTreeSnapshotListener, limits: CordisTreeLimits): () => void;
