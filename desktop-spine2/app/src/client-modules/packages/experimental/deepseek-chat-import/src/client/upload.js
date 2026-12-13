import { UPLOAD_ROUTE } from "../protocol.js";
function createAnswerReader() {
    let parsed = 0;
    return (text) => {
        const steps = [];
        for (let end = text.indexOf('\n', parsed); end >= 0; end = text.indexOf('\n', parsed)) {
            const line = parseLine(text.slice(parsed, end));
            parsed = end + 1;
            if (line === undefined)
                steps.push({ kind: 'invalid' });
            else if (line.type === 'progress')
                steps.push({ kind: 'progress', done: line.done, total: line.total });
            else
                steps.push({ kind: 'outcome', outcome: line.outcome });
        }
        return steps;
    };
}
const INVALID_ANSWER = 'the server answered with invalid JSON';
function createAnswerCollector(onProgress) {
    const read = createAnswerReader();
    const state = { invalid: false };
    return {
        take(text) {
            for (const step of read(text)) {
                if (step.kind === 'invalid') {
                    state.invalid = true;
                    return true;
                }
                if (step.kind === 'progress')
                    onProgress({ phase: 'importing', done: step.done, total: step.total });
                else
                    state.outcome = step.outcome;
            }
            return false;
        },
        finish() {
            if (state.invalid)
                return { ok: false, transport: INVALID_ANSWER };
            if (state.outcome !== undefined)
                return state.outcome;
            return { ok: false, transport: 'the server ended the answer without a result' };
        },
    };
}
export function uploadArchive(file, workspaceId, onProgress, signal) {
    const url = new URL(`${UPLOAD_ROUTE}?${new URLSearchParams({ workspaceId }).toString()}`, document.baseURI);
    const carrier = globalThis.__DSH_TRANSPORT__?.fetch;
    return carrier === undefined ? sendWithXhr(file, url, onProgress, signal) : sendWithCarrier(carrier, file, url, onProgress, signal);
}
async function sendWithCarrier(carrier, file, url, onProgress, signal) {
    onProgress({ phase: 'reading' });
    let response;
    try {
        response = await carrier(url.href, { method: 'POST', body: file, headers: { 'content-type': 'application/octet-stream' }, signal });
    }
    catch (error) {
        if (signal.aborted)
            return { ok: false, transport: 'the upload was cancelled' };
        return { ok: false, transport: error instanceof Error ? error.message : String(error) };
    }
    if (response.status !== 200)
        return { ok: false, transport: `HTTP ${response.status}: ${await response.text()}` };
    const answer = createAnswerCollector(onProgress);
    try {
        const body = response.body;
        if (body === null) {
            answer.take(await response.text());
        }
        else {
            const reader = body.pipeThrough(new TextDecoderStream()).getReader();
            let text = '';
            for (;;) {
                const { done, value } = await reader.read();
                if (done)
                    break;
                text += value;
                if (answer.take(text)) {
                    void reader.cancel();
                    return answer.finish();
                }
            }
        }
    }
    catch (error) {
        if (signal.aborted)
            return { ok: false, transport: 'the upload was cancelled' };
        return { ok: false, transport: error instanceof Error ? error.message : String(error) };
    }
    return answer.finish();
}
function sendWithXhr(file, url, onProgress, signal) {
    return new Promise((resolve) => {
        const xhr = new XMLHttpRequest();
        const answer = createAnswerCollector(onProgress);
        let settled = false;
        const settle = (result) => {
            if (settled)
                return;
            settled = true;
            resolve(result);
        };
        const take = () => {
            if (settled)
                return;
            if (answer.take(xhr.responseText)) {
                settle({ ok: false, transport: INVALID_ANSWER });
                xhr.abort();
            }
        };
        xhr.open('POST', url.href);
        xhr.setRequestHeader('content-type', 'application/octet-stream');
        xhr.upload.onprogress = (event) => {
            if (event.lengthComputable && event.total > 0)
                onProgress({ phase: 'uploading', fraction: event.loaded / event.total });
        };
        xhr.upload.onload = () => { onProgress({ phase: 'reading' }); };
        xhr.onprogress = () => { if (xhr.status === 200)
            take(); };
        xhr.onload = () => {
            if (settled)
                return;
            if (xhr.status !== 200) {
                settle({ ok: false, transport: `HTTP ${xhr.status}: ${xhr.responseText}` });
                return;
            }
            take();
            settle(answer.finish());
        };
        xhr.onerror = () => { settle({ ok: false, transport: 'the upload connection failed' }); };
        xhr.onabort = () => { settle({ ok: false, transport: 'the upload was cancelled' }); };
        signal.addEventListener('abort', () => { xhr.abort(); }, { once: true });
        xhr.send(file);
    });
}
const FAILURE_REASONS = new Set([
    'too-large', 'unreadable-archive', 'missing-manifest', 'missing-index', 'unsupported-version', 'no-conversations', 'workspace-not-found', 'busy',
]);
function isObject(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
function isReason(value) {
    return typeof value === 'string' && FAILURE_REASONS.has(value);
}
function isSkip(value) {
    return isObject(value)
        && typeof value.conversationId === 'string'
        && (value.title === null || typeof value.title === 'string')
        && typeof value.reason === 'string';
}
function isResult(value) {
    return isObject(value)
        && typeof value.workspaceId === 'string'
        && typeof value.workspacePath === 'string'
        && Array.isArray(value.sessionIds)
        && value.sessionIds.every(id => typeof id === 'string')
        && typeof value.conversationCount === 'number'
        && typeof value.omittedByLimit === 'number'
        && Array.isArray(value.skipped)
        && value.skipped.every(isSkip);
}
function responseOf(value) {
    if (!isObject(value))
        return undefined;
    if (value.ok === true)
        return isResult(value.value) ? { ok: true, value: value.value } : undefined;
    if (value.ok === false) {
        const error = value.error;
        if (!isObject(error) || !isReason(error.reason) || typeof error.message !== 'string')
            return undefined;
        return { ok: false, error: { reason: error.reason, message: error.message } };
    }
    return undefined;
}
function lineOf(value) {
    if (!isObject(value))
        return undefined;
    if (value.type === 'progress') {
        return typeof value.done === 'number' && typeof value.total === 'number'
            ? { type: 'progress', done: value.done, total: value.total }
            : undefined;
    }
    if (value.type === 'outcome') {
        const outcome = responseOf(value.outcome);
        return outcome === undefined ? undefined : { type: 'outcome', outcome };
    }
    return undefined;
}
function parseLine(text) {
    let value;
    try {
        value = JSON.parse(text);
    }
    catch (_invalidJson) {
        return undefined;
    }
    return lineOf(value);
}
