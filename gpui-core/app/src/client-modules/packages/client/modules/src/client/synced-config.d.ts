import type { SyncedConfigValues } from "../../../../../../gateway/declarations/packages/client/config/src/types.js";
export declare class SyncedConfigEntry {
    private values;
    private current;
    constructor(values: SyncedConfigValues);
    get empty(): boolean;
    get config(): object | undefined;
    activate(): object;
    release(config?: object): void;
    update(values: SyncedConfigValues): void;
}
