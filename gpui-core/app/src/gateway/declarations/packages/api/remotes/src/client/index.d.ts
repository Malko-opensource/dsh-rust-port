/** Platform-neutral assembly of generated Host Remote contributions. */
import type { Context } from "../../../../../vendor/cordis/src/index.js";
export type {} from "../../../../client/product-analytics/src/__generated_remote_client__.js";
export type {} from "../../../../team/agent-team/src/__generated_remote_client__.js";
export type {} from "../../../../client/ui-session-status/src/__generated_remote_client__.js";
import type { ClientRemote } from "../../../gateway/src/client/index.js";
export type { ClientRemote } from "../../../gateway/src/client/index.js";
export type { BundleDetail, BundleInfo, BundleRowInfo, ChangeResult, IncompatiblePlugin, InspectOptions, InstallBundleOptions, InstallSpecKind, ManagementError, PackageResult, PluginChange, PluginEntryId, PluginInfo, PluginInspectProblem, PluginInstallCancellation, PluginInstallFailureKind, PluginInstallLogChunk, PluginInstallProgress, PluginInstallRequestId, PluginRegistries, PluginSpecInspection, PluginUpdateProgress, PluginUpdateResult, PluginUpdateStep, PluginVersion, PluginVersionList, RegistryAttempt, ReadOnlyReason, Registry, RestartReason, } from "../../../../boot/plugin-manager/src/types.js";
export type { McpManagedServerStatus, McpManagedServerView } from "../../../../mcp/mcp-manager/src/types.js";
export type {} from "../../../../boot/plugin-manager/src/__generated_remote_client__.js";
export type {} from "../../../../mcp/mcp-manager/src/__generated_remote_client__.js";
export type {} from "../../../../client/ui-plugin-manager/src/__generated_remote_client__.js";
export type {} from "../../../../client/ui-connector-account/src/__generated_remote_client__.js";
export type {} from "../../../../client/ui-trajectory/src/__generated_remote_client__.js";
export type {} from "../../../../boot/plugin-market/src/__generated_remote_client__.js";
export type {} from "../../../../interaction/action-cards/src/__generated_remote_client__.js";
export type {} from "../../../../extensions/plugin-recommendations/src/__generated_remote_client__.js";
export type { MarketCompatibility, MarketIndexSummary, MarketInstallation, MarketInstallationStatus, MarketListingEntry, MarketListingVersion, MarketQuery, MarketSearchResult, MarketSort, PluginDetail, PluginDetailDocumentId, PluginDetailOrigin, } from "../../../../boot/plugin-market/src/types.js";
export type { PluginInventorySnapshot } from "../../../../host/plugin-inventory/src/types.js";
export type {} from "../../../../preset/agent-preset-registry/src/__generated_remote_client__.js";
export type {} from "../../../../interaction/user-questions/src/__generated_remote_client__.js";
export type {} from "../../../../interaction/commands/src/__generated_remote_client__.js";
export type {} from "../../../../web/web/src/__generated_remote_client__.js";
export type {} from "../../../settings-controller/src/__generated_remote_client__.js";
export type {} from "../../../../account/deepseek-account/src/__generated_remote_client__.js";
export type {} from "../../../../goal/goal/src/__generated_remote_client__.js";
export type {} from "../../../../schedule/schedule/src/__generated_remote_client__.js";
export type {} from "../../../../document/office-kit/src/__generated_remote_client__.js";
export type {} from "../../../../llm/llm/src/__generated_remote_client__.js";
export type {} from "../../../../host/plugin-inventory/src/__generated_remote_client__.js";
export type {} from "../../../../feedback/message-feedback/src/__generated_remote_client__.js";
export type {} from "../../../../interaction/permission-presets/src/__generated_remote_client__.js";
export type {} from "../../../../feedback/command-feedback/src/__generated_remote_client__.js";
export type {} from "../../../../client/file-upload/src/__generated_remote_client__.js";
export type {} from "../../../../context/session-reference/src/__generated_remote_client__.js";
export type {} from "../../../../subagent/subagent/src/__generated_remote_client__.js";
export type * from "../../../../subagent/subagent/src/client.js";
export type {} from "../../../session-controller/src/__generated_remote_client__.js";
export type * from "../../../session-controller/src/types.js";
export type {} from "../../../job-controller/src/__generated_remote_client__.js";
export type * from "../../../job-controller/src/types.js";
export type {} from "../../../workspace-controller/src/__generated_remote_client__.js";
export type * from "../../../workspace-controller/src/types.js";
export type {} from "../../../workspace-files/src/__generated_remote_client__.js";
export type * from "../../../workspace-files/src/types.js";
export type {} from "../../../terminal-controller/src/__generated_remote_client__.js";
export type * from "../../../terminal-controller/src/types.js";
export type { ApiRemoteForwardedEvent } from "../types.js";
export type {} from "../../../../interaction/commands/src/types.js";
export type {} from "../../../../web/web/src/types.js";
export type {} from "../../../../extensions/cordis-host-runner/src/types.js";
export type {} from "../../../../credentials/credentials/src/types.js";
export type {} from "../../../../llm/llm/src/types.js";
export type {} from "../../../../preset/agent-preset-registry/src/types.js";
export type {} from "../../../../interaction/permission-presets/src/types.js";
export type {} from "../../../../settings/settings/src/types.js";
export type {} from "../../../../interaction/user-approval/src/types.js";
export type {} from "../../../../interaction/user-questions/src/types.js";
export type {} from "../../../session-controller/src/types.js";
/**
 * The carrier's Client-facing types, re-exported so a business package names one
 * assembly package instead of both this facade and the Connection plugin. Type-only:
 * the carrier's runtime values stay behind their own module edge.
 */
