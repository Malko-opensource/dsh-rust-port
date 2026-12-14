import { type ConnectionRecoveryConfig } from "./recovery-types.js";
export type { ConnectionRecoveryConfig } from "./recovery-types.js";
export interface ConnectionHostInfo {
    readonly home: string;
}
export interface ConnectionGeneration {
    readonly id: number;
    readonly host: ConnectionHostInfo;
}
export type ConnectionState = 'connected' | 'disconnected' | 'connecting';
export interface ConnectionSinks {
    onConnected?: (host: ConnectionHostInfo) => void;
    onStateChange?: (state: ConnectionState) => void;
    onReconnectRequested?: () => void;
}
export type ConnectionGenerationSource = (signal: AbortSignal, ready: (host: ConnectionHostInfo) => void) => Promise<void>;
export declare class ConnectionController {
    private readonly source;
    private readonly sinks;
    private generation;
    private attempt;
    private current;
    private retryDelay;
    private running;
    private immediateRetry;
    private networkAvailable;
    private lastState;
    private readonly config;
    constructor(source: ConnectionGenerationSource, sinks?: ConnectionSinks, config?: ConnectionRecoveryConfig);
    start(): void;
    stop(): void;
    reconnect(): void;
    setNetworkAvailable(available: boolean): void;
    private backoffCap;
    private backoffDelay;
    private isRetryInterrupted;
    private isRunning;
    private isGenerationActive;
    private loop;
    private emitState;
    private callSink;
}
