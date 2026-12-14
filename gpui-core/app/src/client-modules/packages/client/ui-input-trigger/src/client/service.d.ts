import type {} from "../../../../../../client-types/packages/client/locale/src/client/index.js";
import { Service } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { InputTriggerSource } from "../types.js";
import { InputTriggerController } from "./controller.js";
import type { InputTriggerServiceContract } from "./contract.js";
export declare class InputTriggerService extends Service implements InputTriggerServiceContract {
    static inject: string[];
    private readonly live;
    constructor(ctx: Context);
    registerSource(src: InputTriggerSource): () => void;
    sessionOf(actx: ClientContext): InputTriggerController;
    private sessions;
}
