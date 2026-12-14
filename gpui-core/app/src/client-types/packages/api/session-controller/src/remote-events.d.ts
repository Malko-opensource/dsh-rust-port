type SessionControllerRemoteEvent = 'api-session/activity' | 'api-session/added' | 'api-session/error' | 'api-session/removed' | 'api-session/status';
declare module "../../../../../gateway/declarations/packages/typert/protocol/src/index.js" {
    interface TypertRemoteEventSelection extends Record<SessionControllerRemoteEvent, true> {
    }
}
export {};
