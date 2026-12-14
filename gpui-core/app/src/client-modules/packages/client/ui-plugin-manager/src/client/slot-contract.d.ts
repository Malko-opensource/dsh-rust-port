import type {} from "../../../ui-slots/src/client/index.js";
import type { BundleInfo } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { ConfigForm, ConfigFormSnapshot } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
export interface PluginConfigViewProps {
    readonly view: 'summary' | 'page';
    readonly form?: ConfigPageForm | undefined;
}
export interface PluginRowRef {
    readonly rowId: string;
    readonly moduleName: string;
    readonly enabled: boolean;
}
export interface PluginPackageRef {
    readonly name: string;
    readonly version?: string;
    readonly installed: boolean;
    readonly availability: BundleInfo['availability'];
    readonly official: boolean;
    readonly enabled: boolean;
    readonly rows: readonly PluginRowRef[];
}
export type PluginsSubject = {
    readonly kind: 'bundle';
    readonly pkg: PluginPackageRef;
} | {
    readonly kind: 'row';
    readonly pkg: PluginPackageRef;
    readonly row: PluginRowRef;
} | {
    readonly kind: 'item';
    readonly id: string;
};
export interface PluginDetailProps {
    readonly subject: PluginsSubject;
}
export interface PluginActivationOwnerProps {
    readonly packageName: string;
    readonly onDismiss: () => void;
    readonly onOpenDetails: () => void;
}
export interface PluginTabInstall {
    readonly spec: string;
    readonly registry?: string;
    readonly title: string;
    readonly version: string;
}
export interface PluginTabUpdate {
    readonly packageName: string;
    readonly version: string;
    readonly spec: string;
}
export interface PluginTabProps {
    readonly install: (target: PluginTabInstall) => void;
    readonly update: (target: PluginTabUpdate) => void;
    readonly openPackage: (packageName: string) => void;
    readonly page: string | undefined;
    readonly openPage: (page: string) => void;
    readonly closePage: () => void;
}
export interface PluginAddActionsProps {
    readonly onDismiss: () => void;
}
declare module "../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'plugins.add.actions': {
            kind: 'list';
            scope: 'root';
            owner: PluginAddActionsProps;
        };
        'plugins.tab': {
            kind: 'list';
            scope: 'root';
            owner: PluginTabProps;
        };
        'plugins.bundle.activation': {
            kind: 'keyed';
            scope: 'root';
            owner: PluginActivationOwnerProps;
        };
        'plugins.item': {
            kind: 'list';
            scope: 'root';
            owner: PluginConfigViewProps;
        };
        'plugins.bundle.config': {
            kind: 'keyed';
            scope: 'root';
            owner: PluginConfigViewProps;
        };
        'plugins.row.config': {
            kind: 'keyed';
            scope: 'root';
            owner: PluginConfigViewProps;
        };
        'plugins.detail.actions': {
            kind: 'list';
            scope: 'root';
            owner: PluginDetailProps;
        };
        'plugins.detail.badge': {
            kind: 'list';
            scope: 'root';
            owner: PluginDetailProps;
        };
        'plugins.detail.section': {
            kind: 'list';
            scope: 'root';
            owner: PluginDetailProps;
        };
    }
}
export interface ConfigPageForm {
    readonly state: ConfigFormSnapshot<Record<string, unknown>>;
    readonly mutate: ConfigForm<Record<string, unknown>>['mutate'];
}
