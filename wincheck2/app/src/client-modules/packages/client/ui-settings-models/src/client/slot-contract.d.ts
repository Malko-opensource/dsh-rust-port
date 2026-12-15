import type {} from "../../../ui-slots/src/client/index.js";
import type { ProviderDirectoryEntry } from "./store.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'settings.models.provider-card': {
            kind: 'keyed';
            scope: 'root';
            owner: ProviderCardExtrasOwnerProps;
        };
        'settings.models.sign-in': {
            kind: 'single';
            scope: 'root';
            owner: {
                complete: () => void;
                useApiKey: () => void;
            };
        };
        'settings.models.footer': {
            kind: 'list';
            scope: 'root';
            owner: ModelsFooterOwnerProps;
        };
    }
}
export interface ProviderCardExtrasOwnerProps {
    provider: ProviderDirectoryEntry;
    configured: boolean;
    keyConfigured: boolean;
}
export interface ModelsFooterOwnerProps {
    children?: never;
}
