export type RuntimeOperation = 'evaluate' | 'get-properties' | 'call-function' | 'await-promise' | 'release-object' | 'release-object-group' | 'global-lexical-scope-names';
export type ConsoleOperation = 'events' | 'exceptions' | 'clear';
export type SourceOperation = 'catalog' | 'content' | 'source-map';
export type DebuggerOperation = 'breakpoint' | 'pause' | 'resume' | 'step' | 'call-frame';
export interface InspectorRealmCapabilities {
    readonly runtime: readonly RuntimeOperation[];
    readonly console: readonly ConsoleOperation[];
    readonly sources: readonly SourceOperation[];
    readonly debugger: readonly DebuggerOperation[];
}
