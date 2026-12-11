export function emptyBrowserFrame() {
    return { target: undefined, address: 'empty', loading: false, canGoBack: false, canGoForward: false,
        error: undefined, sandboxEnabled: undefined };
}
