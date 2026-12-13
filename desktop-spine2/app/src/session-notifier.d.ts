export declare class Notifier {
    private readonly rebuild;
    private listeners;
    private dirty;
    private notifyPending;
    private scheduled;
    private scheduleGeneration;
    constructor(rebuild: () => void);
    subscribe(listener: () => void): () => void;
    markDirty(): void;
    markFrameDirty(): void;
    notifyNow(): void;
    ensureFresh(): void;
    private schedule;
    private invalidateSchedule;
    private flush;
}
