export function reportDesktopBootFailure(desktop, reason) {
    if (desktop === undefined)
        throw reason;
    void desktop.failed(reason instanceof Error ? reason.message : String(reason)).catch(console.error);
}
