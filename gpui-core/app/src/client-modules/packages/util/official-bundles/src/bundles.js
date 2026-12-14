export const PROFILE_TEMPLATES = {
    acp: {
        bundles: ['@deepseek-ai/dsh-base', '@deepseek-ai/dsh-acp-app'],
    },
    web: {
        bundles: ['@deepseek-ai/dsh-base', '@deepseek-ai/dsh-web-app'],
    },
    headless: {
        bundles: ['@deepseek-ai/dsh-base', '@deepseek-ai/dsh-headless'],
    },
    sdk: {
        bundles: ['@deepseek-ai/dsh-base', '@deepseek-ai/dsh-sdk-app'],
    },
    'sdk-minimal': {
        bundles: ['@deepseek-ai/dsh-sdk-minimal'],
    },
};
export const INSTALLATION_OWNED_PROFILE_TUPLES = {
    headless: ['@deepseek-ai/dsh-base', '@deepseek-ai/dsh-web-app', '@deepseek-ai/dsh-headless'],
};
export const RETIRED_BUNDLES = new Set([
    '@deepseek-ai/dsh-experimental-schedule-bundle',
    '@deepseek-ai/dsh-experimental-agent-team-profile',
    '@deepseek-ai/dsh-personalized-recommendations',
]);
export const DEFAULT_PROFILE_BUNDLES = ['@deepseek-ai/dsh-base'];
export const OPTIONAL_BUNDLES = [
    '@deepseek-ai/dsh-cua-bundle',
    '@deepseek-ai/dsh-cua-mcp',
    '@deepseek-ai/dsh-timeline',
    '@deepseek-ai/dsh-office-frame-forwarding-bundle',
    '@deepseek-ai/dsh-experimental-session-search',
    '@deepseek-ai/dsh-experimental-ralph-bundle',
    '@deepseek-ai/dsh-experimental-terminal-bundle',
    '@deepseek-ai/dsh-experimental-badge-skill-bundle',
    '@deepseek-ai/dsh-experimental-session-titles-bundle',
    '@deepseek-ai/dsh-experimental-voice-input-bundle',
    '@deepseek-ai/dsh-read-aloud-bundle',
    '@deepseek-ai/dsh-experimental-cot-translation-bundle',
    '@deepseek-ai/dsh-experimental-auto-review',
    '@deepseek-ai/dsh-experimental-inspector-profile',
    '@deepseek-ai/dsh-experimental-liveshare',
    '@deepseek-ai/dsh-experimental-plugin-market-bundle',
    '@deepseek-ai/dsh-experimental-tool-worktree',
    '@deepseek-ai/dsh-experimental-forge-bundle',
    '@deepseek-ai/dsh-deepseek-chat-import',
    '@deepseek-ai/dsh-client-ui-connectors',
];
export const ON_DEMAND_BUNDLES = [
    '@deepseek-ai/dsh-subagent-claude-code',
    '@deepseek-ai/dsh-subagent-codex',
];
export const CONNECTOR_BUNDLES = [
    '@deepseek-ai/dsh-feishu',
    '@deepseek-ai/dsh-wecom',
    '@deepseek-ai/dsh-dingtalk',
    '@deepseek-ai/dsh-tencent-meeting',
    '@deepseek-ai/dsh-notion',
    '@deepseek-ai/dsh-tencent-docs',
    '@deepseek-ai/dsh-linear',
];
