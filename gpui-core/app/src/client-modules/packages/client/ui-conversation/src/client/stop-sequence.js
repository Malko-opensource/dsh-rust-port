export class StopSequence {
    intervalMs;
    release;
    first;
    timer;
    constructor(intervalMs, release) {
        this.intervalMs = intervalMs;
        this.release = release;
    }
    reset() {
        this.first = undefined;
        clearTimeout(this.timer);
        this.timer = undefined;
        this.release();
    }
    press(target) {
        const first = this.first;
        this.reset();
        if (first !== undefined && performance.now() <= first.deadline
            && first.target.sessionId === target.sessionId
            && first.target.turn === target.turn && first.target.generation === target.generation
            && first.target.region === target.region) {
            target.cancel();
            return true;
        }
        const intervalMs = this.intervalMs();
        this.first = { target, deadline: performance.now() + intervalMs };
        this.timer = setTimeout(() => { this.reset(); }, intervalMs + 1);
        return false;
    }
}
