import { isAbsoluteWorkspacePath } from "../../../../../../ported/packages/util/workspace-path/src/index.ts";
import { isAppendSurfaceEvent } from "../../../../core/session/src/surface.js";
import { isChangesEvent } from "../changes.js";
import { basename, isPresentedData, isPresentedFile } from "../presented.js";
function mutationPath(name, argsRaw) {
    let args;
    try {
        args = JSON.parse(argsRaw);
    }
    catch {
        return null;
    }
    if (!isRecord(args))
        return null;
    switch (name) {
        case 'write':
            return typeof args.content === 'string' ? pathValue(args.file_path) : null;
        case 'edit':
            return validEditArgs(args) ? pathValue(args.file_path) : null;
        case 'str_replace_editor':
            return editorMutationPath(args);
        default:
            return null;
    }
}
function validEditArgs(args) {
    return typeof args.old_string === 'string'
        && args.old_string.length > 0
        && typeof args.new_string === 'string'
        && args.old_string !== args.new_string
        && (args.replace_all === undefined || typeof args.replace_all === 'boolean');
}
function editorMutationPath(args) {
    const path = pathValue(args.path);
    if (path === null)
        return null;
    switch (args.command) {
        case 'create':
            return typeof args.file_text === 'string' ? path : null;
        case 'str_replace':
            return typeof args.old_str === 'string'
                && args.old_str.length > 0
                && (args.new_str === undefined || typeof args.new_str === 'string')
                ? path
                : null;
        case 'insert':
            return typeof args.insert_line === 'number'
                && Number.isInteger(args.insert_line)
                && args.insert_line >= 0
                && typeof args.new_str === 'string'
                ? path
                : null;
        default:
            return null;
    }
}
function pathValue(value) {
    return typeof value === 'string' && value.trim().length > 0 ? value : null;
}
function mutationResultPath(argumentPath, meta) {
    if (!isRecord(meta) || !Object.hasOwn(meta, 'path'))
        return argumentPath;
    if (typeof meta.path === 'string' && isAbsoluteWorkspacePath(meta.path))
        return meta.path;
    return isAbsoluteWorkspacePath(argumentPath) ? argumentPath : null;
}
function isRecord(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
export function producedForClosing(data) {
    if (data === undefined)
        return [];
    const paths = [];
    const seen = new Set();
    for (const produced of data.produced) {
        if (seen.has(produced.path))
            continue;
        seen.add(produced.path);
        paths.push(produced.path);
    }
    return paths;
}
export function selectProducedFiles(owner) {
    const paths = producedForClosing(owner.turn.data.get('deliverables'));
    return paths.length === 0 ? null : paths;
}
export const deliverablesDefinition = {
    kind: 'deliverables',
    match: (event) => {
        if (event.type === 'turn/start')
            return { id: String(event.data.turn), role: 'start' };
        if (event.type === 'tool/call')
            return { id: String(event.data.turn), role: 'update' };
        if (event.type === 'deliverables/presented')
            return isPresentedData(event.data) ? { id: String(event.data.turn), role: 'update' } : null;
        if (event.type === 'workspace/changes')
            return isChangesEvent(event.data) ? { id: String(event.data.turn), role: 'update' } : null;
        if (event.type === 'tool/result' && isAppendSurfaceEvent(event)) {
            return { id: String(event.data.turn), role: 'update' };
        }
        return null;
    },
    start: (_context, match) => {
        if (match.event.type !== 'turn/start')
            throw new Error('deliverables start requires turn/start');
        return { turn: match.event.data.turn, calls: new Map(), produced: [] };
    },
    update: (context, match) => {
        if (match.event.type === 'workspace/changes')
            return { ...context.state, changes: { seq: match.event.seq } };
        if (match.event.type === 'deliverables/presented') {
            const { files } = match.event.data;
            const seq = match.event.seq;
            const presented = [];
            for (let index = 0; index < files.length; index += 1) {
                const file = files[index];
                if (isPresentedFile(file))
                    presented.push({ ...file, seq, index });
            }
            if (presented.length === 0)
                return context.state;
            return { ...context.state, presented: [...context.state.presented ?? [], ...presented] };
        }
        if (match.event.type === 'tool/call') {
            const calls = new Map(context.state.calls);
            calls.set(String(match.event.data.callId), mutationPath(match.event.data.name, match.event.data.arguments));
            return { ...context.state, calls };
        }
        if (match.event.type !== 'tool/result')
            return context.state;
        if (match.event.data.message.isError === true)
            return context.state;
        const callId = String(match.event.data.message.source.callId);
        const argumentPath = context.state.calls.get(callId);
        if (argumentPath === null || argumentPath === undefined)
            return context.state;
        const path = mutationResultPath(argumentPath, match.event.data.meta);
        return path === null
            ? context.state
            : {
                ...context.state,
                produced: [...context.state.produced, {
                        path, ...path === argumentPath ? {} : { argumentPath },
                    }],
            };
    },
    buildLocationData: (context, scope, previous) => {
        if (scope !== 'turn' || context.state === undefined)
            return null;
        if (previous?.kind === 'turn'
            && previous.turn === context.state.turn
            && previous.key === 'deliverables'
            && previous.value.produced === context.state.produced
            && previous.value.presented === context.state.presented
            && previous.value.changes === context.state.changes)
            return previous;
        return {
            kind: 'turn',
            turn: context.state.turn,
            key: 'deliverables',
            value: {
                produced: context.state.produced,
                ...context.state.presented === undefined ? {} : { presented: context.state.presented },
                ...context.state.changes === undefined ? {} : { changes: context.state.changes },
            },
        };
    },
};
export function changesForClosing(owner) {
    return owner.turn.data.get('deliverables')?.changes ?? null;
}
export function presentedForClosing(owner) {
    const files = new Map();
    for (const file of owner.turn.data.get('deliverables')?.presented ?? [])
        files.set(file.path, file);
    return [...files.values()];
}
export { basename } from "../presented.js";
export function producedFileMentions(paths, openFile, label, operations = [], getFileTriggerProps) {
    return {
        resolve(value) {
            const matches = new Set(paths.filter(path => path === value || basename(path) === value));
            for (const operation of operations) {
                if (operation.argumentPath === value)
                    matches.add(operation.path);
            }
            const path = matches.size === 1 ? matches.values().next().value : undefined;
            if (path === undefined)
                return undefined;
            const contextMenuProps = getFileTriggerProps?.(path);
            return { open: () => { openFile(path); }, label: label(path), title: path,
                ...(contextMenuProps === undefined ? {} : { contextMenuProps }) };
        },
    };
}
