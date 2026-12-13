import type {} from "../../../../../../gateway/declarations/packages/api/session-controller/src/__generated_remote_client__.js";
import { RemoteJournalStream, RemoteSnapshotStream, type ClientRemote, type RemoteStreamCarrierFailure, type RemoteJournalFrame } from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type { SessionAddress, SessionAssistantStreamBaseline, SessionAssistantStreamFrame, SessionControlFrame, SessionHistoryRecord, SessionPage, SessionPageRequest, SessionProjectionBaseline } from "../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
import type { SessionEventLikeEntry, SessionLiveEventEntry } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/events.js";
import type { SessionRemotes } from "../../../../../../client-modules/packages/api/session-controller/src/client/sessions/remotes.js";
export { SESSION_SEARCH_RESULT_LIMIT, SESSION_SEARCH_SNIPPET_MAX_CODE_POINTS, } from "../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
export type ClientSessionPageRequest = Omit<SessionPageRequest, 'address' | 'throughSeq'>;
export type SessionRemote = ClientRemote['session'];
interface SessionJournalPage extends SessionPage {
    readonly projections?: SessionProjectionBaseline;
    readonly assistantStream?: SessionAssistantStreamBaseline;
}
export type SessionJournalChange = {
    readonly type: 'replace' | 'prepend';
    readonly page: SessionJournalPage;
    readonly entries: readonly SessionEventLikeEntry[];
    readonly hasMore: boolean;
} | {
    readonly type: 'append';
    readonly entry: SessionLiveEventEntry;
} | {
    readonly type: 'assistant-stream';
    readonly frame: SessionAssistantStreamFrame;
};
type SessionControlBaselineFrame = Extract<SessionControlFrame, {
    type: 'baseline';
}>;
type SessionControlDeltaFrame = Exclude<SessionControlFrame, SessionControlBaselineFrame>;
export type SessionControlStream = RemoteSnapshotStream<SessionControlBaselineFrame, SessionControlDeltaFrame>;
export interface SessionControlStreamOptions {
    readonly accept: (frame: SessionControlFrame) => void;
    readonly carrierFailed?: (error: RemoteStreamCarrierFailure) => void;
    readonly failed: (error: unknown) => void;
}
export interface SessionEventStreamOptions {
    readonly publish: (change: SessionJournalChange) => void;
    readonly carrierFailed?: (error: RemoteStreamCarrierFailure) => void;
    readonly failed: (error: unknown) => void;
}
export declare function createSessionControlStream(remote: SessionRemotes, options: SessionControlStreamOptions): SessionControlStream;
export declare class SessionEventStream extends RemoteJournalStream<SessionJournalPage, SessionHistoryRecord, number, ClientSessionPageRequest, SessionAssistantStreamFrame> {
    private readonly remote;
    private readonly address;
    constructor(remote: SessionRemotes, address: SessionAddress, options: SessionEventStreamOptions);
    private readonly buffered;
    bufferOlder(entries: readonly SessionLiveEventEntry[], firstSeq: number, hostHasMore: boolean): void;
    protected follow(request: ClientSessionPageRequest, signal: AbortSignal): AsyncIterable<RemoteJournalFrame<SessionHistoryRecord, number, SessionJournalPage, SessionAssistantStreamFrame>>;
    protected readPage(request: ClientSessionPageRequest, throughSeq: number, signal: AbortSignal): Promise<SessionJournalPage>;
    protected repairRequest(request: ClientSessionPageRequest): ClientSessionPageRequest;
}
