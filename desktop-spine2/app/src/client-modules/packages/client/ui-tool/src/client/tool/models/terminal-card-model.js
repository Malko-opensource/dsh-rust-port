import { isAbsoluteWorkspacePath, resolveWorkspacePath } from "../../../../../../../../ported/packages/util/workspace-path/src/index.ts";
import { hasSpillNotice } from "../../../../../../spill/spill-policy/src/notice.js";
import { parsedToolCall, singleResultText } from "./raw-tool-call.js";
import { recordedAbsolutePath } from "../../../../../../../../ported/packages/client/ui-tool/src/client/tool/models/recorded-path.ts";
export function terminalBlockLabels(t) {
    return {
        commandLine: line => t('terminal.commandLine', { n: line }),
        signal: signal => t('terminal.signal', { signal }),
        exitCode: code => t('terminal.exitCode', { code }),
        noExitCode: t('terminal.noExitCode'),
        running: t('terminal.running'),
        failed: t('terminal.failed'),
        done: t('terminal.done'),
        copy: t('copy'),
        copied: t('copied'),
        noOutput: t('terminal.noOutput'),
        collapseAria: t('terminal.collapseAria'),
        collapse: t('collapse'),
        expandAria: hidden => t('terminal.expandAria', { n: hidden }),
        expand: hidden => t('terminal.expandRest', { n: hidden }),
    };
}
export function localizeTerminalCardModel(model, t) {
    if (model.copy.kind === 'shell') {
        return {
            card: { command: model.copy.command, ...model.card },
            description: model.copy.description,
        };
    }
    return {
        card: {
            command: model.copy.text === '' ? t('terminal.sendInput') : model.copy.text,
            ...model.card,
        },
        description: t('terminal.session', { sessionId: model.copy.sessionId }),
    };
}
export function terminalFailed(model) {
    const { exitCode, signal, running } = model.card;
    return running !== true && ((exitCode !== undefined && exitCode !== 0) || signal !== undefined);
}
export function terminalExitLabel(model, t) {
    if (model == null || model.card.background || !terminalFailed(model))
        return null;
    const { exitCode, signal } = model.card;
    if (signal !== undefined)
        return t('terminal.signal', { signal });
    if (exitCode == null)
        return t('terminal.noExitCode');
    return t('terminal.exitCode', { code: exitCode });
}
function resolveTerminalCwd(workdir, sessionCwd) {
    if (workdir === undefined || workdir === '')
        return sessionCwd;
    if (sessionCwd === undefined || sessionCwd === '')
        return normalizeSegments(workdir);
    return normalizeSegments(resolveWorkspacePath(sessionCwd, workdir));
}
function normalizeSegments(path) {
    if (!/(?:^|[/\\])\.\.?(?:[/\\]|$)/.test(path))
        return path;
    const unc = /^[/\\]{2}([^/\\]+)[/\\]+([^/\\]+)/.exec(path);
    if (unc !== null) {
        const [matched, server, share] = unc;
        const root = `\\\\${String(server)}\\${String(share)}`;
        const rest = collapse(path.slice(matched.length), true);
        return rest === '' ? root : `${root}\\${rest}`;
    }
    const backslashed = path.includes('\\') && !path.includes('/');
    const separator = backslashed ? '\\' : '/';
    const rooted = /^[/\\]/.test(path);
    const drive = /^[A-Za-z]:/.exec(path)?.[0] ?? '';
    const body = collapse(path.slice(drive.length), rooted || drive !== '', separator);
    const leading = rooted ? separator : '';
    return drive === '' ? `${leading}${body}` : `${drive}${rooted ? leading : separator}${body}`;
}
function collapse(body, rooted, separator = '/') {
    const kept = [];
    for (const segment of body.split(/[/\\]/)) {
        if (segment === '' || segment === '.')
            continue;
        if (segment === '..') {
            if (kept.length > 0 && kept[kept.length - 1] !== '..')
                kept.pop();
            else if (!rooted)
                kept.push(segment);
            continue;
        }
        kept.push(segment);
    }
    return kept.join(separator);
}
function shellCall(name, args) {
    if (name !== 'bash' && name !== 'pwsh')
        return null;
    const { command, description, timeoutMs, workdir, run_in_background: background } = args;
    if (typeof command !== 'string' || command.trim() === '')
        return null;
    if (timeoutMs !== undefined && (typeof timeoutMs !== 'number' || !Number.isFinite(timeoutMs) || timeoutMs <= 0))
        return null;
    if (workdir !== undefined && typeof workdir !== 'string')
        return null;
    if (background !== undefined && typeof background !== 'boolean')
        return null;
    if (description === undefined) {
        return { kind: 'shell', command, description: undefined, workdir: undefined, persistent: true, background: false };
    }
    if (typeof description !== 'string' || description.trim() === '')
        return null;
    return {
        kind: 'shell',
        command,
        description,
        workdir,
        persistent: false,
        background: background === true,
    };
}
export function isBackgroundShellCall(block) {
    const parsed = parsedToolCall(block);
    return parsed !== null && shellCall(parsed.name, parsed.args)?.background === true;
}
export function isSettledPersistentShellCall(block) {
    if (!('kind' in block) || block.parentCallId !== undefined)
        return false;
    const parsed = parsedToolCall(block);
    if (parsed === null)
        return false;
    return shellCall(parsed.name, parsed.args)?.persistent === true;
}
export function isSpilledShellCall(block) {
    if (!('kind' in block))
        return false;
    const parsed = parsedToolCall(block);
    if (parsed === null)
        return false;
    const call = shellCall(parsed.name, parsed.args);
    if (call === null || call.background)
        return false;
    const output = singleResultText(block);
    return output !== undefined && hasSpillNotice(output);
}
function terminalSendCall(name, args) {
    if (name !== 'terminal_send')
        return null;
    const { sessionId, text, submit, run_in_background: background } = args;
    if (typeof sessionId !== 'string' || sessionId === '' || typeof text !== 'string')
        return null;
    if (submit !== undefined && typeof submit !== 'boolean')
        return null;
    if (background !== undefined && typeof background !== 'boolean')
        return null;
    return {
        kind: 'terminal-send',
        text,
        sessionId,
        background: background === true,
    };
}
function parseExitStatus(text) {
    const signal = /\n\[killed by signal: ([^\]\n]+)\]$/.exec(text);
    if (signal?.[1] !== undefined)
        return { output: text.slice(0, signal.index), signal: signal[1] };
    const exit = /\n\[exit code: (-?\d+|null)\]$/.exec(text);
    if (exit?.[1] !== undefined)
        return { output: text.slice(0, exit.index), exitCode: exit[1] === 'null' ? null : Number(exit[1]) };
    return { output: text, exitCode: 0 };
}
export function terminalCardModel(block, sessionCwd) {
    const parsed = parsedToolCall(block);
    if (parsed === null)
        return null;
    const call = shellCall(parsed.name, parsed.args) ?? terminalSendCall(parsed.name, parsed.args);
    if (call === null || (call.kind === 'terminal-send' && call.background))
        return null;
    const copy = call.kind === 'shell'
        ? { kind: 'shell', command: call.command, description: call.description }
        : { kind: 'terminal-send', text: call.text, sessionId: call.sessionId };
    const workdir = call.kind === 'shell' ? call.workdir : undefined;
    const absoluteRequestCwd = workdir !== undefined && isAbsoluteWorkspacePath(workdir) ? normalizeSegments(workdir) : undefined;
    const cwd = 'kind' in block
        ? recordedAbsolutePath(block.meta, 'cwd') ?? (call.kind === 'shell' && block.parentCallId === undefined
            ? resolveTerminalCwd(workdir, sessionCwd) : absoluteRequestCwd)
        : absoluteRequestCwd;
    if (!('kind' in block)) {
        return {
            copy,
            card: {
                cwd,
                output: undefined,
                exitCode: undefined,
                signal: undefined,
                running: true,
                ...(call.kind === 'shell' && call.background ? { background: call.background } : {}),
            },
        };
    }
    if (block.isError || (call.kind === 'shell' && call.persistent) || isSpilledShellCall(block))
        return null;
    if (call.kind === 'shell' && call.background) {
        return { copy, card: { cwd, running: false, background: call.background } };
    }
    const output = singleResultText(block);
    if (output === undefined)
        return null;
    const status = call.kind === 'terminal-send' ? { output } : parseExitStatus(output);
    return {
        copy,
        card: {
            cwd,
            output: status.output,
            exitCode: status.exitCode,
            signal: status.signal,
            running: false,
        },
    };
}
