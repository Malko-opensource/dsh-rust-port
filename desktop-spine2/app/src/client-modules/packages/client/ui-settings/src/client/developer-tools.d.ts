import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { DeveloperToolsSettings } from "../../../../../../client-types/packages/client/ui-settings/src/developer-tools-settings.js";
import type { ConfigForm } from "./config-form-types.js";
export declare class DeveloperToolsPreference {
    private readonly scope;
    readonly enabled: ObservableSnapshot<boolean>;
    constructor(scope: ConfigForm<DeveloperToolsSettings>);
    setEnabled(enabled: boolean): Promise<void>;
}
