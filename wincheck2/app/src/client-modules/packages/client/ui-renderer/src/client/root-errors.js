export class RootErrorCapture {
    captured;
    options = {
        onUncaughtError: (error) => {
            if (this.captured === undefined)
                globalThis.reportError(error);
            else
                this.captured.push(error);
        },
    };
    run(operation) {
        const outer = this.captured;
        const captured = [];
        this.captured = captured;
        try {
            const result = operation();
            if (captured.length === 0)
                return result;
        }
        catch (error) {
            captured.unshift(error);
        }
        finally {
            this.captured = outer;
        }
        throw captured.length === 1 ? captured[0] : new AggregateError(captured, 'renderer: React root operation failed');
    }
}
