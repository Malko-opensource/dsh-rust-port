// The Session controller bench of packages/client/ui-session/tests/ui-session.client.spec.ts @ 841f76d
// (createSessionsBench), moved verbatim out of session-scope.test.js so other experimental tests can get real Session
// bindings for the product UiSession (app/src/session-scope/index.js). `roots` collects every bench root Context; the
// test file that uses the bench disposes them after each test.
import { Context } from '../../../app/src/ported/vendor/cordis/src/index.js';
import { MutableSessionEventSource } from '../../../app/src/client-modules/packages/api/session-controller/src/client/contract/events.js';
import { createSnapshotStore } from '../../../app/src/ported/packages/client/store/src/index.ts';
import { vi } from 'vitest';

export const sessionId = (value) => value;
export const roots = [];
export function createSessionsBench(ctx) {
    roots.push(ctx);
    const list = createSnapshotStore({
        ids: [],
        byId: {},
        phase: 'ready',
        projectionsBySession: {},
    });
    const bindings = new Map();
    const scopes = new Map();
    const retention = new Map();
    const retainSource = (id) => {
        let source = retention.get(id);
        if (source === undefined) {
            source = createSnapshotStore({ referenceCount: 0, retainedBy: {} });
            retention.set(id, source);
        }
        return source;
    };
    const resolveBinding = vi.fn((id) => bindings.get(id));
    const createSession = vi.fn(async (options) => options?.sessionId ?? sessionId(`created-${String(options?.workspaceId ?? 'none')}`));
    const retainInfo = vi.fn(id => retainSource(id));
    const sessions = {
        list,
        create: createSession,
        binding: resolveBinding,
        retainInfo,
    };
    return {
        sessions,
        list,
        resolveBinding,
        createSession,
        retainInfo,
        binding(id) {
            const scopeCtx = new Context();
            ctx.effect(() => () => scopeCtx.fiber.dispose());
            const snapshot = createSnapshotStore({
                sessionId: id,
                pendingSubmissions: [],
                running: false,
                subagent: null,
                removed: false,
                openState: 'open',
                openError: null,
                hasMore: false,
                loadingOlder: false, historyLoadStatus: 'idle', historyWasPartial: false,
                promptError: null,
                blank: false,
                lastAgentError: null,
                promptAttempted: false,
                awaitingFirstTurn: false,
            });
            const projections = new Map();
            const session = {
                sessionId: id,
                projections: {
                    faceOf(key) {
                        let source = projections.get(key);
                        if (source === undefined) {
                            source = createSnapshotStore(undefined);
                            projections.set(key, source);
                        }
                        return source;
                    },
                },
                getSnapshot: () => snapshot.getSnapshot(),
                subscribe: (listener) => snapshot.subscribe(listener),
            };
            const binding = {
                sessionId: id,
                session,
                eventSource: new MutableSessionEventSource(),
                ctx: scopeCtx,
            };
            bindings.set(id, binding);
            scopes.set(id, scopeCtx);
            list.update((draft) => {
                if (!draft.ids.includes(id))
                    draft.ids.push(id);
                draft.byId[id] = {
                    id,
                    displayTitle: id,
                    running: false,
                    retainedBy: {},
                    blank: false,
                    updatedAt: 1,
                };
            });
            return binding;
        },
        reference(binding) {
            let released = false;
            const release = vi.fn(() => { released = true; });
            return {
                sessionId: binding.sessionId,
                ready: Promise.resolve(binding),
                get binding() {
                    if (released || bindings.get(binding.sessionId) !== binding)
                        throw new Error('Session reference is released');
                    return binding;
                },
                release,
                [Symbol.dispose]: release,
            };
        },
        setMainView(id, count) {
            this.setRetainInfo(id, count);
            list.update((draft) => {
                const row = draft.byId[id];
                if (row === undefined)
                    throw new Error(`unknown test Session ${id}`);
                draft.byId[id] = {
                    ...row,
                    retainedBy: count === 0 ? {} : { mainView: count },
                };
            });
        },
        setRetainInfo(id, count) {
            retainSource(id).set({
                referenceCount: count,
                retainedBy: count === 0 ? {} : { mainView: count },
            });
        },
        async release(id) {
            bindings.delete(id);
            const scopeCtx = scopes.get(id);
            scopes.delete(id);
            await scopeCtx?.fiber.dispose();
        },
    };
}
