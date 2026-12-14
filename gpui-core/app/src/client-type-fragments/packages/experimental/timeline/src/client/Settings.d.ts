/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-settings/src/client/config-form.js";
import type {} from "../../../../../../client-modules/packages/client/ui-settings/src/client/contract/slots.js";
import type {} from "../../../../../../client-types/packages/experimental/timeline/src/records.js";
import type {} from "../../../../../../gateway/declarations/vendor/cordis/src/events.js";
/// <reference types="react" preserve="true" />
import type { ObservableSnapshot, PropsStore } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { ConfigFormSnapshot } from "../../../../../../client-modules/packages/client/ui-settings/src/client/config-form-types.js";
import type { Config } from "../../../../../../client-types/packages/experimental/timeline/src/config.js";
export {};
export {};
export type EditableSettings = Pick<Config, 'language' | 'progressDecimals' | 'segmentedProgress' | 'allowTodo' | 'autoOpenSidebar' | 'reminderIterations' | 'reportsEnabled' | 'taskPrompt' | 'summaryPrompt' | 'levelPrompts'> & {
    periods: number[];
};
export interface SettingsInjected {
    hooks: {
        locale: ObservableSnapshot<{
            active: string;
        }>;
        settings: ObservableSnapshot<ConfigFormSnapshot<Config>>;
    };
    save: (value: EditableSettings, revision: number | undefined) => Promise<boolean>;
}
export {};
