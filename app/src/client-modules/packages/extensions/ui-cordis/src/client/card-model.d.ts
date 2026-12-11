/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type {} from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { StartedToolCallViewProps } from "../../../../client/ui-tool/src/client/contract/slots.js";
import type { CordisDynamicPackageId, CordisDynamicPluginId, CordisDynamicPluginRunId, CordisDynamicRunMode } from "../../../../../../gateway/declarations/packages/extensions/cordis-host-runner/src/types.js";
type Block = StartedToolCallViewProps['block'];
export type CordisToolState = 'running' | 'ok' | 'error' | 'stopped';
export interface CordisDefineCard {
    readonly pluginId: CordisDynamicPluginId | null;
    readonly packageId: CordisDynamicPackageId | null;
    readonly name: string | null;
    readonly purpose: string | null;
    readonly hostCode: string | null;
    readonly clientCode: string | null;
    readonly output: string | null;
    readonly errorSummary: string | null;
    readonly state: CordisToolState;
}
export interface CordisRunCard {
    readonly pluginId: CordisDynamicPluginId | null;
    readonly packageId: CordisDynamicPackageId | null;
    readonly pluginRunId: CordisDynamicPluginRunId | null;
    readonly mode: CordisDynamicRunMode | null;
    readonly seq: number | null;
    readonly output: string | null;
    readonly errorSummary: string | null;
    readonly state: CordisToolState;
}
export interface CordisActionCard {
    readonly pluginId: CordisDynamicPluginId | null;
    readonly output: string | null;
    readonly errorSummary: string | null;
    readonly state: CordisToolState;
}
export declare function cordisDefineCard(block: Block): CordisDefineCard;
export declare function cordisRunCard(block: Block): CordisRunCard;
export declare function cordisActionCard(block: Block): CordisActionCard;
export {};
