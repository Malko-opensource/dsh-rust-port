/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-types/packages/client/ui-settings/src/client/config-form.js";
import type { PropsRuntime } from "../../../ui-slots/src/client/index.js";
import type { SettingsSectionOwnerProps } from "../../../ui-settings/src/client/contract/slots.js";
import type { RemoteConnectionFace } from "./remote-connection-controller.js";
import type { LoginLinkFace } from "./login-link-controller.js";
import type { PairingInjected } from "../../../../../../client-type-fragments/packages/client/remote-connection/src/client/PairingRequests.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'settings.remoteConnection.content': {
            kind: 'single';
            scope: 'root';
            owner: SettingsSectionOwnerProps;
            inject: RemoteConnectionFace & LoginLinkFace & PairingInjected;
        };
        'settings.remoteConnection.extensions': {
            kind: 'list';
            scope: 'root';
            owner: SettingsSectionOwnerProps;
            inject: RemoteConnectionFace & LoginLinkFace & PairingInjected;
        };
    }
}
export type RemoteConnectionContentProps = PropsRuntime<'settings.remoteConnection.content'>;
export type RemoteConnectionExtensionProps = PropsRuntime<'settings.remoteConnection.extensions'>;
