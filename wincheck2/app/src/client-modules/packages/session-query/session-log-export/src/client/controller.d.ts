import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
export type SessionLogDownloadStatus = 'downloading' | 'success' | 'error';
export interface SessionLogDownloadEntry {
    readonly order: number;
    readonly open: boolean;
    readonly status: SessionLogDownloadStatus;
    readonly error: string | null;
}
export interface SessionLogDownloadState {
    bySession: Record<string, SessionLogDownloadEntry | undefined>;
}
type Fetch = (input: string | URL, init?: RequestInit) => Promise<Response>;
type Save = (url: string, filename: string) => void;
export declare function sessionLogZipFilename(sessionId: SessionId): string;
export declare function downloadUrl(url: string, filename: string): void;
export declare class SessionLogDownloadController {
    private readonly fetcher;
    private readonly save;
    readonly store: SnapshotStore<SessionLogDownloadState>;
    private readonly active;
    private disposed;
    private nextOrder;
    constructor(fetcher?: Fetch, save?: Save);
    download(sessionId: SessionId): Promise<void>;
    dismiss(sessionId: SessionId): void;
    dispose(): Promise<void>;
    private run;
    private publish;
}
export {};
