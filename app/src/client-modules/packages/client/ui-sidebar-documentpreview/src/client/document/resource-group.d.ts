import type { Resources } from "../../../../../../../client-types/packages/client/resources/src/client/index.js";
export declare class ResourceGroup {
    private readonly resources;
    private readonly changed;
    private readonly members;
    constructor(resources: Resources, changed: () => void);
    add(address: string): void;
    set(addresses: readonly string[]): void;
    close(): void;
}
