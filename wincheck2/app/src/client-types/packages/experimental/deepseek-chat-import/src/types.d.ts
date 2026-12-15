declare module "../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface RemoteErrorDetailsMap {
        'deepseekChatImport/owner-only': {};
    }
}
export type DeepseekChatImportFailureReason = 'too-large' | 'unreadable-archive' | 'missing-manifest' | 'missing-index' | 'unsupported-version' | 'no-conversations' | 'workspace-not-found' | 'busy';
export interface DeepseekChatImportSkip {
    conversationId: string;
    title: string | null;
    reason: string;
}
export interface DeepseekChatImportResult {
    workspaceId: string;
    workspacePath: string;
    sessionIds: string[];
    conversationCount: number;
    omittedByLimit: number;
    skipped: DeepseekChatImportSkip[];
}
export interface DeepseekChatImportLimits {
    maxUploadBytes: number;
}
export type DeepseekChatImportResponse = {
    ok: true;
    value: DeepseekChatImportResult;
} | {
    ok: false;
    error: {
        reason: DeepseekChatImportFailureReason;
        message: string;
    };
};
export type DeepseekChatImportLine = {
    type: 'progress';
    done: number;
    total: number;
} | {
    type: 'outcome';
    outcome: DeepseekChatImportResponse;
};
