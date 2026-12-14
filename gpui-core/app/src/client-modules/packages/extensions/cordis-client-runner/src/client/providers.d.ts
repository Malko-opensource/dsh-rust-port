import type {} from "../../../../../../client-types/packages/client/ui-theme/src/client/index.js";
import type { Context } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { JsonValue } from "../../../../../../gateway/declarations/packages/util/values/src/index.js";
import type { ClientCordisInspectProviderRegistration } from "./inspect-registry.js";
export declare const CLIENT_BUILTIN_INSPECTION: readonly JsonValue[];
export declare function clientInspectProviders(ctx: Context): ClientCordisInspectProviderRegistration[];
