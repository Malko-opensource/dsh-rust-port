import type {} from "../../../../ui-slots/src/client/index.js";
declare module "../../../../ui-slots/src/client/index.js" {
    interface SlotFactoryMap {
        'settings.section.view': {
            scope: 'root';
            props: SettingsSectionViewProps;
            children: {
                'settings.section': {
                    kind: 'list';
                    scope: 'root';
                };
            };
        };
    }
    interface SlotMap {
        'settings.launcher': {
            kind: 'single';
            scope: 'root';
            owner: SettingsLauncherOwnerProps;
        };
        'settings.notice': {
            kind: 'single';
            scope: 'root';
            owner: SettingsNoticeOwnerProps;
        };
        'settings.trigger': {
            kind: 'single';
            scope: 'root';
            owner: SettingsTriggerOwnerProps;
        };
        'settings.header': {
            kind: 'single';
            scope: 'root';
            owner: SettingsHeaderOwnerProps;
        };
        'settings.action': {
            kind: 'list';
            scope: 'root';
            owner: SettingsHeaderOwnerProps;
        };
        'settings.close': {
            kind: 'single';
            scope: 'root';
            owner: SettingsHeaderOwnerProps;
        };
        'settings.section': {
            kind: 'list';
            scope: 'root';
            owner: SettingsSectionOwnerProps;
        };
        'settings.section.icon': {
            kind: 'list';
            scope: 'root';
            inline: true;
            owner: SettingsSectionIconOwnerProps;
        };
        'settings.onboarding': {
            kind: 'list';
            scope: 'root';
            owner: SettingsOnboardingOwnerProps;
        };
        'settings.general.group': {
            kind: 'list';
            scope: 'root';
            owner: SettingsGeneralGroupOwnerProps;
        };
        'settings.general.group.display.item': {
            kind: 'list';
            scope: 'root';
            owner: SettingsGeneralItemOwnerProps;
        };
        'settings.general.group.interaction.item': {
            kind: 'list';
            scope: 'root';
            owner: SettingsGeneralItemOwnerProps;
        };
        'settings.general.group.notifications.item': {
            kind: 'list';
            scope: 'root';
            owner: SettingsGeneralItemOwnerProps;
        };
        'settings.general.group.data.item': {
            kind: 'list';
            scope: 'root';
            owner: SettingsGeneralItemOwnerProps;
        };
        'settings.general.group.updates.item': {
            kind: 'list';
            scope: 'root';
            owner: SettingsGeneralItemOwnerProps;
        };
        'settings.general.item': {
            kind: 'list';
            scope: 'root';
            owner: SettingsGeneralItemOwnerProps;
        };
    }
}
export type SettingsGeneralGroupItemSlot = 'settings.general.group.display.item' | 'settings.general.group.interaction.item' | 'settings.general.group.notifications.item' | 'settings.general.group.data.item' | 'settings.general.group.updates.item';
export interface SettingsGeneralGroupOwnerProps {
    children?: never;
}
export interface SettingsGeneralItemOwnerProps {
    children?: never;
}
export interface SettingsSectionViewProps {
    id: string;
    close: () => void;
}
export interface SettingsTriggerOwnerProps {
    wide: boolean;
}
export interface SettingsHeaderOwnerProps {
    children?: never;
}
export interface SettingsSectionOwnerProps {
    close: () => void;
}
export interface SettingsSectionIconOwnerProps {
    size: number;
    active: boolean;
}
export interface SettingsOnboardingOwnerProps {
    stepId: string;
    explicit?: boolean;
    complete: () => void;
    openSection: (id: string) => void;
}
export interface SettingsNoticeOwnerProps {
    openSettings: (sectionId?: string) => void;
}
export interface SettingsLauncherOwnerProps {
    wide: boolean;
    settingsOpen: boolean;
    settingsShortcut?: {
        readonly keys: readonly string[];
        readonly aria?: string | undefined;
    };
    openSettings: (sectionId?: string) => void;
    openOnboarding: (id: string) => void;
}
