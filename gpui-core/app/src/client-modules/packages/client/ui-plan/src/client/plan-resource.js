import { RemoteError, remoteErrorOf } from "../../../../../../gateway/protocol/index.js";
import { parsePlanAddress, submittedPlan } from "./plan.js";
export function planResourceProvider(remote) {
    return {
        protocol: 'plan',
        async *open(address, { signal }) {
            const aborted = () => signal.aborted;
            if (aborted())
                return;
            const target = parsePlanAddress(address);
            if (target === undefined) {
                yield { ok: false, error: new RemoteError('plan/invalid-address', 'Invalid plan resource address.', {}) };
                return;
            }
            const sessionAddress = target.session;
            try {
                const first = await remote.events({ address: sessionAddress }, signal);
                if (aborted())
                    return;
                if (!first.ok) {
                    yield { ok: false, error: first.error };
                    return;
                }
                const throughSeq = first.value.cursor;
                let page = { records: first.value.records, hasMore: first.value.hasMore };
                while (true) {
                    for (const entry of page.records) {
                        const plan = submittedPlan(entry.event);
                        if (plan?.callId === target.callId) {
                            yield { ok: true, value: plan };
                            return;
                        }
                    }
                    const beforeSeq = page.records[0]?.event.seq;
                    if (!page.hasMore || beforeSeq === undefined)
                        break;
                    const next = await remote.page({ address: sessionAddress, throughSeq, beforeSeq }, signal);
                    if (aborted())
                        return;
                    if (!next.ok) {
                        yield next;
                        return;
                    }
                    page = next.value;
                }
                yield { ok: false, error: new RemoteError('plan/not-found', 'The submitted plan was not found in this Session.', {}) };
            }
            catch (error) {
                if (!aborted())
                    yield {
                        ok: false,
                        error: remoteErrorOf(error) ?? new RemoteError('plan/read-failed', error instanceof Error ? error.message : String(error), {}),
                    };
            }
        },
    };
}
