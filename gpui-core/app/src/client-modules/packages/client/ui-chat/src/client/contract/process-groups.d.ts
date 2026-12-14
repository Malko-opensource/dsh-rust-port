export type ProcessActivity = 'read' | 'readImage' | 'search' | 'write' | 'edit' | 'commands' | 'code' | 'webSearch' | 'webFetch' | 'subagents' | 'plan' | 'questions' | 'tools' | 'context';
export type RunningProcessActivity = Exclude<ProcessActivity, 'context'>;
export interface ProcessActivitySummary {
    readonly counts: readonly {
        readonly kind: ProcessActivity;
        readonly count: number;
    }[];
    readonly running: RunningProcessActivity | undefined;
    readonly runningDetail: string;
    readonly preparing?: true;
}
export interface ProcessGroupData {
    readonly turn: number;
    readonly closed: boolean;
    readonly summary: ProcessActivitySummary;
}
declare module "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface ConversationGroupDataMap {
        chat: ProcessGroupData;
    }
}
