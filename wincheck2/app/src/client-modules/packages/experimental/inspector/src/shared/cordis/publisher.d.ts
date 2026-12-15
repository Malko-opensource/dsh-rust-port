import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { InspectorStatePublisher } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/publisher.js";
import type { CordisTreeLimits } from "./collector.js";
export declare function publishCordisTree(ctx: Context, publisher: InspectorStatePublisher, limits: CordisTreeLimits): () => void;
