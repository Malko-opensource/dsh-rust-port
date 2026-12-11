import { validateSessionEventData, validateSurfaceMetadata } from "../../../../core/session/src/surface.js";
export function assertSessionWireEvent(value) {
    const subject = 'session wire event';
    if (typeof value !== 'object' || value === null || Array.isArray(value)) {
        throw new Error(`${subject} must be an object`);
    }
    const event = value;
    for (const key of Object.keys(event)) {
        switch (key) {
            case 'type':
            case 'seq':
            case 'time':
            case 'data':
            case 'ignorable':
            case 'surfaceOp':
            case 'sourceEventSeqs':
                break;
            default:
                throw new Error(`${subject} has unexpected field ${key}`);
        }
    }
    const seq = event['seq'];
    if (typeof event['type'] !== 'string'
        || typeof seq !== 'number' || !Number.isSafeInteger(seq) || seq < 0 || Object.is(seq, -0)
        || typeof event['time'] !== 'number' || !Number.isSafeInteger(event['time'])
        || !Object.hasOwn(event, 'data') || event['data'] === undefined
        || (Object.hasOwn(event, 'ignorable') && event['ignorable'] !== true)) {
        throw new Error(`${subject} has an invalid envelope`);
    }
    const current = event;
    validateSurfaceMetadata(current);
    validateSessionEventData(current, subject);
}
