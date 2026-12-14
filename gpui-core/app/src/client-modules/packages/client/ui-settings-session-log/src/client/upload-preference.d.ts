import type { ConfigForm } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
export interface UploadSettings {
    enabled: boolean;
}
export interface UploadMutation {
    busy: boolean;
    notice: 'saved' | 'failed' | null;
    sequence: number;
}
export declare class UploadPreference {
    private readonly form;
    readonly state: import("../../../../../../ported/packages/client/store/src/index.ts").SnapshotStore<UploadMutation>;
    constructor(form: ConfigForm<UploadSettings>);
    setEnabled(enabled: boolean): Promise<void>;
    dismiss(): void;
}
