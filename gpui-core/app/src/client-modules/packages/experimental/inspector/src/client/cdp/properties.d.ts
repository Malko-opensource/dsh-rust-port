import type { ClientRuntimeGetPropertiesCommand, ClientRuntimeInternalPropertyDescriptor, ClientRuntimePropertyDescriptor } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/runtime/index.js";
import { ClientObjectStore, type ClientObjectAllocation } from "../../../../../../../client-types/packages/experimental/inspector/src/client/cdp/objects.js";
export declare function getClientProperties(objects: ClientObjectStore, command: ClientRuntimeGetPropertiesCommand, maxProperties: number, allocation: ClientObjectAllocation): {
    readonly properties: readonly ClientRuntimePropertyDescriptor[];
    readonly internalProperties?: readonly ClientRuntimeInternalPropertyDescriptor[];
};
