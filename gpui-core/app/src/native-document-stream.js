// Only the native document carrier implements this endpoint hook. rpc.open
// advertises a complete stream transport to the Gateway's lifecycle owner.
export const nativeDocumentStreams = new WeakMap();