export type { ConnectionHandle, ConnectionSinks, ContentBlock, MessageId, RpcId, RpcRequest, RpcResponse, RpcResult, SessionId, StreamChunk, } from "../../../../client/connection/src/client/index.js";
export type {} from "../../../gateway/src/client/index.js";
export type {} from "../../../../extensions/cordis-host-runner/src/__generated_remote_client__.js";
export type { ApprovalRequestId, CordisHalfState, CordisDynamicPackageId, CordisDynamicPluginId, CordisDynamicPluginRunId, CordisDynamicRunMode, CordisInspectMethodManifest, CordisInspectPlatform, CordisInspectProviderManifest, CordisInspectProviderView, CordisInspectQueryRequest, CordisInspectQueryResolution, CordisInspectQueryResolved, CordisInspectRequestId, CordisInspectResolveAck, CordisRunDiagnostic, CordisRunStatus, DynamicCordisClientSource, DynamicCordisHostHalfResult, DynamicCordisInventoryRow, DynamicCordisInvokeResult, DynamicCordisPackage, DynamicCordisRequestResolved, DynamicCordisResolveAck, DynamicCordisRetracted, DynamicCordisRunRequest, DynamicCordisRunResolution, DynamicCordisRunAttempt, DynamicCordisRunResponse, DynamicCordisStopResponse, DynamicCordisUndefineReceipt, RequestRunOutcome, } from "../../../../extensions/cordis-host-runner/src/types.js";
export type { CredentialInfo } from "../../../../credentials/credentials/src/types.js";
export type { SettingsDescribeValue, SettingsNamespaceView, SettingsPathOpView, SettingsSecretView, } from "../../../../settings/settings/src/types.js";
export type { LlmConfigurableProvider, LlmDiscoveredModel, LlmModelDiscoveryRequest, LlmNativeAuth, LlmProviderInfo, } from "../../../../llm/llm/src/types.js";
export type { FileReferenceCandidate } from "../../../../context/file-reference/src/types.js";
export type { SessionReferenceMentionCandidate } from "../../../../context/session-reference/src/types.js";
export type { RemoteErrorCode, RemoteErrorDetailsMap, RemoteFailure, RemoteResult, } from "../../../../typert/protocol/src/index.js";
export type { RemoteHostFacts } from "../../../gateway/src/client/index.js";
declare module "../../../../../vendor/cordis/src/index.js" {
    interface Context {
        /** Generated Remote namespaces selected by this Client assembly. */
        remote: ClientRemote;
    }
}
/** Required service: the typed Client Remote contribution mount. */
export declare const inject: string[];
/**
 * Mount the Host capabilities explicitly selected for this Client assembly.
 * @param ctx - Client Cordis root carrying the typed API service.
 * @returns disposer after every selected Remote namespace is ready.
 */
export declare function apply(ctx: Context): Promise<() => Promise<void>>;
