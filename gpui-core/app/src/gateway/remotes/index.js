/** Platform-neutral assembly of generated Host Remote contributions. */
import productAnalyticsRemote from "./owners/dsh-client-product-analytics.js";
import agentPresetsRemote from "./owners/dsh-agent-preset-registry.js";
import userQuestionsRemote from "./owners/dsh-user-questions.js";
import commandsRemote from "./owners/dsh-commands.js";
import agentTeamsRemote from "./owners/dsh-agent-team.js";
import accountRemote from "./owners/dsh-deepseek-account.js";
import settingsControllerRemote from "./owners/dsh-api-settings-controller.js";
import officeKitRemote from "./owners/dsh-office-kit.js";
import goalsRemote from "./owners/dsh-goal.js";
import scheduleRemote from "./owners/dsh-schedule.js";
import llmRemote from "./owners/dsh-llm.js";
import dynamicRemote from "./owners/dsh-cordis-host-runner.js";
import pluginManagerRemote from "./owners/dsh-plugin-manager.js";
import mcpManagerRemote from "./owners/dsh-mcp-manager.js";
import toolResultsRemote from "./owners/dsh-client-ui-trajectory.js";
import pluginRegistryProbeRemote from "./owners/dsh-client-ui-plugin-manager.js";
import connectorAccountsRemote from "./owners/dsh-client-ui-connector-account.js";
import pluginMarketRemote from "./owners/dsh-plugin-market.js";
import actionCardsRemote from "./owners/dsh-action-cards.js";
import pluginRecommendationsRemote from "./owners/dsh-plugin-recommendations.js";
import pluginInventoryRemote from "./owners/dsh-host-plugin-inventory.js";
import messageFeedbackRemote from "./owners/dsh-message-feedback.js";
import permissionPresetsRemote from "./owners/dsh-permission-presets.js";
import sessionFeedbackRemote from "./owners/dsh-command-feedback.js";
import fileUploadsRemote from "./owners/dsh-client-file-upload.js";
import sessionReferencesRemote from "./owners/dsh-session-reference.js";
import subagentsRemote from "./owners/dsh-subagent.js";
import sessionStatusRemote from "./owners/dsh-client-ui-session-status.js";
import sessionRemote from "./owners/dsh-api-session-controller.js";
import jobRemote from "./owners/dsh-api-job-controller.js";
import workspaceRemote from "./owners/dsh-api-workspace-controller.js";
import terminalRemote from "./owners/dsh-api-terminal-controller.js";
import workspaceFilesRemote from "./owners/dsh-api-workspace-files.js";
import webRemote from "./owners/dsh-web.js";
/** Required service: the typed Client Remote contribution mount. */
export const inject = ['remote'];
/**
 * Mount the Host capabilities explicitly selected for this Client assembly.
 * @param ctx - Client Cordis root carrying the typed API service.
 * @returns disposer after every selected Remote namespace is ready.
 */
export async function apply(ctx) {
    const disposers = [];
    try {
        for (const contribution of [
            productAnalyticsRemote, agentPresetsRemote, commandsRemote, agentTeamsRemote, settingsControllerRemote, accountRemote,
            goalsRemote, llmRemote, dynamicRemote, scheduleRemote,
            pluginInventoryRemote, pluginManagerRemote, mcpManagerRemote, pluginMarketRemote, pluginRegistryProbeRemote,
            connectorAccountsRemote,
            toolResultsRemote,
            messageFeedbackRemote, sessionFeedbackRemote,
            fileUploadsRemote, sessionReferencesRemote,
            permissionPresetsRemote, subagentsRemote, sessionRemote, sessionStatusRemote, jobRemote,
            workspaceRemote, workspaceFilesRemote, terminalRemote,
            officeKitRemote, userQuestionsRemote, webRemote, actionCardsRemote, pluginRecommendationsRemote,
        ]) {
            disposers.push(await ctx.remote.$mount(contribution));
        }
    }
    catch (error) {
        for (const dispose of disposers.reverse())
            await dispose();
        throw error;
    }
    // Unwound in reverse mount order, so a namespace never outlives one mounted
    // after it.
    return async () => {
        for (const dispose of disposers.reverse())
            await dispose();
    };
}
