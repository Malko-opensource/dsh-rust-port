import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { InputTriggerSource } from "../types.js";
import type { InputTriggerController } from "./controller.js";
export interface InputTriggerServiceContract {
    registerSource(src: InputTriggerSource): () => void;
    sessionOf(actx: ClientContext): InputTriggerController;
}
