/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-settings/src/client/config-form.js";
import type {} from "../../../ui-settings/src/client/contract/slots.js";
import type {} from "../../../../../../client-types/packages/client/ui-sidebar/src/client/index.js";
export {};
import type { ConnectionState } from "../../../../../../gateway/declarations/packages/client/connection/src/client/index.js";
import type { HostObservable, InjectFace, PropsLocale, PropsRenderFactories, PropsRenderSlots, PropsRuntime } from "../../../ui-slots/src/client/index.js";
import type { PropsStore } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { createSettingsShellStore } from "../../../../../../ported/packages/client/ui-settings-general/src/client/shell-store.ts";
import type { ShortcutCatalogEntry } from "../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { DesktopUpdateView } from "../../../../../../ported/packages/client/ui-settings-general/src/types.ts";
export interface SettingsSectionRow {
    id: string;
    order: number;
    label: string;
}
export interface SettingsOnboardingStep {
    id: string;
    order: number;
}
export type SettingsRootInjected = {
    openDesktopUpdate: () => void;
    reconnect: () => void;
    hooks: {
        shortcuts: HostObservable<readonly ShortcutCatalogEntry[]>;
        desktopUpdate: HostObservable<DesktopUpdateView>;
        connectionState: HostObservable<ConnectionState | undefined>;
        sections: HostObservable<readonly SettingsSectionRow[]>;
        onboardingSteps: HostObservable<readonly SettingsOnboardingStep[]>;
    };
};
export type SettingsRootComponentProps = PropsRuntime<'sidebar.settings'> & PropsRenderSlots<'settings.launcher' | 'settings.notice' | 'settings.trigger' | 'settings.header' | 'settings.action' | 'settings.close' | 'settings.section.icon' | 'settings.onboarding'> & PropsRenderFactories & InjectFace<SettingsRootInjected> & PropsLocale<'settings'> & PropsStore<ReturnType<typeof createSettingsShellStore>>;
