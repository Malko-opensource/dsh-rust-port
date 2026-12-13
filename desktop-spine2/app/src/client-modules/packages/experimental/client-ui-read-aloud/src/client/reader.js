import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { remoteErrorOf } from "../../../../../../gateway/protocol/index.js";
const PASSING = new Set([
    'rate-limited', 'service-unavailable', 'timeout', 'service-error',
]);
const SLACK_MS = 20;
const same = (a, b) => a.sessionId === b.sessionId && a.messageId === b.messageId;
function failureOf(error) {
    const failure = remoteErrorOf(error);
    if (failure === undefined)
        return { kind: 'failed', passing: true };
    if (failure.code !== 'readAloud/synthesis-failed')
        return { kind: 'failed', passing: false };
    const code = failure.details.code;
    return code === undefined ? { kind: 'failed', passing: true } : { kind: code, passing: PASSING.has(code) };
}
function samples(base64) {
    const binary = atob(base64);
    const bytes = new Uint8Array(binary.length);
    for (let index = 0; index < binary.length; index++)
        bytes[index] = binary.charCodeAt(index);
    return bytes;
}
export class Reader {
    ports;
    state = createSnapshotStore({
        reading: null, notice: null, sample: null, sampleNotice: null,
    });
    current;
    kept;
    notices = 0;
    constructor(ports) {
        this.ports = ports;
    }
    toggle(target) {
        const active = this.current?.subject;
        this.stop();
        if (active?.kind === 'message' && same(active.target, target))
            return;
        const kept = this.kept !== undefined && same(this.kept.target, target) ? this.kept : undefined;
        this.kept = undefined;
        const run = this.begin({ kind: 'message', target });
        this.state.set({ ...this.state.getSnapshot(), reading: { ...target, phase: 'loading' }, notice: null });
        void this.read(run, target, kept);
    }
    toggleSample(sample) {
        const active = this.current?.subject;
        this.stop();
        if (active?.kind === 'sample' && active.voice === sample.voice)
            return;
        const run = this.begin({ kind: 'sample', voice: sample.voice });
        this.state.set({ ...this.state.getSnapshot(), sample: { voice: sample.voice, phase: 'loading' }, sampleNotice: null });
        void this.audition(run, sample);
    }
    stopSample() {
        if (this.current?.subject.kind === 'sample')
            this.stop();
    }
    leave(sessionId) {
        const active = this.current?.subject;
        if (active?.kind === 'message' && active.target.sessionId === sessionId)
            this.stop();
        if (this.kept?.target.sessionId === sessionId)
            this.kept = undefined;
        const state = this.state.getSnapshot();
        if (state.notice?.sessionId === sessionId)
            this.state.set({ ...state, notice: null });
    }
    dismissNotice(seq) {
        const state = this.state.getSnapshot();
        if (state.notice?.seq === seq)
            this.state.set({ ...state, notice: null });
    }
    dismissSampleNotice(seq) {
        const state = this.state.getSnapshot();
        if (state.sampleNotice?.seq === seq)
            this.state.set({ ...state, sampleNotice: null });
    }
    dispose() {
        this.stop();
        this.kept = undefined;
    }
    begin(subject) {
        const run = { subject, abort: new AbortController(), player: this.ports.createPlayer() };
        this.current = run;
        return run;
    }
    stop() {
        const run = this.current;
        if (run === undefined)
            return;
        this.release(run);
        this.state.set({ ...this.state.getSnapshot(), reading: null, sample: null });
    }
    release(run) {
        this.current = undefined;
        run.abort.abort();
        clearTimeout(run.drain);
        run.player.close();
    }
    finish(run, kind) {
        this.release(run);
        const state = this.state.getSnapshot();
        const seq = () => ++this.notices;
        if (run.subject.kind === 'message') {
            this.state.set({ ...state, reading: null, notice: kind === undefined ? null : { ...run.subject.target, seq: seq(), kind } });
        }
        else {
            this.state.set({ ...state, sample: null, sampleNotice: kind === undefined ? null : { seq: seq(), kind } });
        }
    }
    async read(run, target, kept) {
        let plan = kept?.plan;
        let next = kept?.next ?? 0;
        let failure;
        try {
            plan ??= await this.ports.plan(target, run.abort.signal);
            if (plan.segments.length === 0)
                failure = 'no-text';
            for (const segment of plan.segments.slice(next)) {
                await this.playedDownTo(run, plan.dispatchBelowMs);
                if (run !== this.current)
                    return;
                const request = { ...target, seq: plan.seq, voice: plan.voice, ...segment };
                if (!await this.receive(run, this.ports.synthesize(request, run.abort.signal), plan.sampleRate))
                    return;
                next++;
            }
        }
        catch (error) {
            if (run !== this.current)
                return;
            const { kind, passing } = failureOf(error);
            failure = kind;
            if (plan !== undefined && passing)
                this.kept = { target, plan, next };
        }
        await this.end(run, failure);
    }
    async audition(run, sample) {
        let failure;
        try {
            const frames = this.ports.sample({ voice: sample.voice, language: sample.language }, run.abort.signal);
            if (!await this.receive(run, frames, sample.sampleRate))
                return;
        }
        catch (error) {
            if (run !== this.current)
                return;
            failure = failureOf(error).kind;
        }
        await this.end(run, failure);
    }
    async receive(run, frames, sampleRate) {
        for await (const frame of frames) {
            if (run !== this.current)
                return false;
            run.player.enqueue(samples(frame.pcm), sampleRate);
            this.audible(run);
        }
        return true;
    }
    async end(run, failure) {
        run.closing = true;
        await this.playedDownTo(run, 0);
        if (run === this.current)
            this.finish(run, failure);
    }
    async playedDownTo(run, ms) {
        for (;;) {
            const excess = run.player.bufferedSeconds() * 1000 - ms;
            if (run !== this.current || excess <= 0)
                return;
            await new Promise((resolve) => {
                const wake = () => {
                    clearTimeout(timer);
                    run.abort.signal.removeEventListener('abort', wake);
                    resolve();
                };
                const timer = setTimeout(wake, excess + SLACK_MS);
                run.abort.signal.addEventListener('abort', wake, { once: true });
            });
        }
    }
    audible(run) {
        this.phase(run, 'playing');
        clearTimeout(run.drain);
        const check = () => {
            if (run !== this.current || run.closing === true)
                return;
            const left = run.player.bufferedSeconds() * 1000;
            if (left <= 0)
                this.phase(run, 'loading');
            else
                run.drain = setTimeout(check, left + SLACK_MS);
        };
        run.drain = setTimeout(check, run.player.bufferedSeconds() * 1000 + SLACK_MS);
    }
    phase(run, phase) {
        const state = this.state.getSnapshot();
        if (run.subject.kind === 'message') {
            if (state.reading?.phase !== phase)
                this.state.set({ ...state, reading: { ...run.subject.target, phase } });
        }
        else if (state.sample?.phase !== phase) {
            this.state.set({ ...state, sample: { voice: run.subject.voice, phase } });
        }
    }
}
