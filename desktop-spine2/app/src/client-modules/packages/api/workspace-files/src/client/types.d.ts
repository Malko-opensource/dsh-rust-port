import type {} from "../../../../../../client-types/packages/client/resources/src/client/index.js";
import type { WorkspaceFileStat } from "../../../../../../gateway/declarations/packages/api/workspace-files/src/types.js";
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface ResourceProtocolMap {
        file: WorkspaceFileStat;
    }
}
export interface WorkspaceFileParams {
    readonly line?: number;
}
declare module "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'workspace-file/unsupported-address': {
            readonly address: string;
        };
        'workspace-file/unknown-workspace': {
            readonly address: string;
        };
    }
}
export type WorkspaceFileEdit = {
    readonly kind: 'changed';
    readonly version: string;
} | {
    readonly kind: 'absent';
};
export type WorkspaceFileNotice = WorkspaceFileEdit | {
    readonly kind: 'refresh';
};
