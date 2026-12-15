import { SessionLogOffset, SessionSeq } from "./types.js";
import { KNOWN_SESSION_EVENT_TYPES, MESSAGE_PROJECTION_EVENT_TYPES } from "./known-event-types.js";
const SURFACE_EVENT_TYPES = new Set([
    'system/message',
    'developer/message',
    'user/message',
    'assistant/message',
    'tool/result',
]);
export function isSurfaceEligibleType(type) {
    return SURFACE_EVENT_TYPES.has(type);
}
export function isSurfaceEvent(event) {
    if (!SURFACE_EVENT_TYPES.has(event.type))
        return false;
    const candidate = event;
    return candidate.surfaceOp !== undefined;
}
export function isAppendSurfaceEvent(event) {
    return isSurfaceEvent(event) && event.surfaceOp === 'append';
}
export function isReplacementSurfaceEvent(event) {
    return isSurfaceEvent(event) && event.surfaceOp !== 'append';
}
export function deriveEventMessage(event, projectedMessages) {
    const projected = projectedMessages?.get(event.seq);
    if (projected !== undefined)
        return projected;
    switch (event.type) {
        case 'user/message': {
            return event.data;
        }
        case 'system/message':
        case 'developer/message':
        case 'assistant/message': {
            if (event.data.message.content.length === 0)
                return null;
            return event.data.message;
        }
        case 'tool/result': {
            return event.data.message;
        }
        default:
            return null;
    }
}
function isRecord(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
export function validateSessionEventData(event, subject) {
    const data = event.data;
    if (SURFACE_EVENT_TYPES.has(event.type) && isRecord(data)) {
        const message = event.type === 'user/message' ? data : data['message'];
        if (isRecord(message)) {
            if ((event.type === 'developer/message') !== (message['role'] === 'developer')) {
                throw new Error(`${subject} developer/message and developer role must occur together`);
            }
            if (message['role'] !== 'developer' && Array.isArray(message['content'])
                && message['content'].some((block) => isRecord(block)
                    && (block['type'] === 'tool-addition' || block['type'] === 'tool-removal'))) {
                throw new Error(`${subject} tool-change blocks require developer role`);
            }
            if (event.type === 'developer/message' && Array.isArray(message['content'])) {
                let hasAdditions = false;
                for (const block of message['content']) {
                    if (!isRecord(block) || (block['type'] !== 'tool-addition' && block['type'] !== 'tool-removal'))
                        continue;
                    if (typeof block['toolName'] !== 'string' || block['toolName'].length === 0) {
                        throw new Error(`${subject} ${block['type']} requires a nonempty toolName`);
                    }
                    if (block['type'] === 'tool-addition') {
                        hasAdditions = true;
                        if (Object.hasOwn(block, 'tool'))
                            throw new Error(`${subject} tool-addition must omit inline tool definitions`);
                    }
                }
                if (hasAdditions ? !isEventSeq(data['headerSeq']) : Object.hasOwn(data, 'headerSeq')) {
                    throw new Error(`${subject} requires headerSeq exactly when tool additions are present`);
                }
            }
        }
    }
    if (event.type === 'request/header') {
        if (!isRecord(data))
            throw new Error(`${subject} data must be an object`);
        const header = data['header'];
        if (!isRecord(header))
            throw new Error(`${subject} header must be an object`);
        if (Object.hasOwn(header, 'system'))
            throw new Error(`${subject} must omit header.system; use system/message`);
        if (Array.isArray(header['tools']) && header['tools'].length === 0) {
            throw new Error(`${subject} must omit empty tools`);
        }
        const defaults = header['adapterDefaults'];
        if (isRecord(defaults) && Object.keys(defaults).length === 0) {
            throw new Error(`${subject} must omit empty adapterDefaults`);
        }
    }
    else if (event.type === 'tool/result') {
        if (!isRecord(data))
            throw new Error(`${subject} data must be an object`);
        if (data['error'] === undefined)
            return;
        const message = data['message'];
        if (!isRecord(message) || message['isError'] !== true) {
            throw new Error(`${subject} error requires message.isError === true`);
        }
    }
}
function createFoldState() {
    return { nodes: [], replaceGeneration: 0, contentGeneration: 0, projectedMessages: new Map(), projections: new Set() };
}
function isEventSeq(value) {
    return typeof value === 'number'
        && Number.isSafeInteger(value)
        && value >= 0
        && !Object.is(value, -0);
}
function isReplaceOp(value) {
    const op = value;
    return Object.keys(op).length === 3
        && Object.hasOwn(op, 'op')
        && Object.hasOwn(op, 'startSeq')
        && Object.hasOwn(op, 'endSeq')
        && op['op'] === 'replace'
        && isEventSeq(op['startSeq'])
        && isEventSeq(op['endSeq']);
}
function surfaceOpOf(event) {
    const raw = event;
    if (!isSurfaceEligibleType(event.type)) {
        if (!KNOWN_SESSION_EVENT_TYPES.has(event.type) && event.ignorable === true)
            return;
        if (raw.surfaceOp !== undefined) {
            throw new Error(`session event "${event.type}" is not surface-eligible and cannot carry surfaceOp`);
        }
        if (raw.sourceEventSeqs !== undefined) {
            throw new Error(`session event "${event.type}" is not surface-eligible and cannot carry sourceEventSeqs`);
        }
        return;
    }
    const op = raw.surfaceOp;
    if (op === undefined) {
        throw new Error(`session event "${event.type}" is surface-eligible and requires a surfaceOp marker`);
    }
    if (op === 'append')
        return op;
    if (op === null || typeof op !== 'object' || Array.isArray(op)) {
        throw new Error(`session event "${event.type}" carries an invalid surfaceOp`);
    }
    if (!isReplaceOp(op)) {
        throw new Error(`session event "${event.type}" carries an invalid replace surfaceOp`);
    }
    return op;
}
function assertSourceEventReferences(event, shadowedSeqs) {
    const raw = event.sourceEventSeqs;
    if (event.type === 'assistant/message' && raw !== undefined) {
        throw new Error('assistant/message embeds its source stream and cannot carry sourceEventSeqs');
    }
    const sources = new Set();
    if (raw !== undefined) {
        if (!Array.isArray(raw)) {
            throw new Error(`sourceEventSeqs on event at seq ${event.seq} must be an array when present`);
        }
        if (raw.length === 0) {
            throw new Error('sourceEventSeqs must not be empty');
        }
        let nonEarlierSource;
        for (const source of raw) {
            if (!isEventSeq(source)) {
                throw new Error(`session event "${event.type}" sourceEventSeqs must densely contain non-negative safe integers`);
            }
            sources.add(source);
            if (nonEarlierSource === undefined && source >= event.seq)
                nonEarlierSource = source;
        }
        if (sources.size !== raw.length) {
            throw new Error('sourceEventSeqs must not contain duplicates');
        }
        if (nonEarlierSource !== undefined) {
            throw new Error(`sourceEventSeqs must reference earlier events: ${nonEarlierSource} >= current seq ${event.seq}`);
        }
    }
    const missing = shadowedSeqs.filter(seq => !sources.has(seq));
    if (missing.length > 0) {
        throw new Error(`surface replace: sourceEventSeqs must include every shadowed surface node; missing ${missing.join(', ')}`);
    }
}
function assertDeveloperHeader(event, read) {
    if (event.type !== 'developer/message')
        return;
    validateSessionEventData(event, `developer/message at seq ${event.seq}`);
    if (event.data.headerSeq === undefined)
        return;
    const headerSeq = event.data.headerSeq;
    const headerEvent = read(headerSeq);
    if (headerSeq >= event.seq || headerEvent?.type !== 'request/header') {
        throw new Error('developer/message headerSeq must reference an earlier request/header');
    }
    for (const block of event.data.message.content) {
        if (block.type !== 'tool-addition')
            continue;
        const definitions = headerEvent.data.header.tools?.filter(tool => tool.name === block.toolName) ?? [];
        if (definitions.length !== 1) {
            throw new Error(`developer/message tool-addition "${block.toolName}" must name exactly one tool in headerSeq ${headerSeq}`);
        }
        const definition = definitions[0];
        if (typeof definition.description !== 'string' || !isRecord(definition.parameters)) {
            throw new Error(`developer/message tool-addition "${block.toolName}" requires a complete tool definition in headerSeq ${headerSeq}`);
        }
        if (Object.hasOwn(definition, 'deferLoading') && definition.deferLoading !== true) {
            throw new Error('developer/message referenced tool deferLoading must be true when present');
        }
    }
}
export function validateSurfaceMetadata(event) {
    const op = surfaceOpOf(event);
    if (op !== undefined && op !== 'append'
        && (op.startSeq >= event.seq || op.endSeq >= event.seq)) {
        throw new Error(`surface replace at seq ${event.seq}: startSeq and endSeq must reference earlier events`);
    }
    if (op !== undefined)
        assertSourceEventReferences(event, []);
    return op;
}
function replacementRange(state, op) {
    const startIdx = state.nodes.indexOf(op.startSeq);
    if (startIdx === -1) {
        throw new Error(`surface replace: start seq ${op.startSeq} not found in surface`);
    }
    const endIdx = state.nodes.indexOf(op.endSeq);
    if (endIdx === -1) {
        throw new Error(`surface replace: end seq ${op.endSeq} not found in surface`);
    }
    if (startIdx > endIdx) {
        throw new Error(`surface replace: start seq ${op.startSeq} (index ${startIdx}) is after end seq ${op.endSeq} (index ${endIdx})`);
    }
    return {
        startIdx,
        endIdx,
        shadowedSeqs: state.nodes.slice(startIdx, endIdx + 1),
    };
}
function isDeepEqualJson(a, b) {
    if (a === b)
        return true;
    if (Array.isArray(a) || Array.isArray(b)) {
        if (!Array.isArray(a) || !Array.isArray(b) || a.length !== b.length)
            return false;
        return a.every((item, i) => isDeepEqualJson(item, b[i]));
    }
    if (typeof a !== 'object' || typeof b !== 'object' || a === null || b === null)
        return false;
    const aKeys = Object.keys(a);
    const bRecord = b;
    if (aKeys.length !== Object.keys(b).length)
        return false;
    return aKeys.every(key => Object.hasOwn(b, key) && isDeepEqualJson(a[key], bRecord[key]));
}
function assertToolResultRewrite(event, shadowedSeqs, read) {
    if (event.type !== 'tool/result')
        return;
    if (shadowedSeqs.length !== 1) {
        throw new Error('tool/result surface replacement must rewrite exactly one current node');
    }
    for (const originalSeq of shadowedSeqs) {
        const original = read(originalSeq);
        if (original?.type !== 'tool/result') {
            throw new Error('tool/result surface replacement must target a current tool/result');
        }
        const originalRest = { ...original.data };
        const replacementRest = { ...event.data };
        originalRest['message'] = {
            ...original.data.message,
            content: null,
        };
        replacementRest['message'] = {
            ...event.data.message,
            content: null,
        };
        if (!isDeepEqualJson(originalRest, replacementRest)) {
            throw new Error('tool/result surface replacement may change only content');
        }
    }
}
function assertSystemHeadRewrite(event, state, startIdx, shadowedSeqs, read) {
    if (startIdx !== 0)
        return;
    const head = read(state.nodes[0]);
    if (head?.type !== 'system/message')
        return;
    if (event.type !== 'system/message' || shadowedSeqs.length !== 1) {
        throw new Error('surface replace: node 0 holds the system prompt and may be rewritten only by a system/message over exactly that node');
    }
}
function planSurfaceEvent(state, event, expectedSeq, events, baseSeq, projections, candidates) {
    if (event.seq !== expectedSeq) {
        throw new Error(`session event seq ${event.seq} is not contiguous; expected ${expectedSeq}`);
    }
    const surfaceOp = validateSurfaceMetadata(event);
    const read = (seq) => {
        const index = seq - baseSeq;
        return index < events.length ? events[index] : candidates?.[index - events.length];
    };
    assertDeveloperHeader(event, read);
    const projection = projections.find(item => item.type === event.type);
    if (projection !== undefined) {
        let projectionEvents;
        return { kind: 'project', projection, messages: projection.project(event, {
                nodes: state.nodes,
                get events() { return candidates === undefined ? events : (projectionEvents ??= [...events, ...candidates]); },
                baseSeq,
                messages: state.projectedMessages,
            }) };
    }
    if (MESSAGE_PROJECTION_EVENT_TYPES.has(event.type)) {
        throw new Error(`session event "${event.type}" requires a message projection; load its owning plugin or supply its projection definition`);
    }
    if (surfaceOp === undefined)
        return;
    if (surfaceOp === 'append') {
        return { kind: 'append', seq: event.seq };
    }
    const range = replacementRange(state, surfaceOp);
    assertSourceEventReferences(event, range.shadowedSeqs);
    assertToolResultRewrite(event, range.shadowedSeqs, read);
    assertSystemHeadRewrite(event, state, range.startIdx, range.shadowedSeqs, read);
    return {
        kind: 'replace',
        seq: event.seq,
        start: surfaceOp.startSeq,
        end: surfaceOp.endSeq,
        ...range,
    };
}
function applySurfaceEvent(state, event, expectedSeq, events, baseSeq, projections) {
    const plan = planSurfaceEvent(state, event, expectedSeq, events, baseSeq, projections);
    return applySurfacePlan(state, plan);
}
function applySurfacePlan(state, plan) {
    if (plan?.kind === 'append') {
        state.nodes.push(plan.seq);
    }
    else if (plan?.kind === 'replace') {
        state.nodes.splice(plan.startIdx, plan.endIdx - plan.startIdx + 1, plan.seq);
        state.replaceGeneration += 1;
        state.contentGeneration += 1;
    }
    else if (plan?.kind === 'project') {
        for (const [seq, message] of plan.messages)
            state.projectedMessages.set(seq, message);
        state.projections.add(plan.projection);
        state.contentGeneration += 1;
    }
    if (plan?.kind !== 'replace')
        return;
    return {
        seq: plan.seq,
        start: plan.start,
        end: plan.end,
        shadowedSeqs: plan.shadowedSeqs,
    };
}
export function foldSurface(events, projections = []) {
    const state = createFoldState();
    const replacements = [];
    for (const [index, event] of events.entries()) {
        const replacement = applySurfaceEvent(state, event, SessionSeq(index), events, SessionLogOffset(0), projections);
        if (replacement !== undefined)
            replacements.push(replacement);
    }
    return { nodes: [...state.nodes], replacements, projectedMessages: new Map(state.projectedMessages) };
}
export class SurfaceManager {
    log;
    baseSeq;
    projections;
    _state = createFoldState();
    _lastProcessedSeq;
    _pendingPlan;
    constructor(log, baseSeq = SessionLogOffset(0), projections = []) {
        this.log = log;
        this.baseSeq = baseSeq;
        this.projections = projections;
        this._lastProcessedSeq = baseSeq === 0 ? -1 : SessionSeq(baseSeq - 1);
    }
    validateNext(event) {
        this._assertProjections();
        if (this._lastProcessedSeq < this.baseSeq + this.log.length - 1)
            this._processDelta();
        const expectedSeq = SessionSeq(this.baseSeq + this.log.length);
        this._pendingPlan = {
            event,
            expectedSeq,
            plan: planSurfaceEvent(this._state, event, expectedSeq, this.log, this.baseSeq, this.projections),
        };
    }
    prepareBatch(events) {
        this._assertProjections();
        if (this._lastProcessedSeq < this.baseSeq + this.log.length - 1)
            this._processDelta();
        const lastProcessedSeq = SessionSeq(this.baseSeq + this.log.length + events.length - 1);
        if (events.every(event => (event.surfaceOp === undefined || event.surfaceOp === 'append')
            && !this.projections.some(projection => projection.type === event.type))) {
            const plans = events.map((event, index) => planSurfaceEvent(this._state, event, SessionSeq(this.baseSeq + this.log.length + index), this.log, this.baseSeq, this.projections, events));
            return () => {
                for (const plan of plans)
                    applySurfacePlan(this._state, plan);
                this._lastProcessedSeq = lastProcessedSeq;
                this._pendingPlan = undefined;
            };
        }
        const state = {
            ...this._state,
            nodes: [...this._state.nodes],
            projectedMessages: new Map(this._state.projectedMessages),
            projections: new Set(this._state.projections),
        };
        const plans = events.map((event, index) => {
            const plan = planSurfaceEvent(state, event, SessionSeq(this.baseSeq + this.log.length + index), this.log, this.baseSeq, this.projections, events);
            applySurfacePlan(state, plan);
            return plan;
        });
        return () => {
            for (const plan of plans)
                applySurfacePlan(this._state, plan);
            this._lastProcessedSeq = lastProcessedSeq;
            this._pendingPlan = undefined;
        };
    }
    get replaceGeneration() {
        this._assertProjections();
        if (this._lastProcessedSeq < this.baseSeq + this.log.length - 1)
            this._processDelta();
        return this._state.replaceGeneration;
    }
    get contentGeneration() {
        this._assertProjections();
        if (this._lastProcessedSeq < this.baseSeq + this.log.length - 1)
            this._processDelta();
        return this._state.contentGeneration;
    }
    deriveEventMessage(event) {
        this._assertProjections();
        if (this._lastProcessedSeq < this.baseSeq + this.log.length - 1)
            this._processDelta();
        return deriveEventMessage(event, this._state.projectedMessages);
    }
    get nodes() {
        this._assertProjections();
        if (this._lastProcessedSeq < this.baseSeq + this.log.length - 1)
            this._processDelta();
        return this._state.nodes;
    }
    get systemNodes() {
        const systems = [];
        for (const seq of this.nodes) {
            const event = this.log[seq - this.baseSeq];
            if (event?.type === 'system/message')
                systems.push({ seq, isEmpty: event.data.message.content.length === 0 });
        }
        return systems;
    }
    _processDelta() {
        const tailSeq = this.baseSeq + this.log.length - 1;
        for (let seq = this._lastProcessedSeq + 1; seq <= tailSeq; seq++) {
            const index = seq - this.baseSeq;
            const event = this.log[index];
            const pending = this._pendingPlan;
            if (pending?.event === event && pending.expectedSeq === seq) {
                applySurfacePlan(this._state, pending.plan);
            }
            else {
                applySurfaceEvent(this._state, event, SessionSeq(seq), this.log, this.baseSeq, this.projections);
            }
            if (pending !== undefined && pending.expectedSeq <= seq)
                this._pendingPlan = undefined;
            this._lastProcessedSeq = SessionSeq(seq);
        }
    }
    _assertProjections() {
        const candidate = this._pendingPlan;
        const pending = candidate !== undefined && this.log[candidate.expectedSeq - this.baseSeq] === candidate.event
            ? candidate.plan : undefined;
        const required = pending?.kind === 'project'
            ? [...this._state.projections, pending.projection]
            : this._state.projections;
        for (const projection of required) {
            if (!this.projections.includes(projection)) {
                throw new Error(`session message projection "${projection.type}" was removed or replaced; restore the session with its owning plugin`);
            }
        }
    }
}
