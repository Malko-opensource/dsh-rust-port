import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { ModelSelection } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { ModelCatalogModel, ModelProviderGroup } from "../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ModelDirectoryState } from "./directory.js";
export interface ModelLabelOwner {
    provider: Pick<ModelProviderGroup, 'id' | 'name'>;
    model: ModelCatalogModel;
    placement: 'trigger' | 'menu' | 'option';
    selected: boolean;
}
export interface ModelMenuPaneRef {
    key: string;
    title: string;
}
export interface ModelMenuControls {
    locked: boolean;
    dismiss: () => void;
    reportFailure: (message: string) => void;
}
export type ModelMenuOptions = ModelMenuControls & {
    openPane: (pane: ModelMenuPaneRef) => void;
};
declare module "../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'conversation.input.model.options': {
            kind: 'list';
            scope: 'session';
            owner: ModelMenuOptions;
        };
        'conversation.input.model.pane': {
            kind: 'keyed';
            scope: 'session';
            owner: ModelMenuControls;
        };
        'conversation.input.model.label': {
            kind: 'single';
            scope: 'session';
            inline: true;
            owner: ModelLabelOwner;
        };
    }
}
export interface ModelSelectInjected {
    available: boolean;
    directory: SnapshotStore<ModelDirectoryState>;
    load: () => void;
    resolveText: (text: NonNullable<ModelCatalogModel['badge']>['text']) => string;
    select: (selection: ModelSelection) => Promise<RemoteResult<void> | undefined>;
}
