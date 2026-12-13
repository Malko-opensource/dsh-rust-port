import { parsePatch, PatchParseError } from "../../../../../../fs/fs-patch/src/index.js";
import { abbreviateHomePath, isAbsoluteWorkspacePath, relativizeToCwd } from "../../../../../../../../ported/packages/util/workspace-path/src/index.ts";
import { recordedAbsolutePath } from "../../../../../../../../ported/packages/client/ui-tool/src/client/tool/models/recorded-path.ts";
export const VARIANT_TITLE_KEYS = {
    search: 'tool.title.search', read: 'tool.title.read', bash: 'tool.title.bash',
    write: 'tool.title.write', edit: 'tool.title.edit', code: 'tool.title.code',
    others: 'tool.title.generic',
};
const TOOL_VARIANTS = {
    bash: 'bash',
    pwsh: 'bash',
    read: 'read',
    read_image: 'read',
    web_fetch: 'read',
    web_search: 'search',
    grep: 'search',
    glob: 'search',
    write: 'write',
    edit: 'edit',
    apply_patch: 'edit',
    run_code: 'code',
    cua_run_code: 'code',
    cordis_package_inspect: 'read',
    cordis_runtime_inspect: 'read',
    cordis_run: 'others',
    cordis_stop: 'others',
    cordis_undefine: 'others',
};
const TOOL_TITLE_KEYS = {
    apply_patch: 'tool.title.applyPatch',
    cordis_package_inspect: 'tool.title.inspect',
    cordis_runtime_inspect: 'tool.title.inspect',
    cordis_run: 'tool.title.runCordis',
    cordis_stop: 'tool.title.stopCordis',
    cordis_undefine: 'tool.title.removeCordis',
    pwsh: 'tool.title.pwsh',
    read_image: 'tool.title.readImage',
    todo_write: 'todo.rowTitle',
    ask_user_question: 'ask.rowTitle',
    create_goal: 'tool.title.createGoal',
    get_goal: 'tool.title.getGoal',
    update_goal: 'tool.title.updateGoal',
    schedule_create: 'tool.title.createSchedule',
    schedule_list: 'tool.title.listSchedules',
    schedule_view: 'tool.title.viewSchedule',
    schedule_edit: 'tool.title.editSchedule',
    schedule_delete: 'tool.title.deleteSchedule',
    schedule_update: 'tool.title.updateSchedule',
    cordis_inspect: 'tool.title.inspect',
    cordis_inspect_list: 'tool.title.inspectProviders',
    cordis_inspect_query: 'tool.title.queryRuntime',
    cordis_inspect_self: 'tool.title.inspectPlugins',
    workflow: 'tool.title.workflow',
    ralph: 'tool.title.ralph',
    session_event_read: 'tool.title.readEvent',
    session_event_search: 'tool.title.searchEvents',
    session_event_trace: 'tool.title.traceEvent',
    session_search: 'tool.title.searchSessions',
    session_trace: 'tool.title.traceSession',
    list_subagent_models: 'tool.title.listModels',
    subagent: 'tool.title.subagent',
    subagent_fork: 'tool.title.subagentFork',
    list_agents: 'tool.title.listAgents',
    send_message: 'tool.title.sendMessage',
    session_send_message: 'tool.title.sendMessage',
    interrupt_agent: 'tool.title.interruptAgent',
    job_list: 'tool.title.listJobs',
    job_output: 'tool.title.readJob',
    job_kill: 'tool.title.killJob',
    terminal_open: 'tool.title.openTerminal',
    terminal_read: 'tool.title.readTerminal',
    terminal_list: 'tool.title.listTerminals',
    terminal_signal: 'tool.title.signalTerminal',
    terminal_close: 'tool.title.closeTerminal',
    lsp: 'tool.title.lsp',
    spawn_teammate: 'tool.title.spawnTeammate',
    team_task_create: 'tool.title.createTeamTask',
    team_task_get: 'tool.title.getTeamTask',
    team_task_update: 'tool.title.updateTeamTask',
    team_task_list: 'tool.title.listTeamTasks',
    wait_agent: 'tool.title.waitAgent',
};
export function classifyTool(toolName) {
    return TOOL_VARIANTS[toolName] ?? 'others';
}
export function toolTitleKey(toolName) {
    return TOOL_TITLE_KEYS[toolName] ?? VARIANT_TITLE_KEYS[classifyTool(toolName)];
}
export const FILE_TARGET_SEPARATOR = ', ';
export const FILE_TARGET_MOVE = ' → ';
function deriveAutoReviewDenial(block) {
    if (!('kind' in block) || !block.isError)
        return null;
    const error = block.error;
    if (error?.name !== 'AutoReviewDeniedError' || error.code !== 'AUTO_REVIEW_DENIED')
        return null;
    return { reason: typeof error.reason === 'string' ? error.reason : null };
}
export function resultText(node, formatImage) {
    const parts = [];
    for (const block of node.content) {
        if (block.type === 'text')
            parts.push(block.text);
        else {
            const image = block.type === 'image' ? formatImage?.(block.attachment) : undefined;
            parts.push(image ?? JSON.stringify(block, null, 2));
        }
    }
    if (parts.length === 0 && node.error !== undefined) {
        parts.push(`${node.error.name}: ${node.error.code}`);
    }
    return parts.reduce((text, part, index) => text + (index === 0 || text.endsWith('\n') ? '' : '\n') + part, '');
}
export function formatResultImage(image, t) {
    if (typeof image !== 'object' || image === null || Array.isArray(image))
        return undefined;
    const { attachmentId, name, width, height, bytes } = image;
    if (typeof attachmentId !== 'string' || attachmentId === ''
        || name !== undefined && typeof name !== 'string'
        || ![width, height, bytes].every(value => typeof value === 'number' && Number.isInteger(value) && value > 0))
        return undefined;
    return `${name ?? attachmentId} (${t('row.imageSize', { width, height, bytes })})`;
}
function parseArgs(argsRaw) {
    try {
        return JSON.parse(argsRaw);
    }
    catch {
        return undefined;
    }
}
function firstLine(text) {
    const nl = text.indexOf('\n');
    return nl === -1 ? text : text.slice(0, nl);
}
function pickString(args, keys) {
    for (const key of keys) {
        const v = args[key];
        if (typeof v === 'string' && v !== '')
            return v;
    }
    return undefined;
}
const SUMMARY_KEYS = {
    bash: ['description', 'command'],
    read: ['path', 'file_path', 'url'],
    search: ['query', 'pattern', 'url'],
    write: ['path', 'file_path'],
    edit: ['path', 'file_path'],
    code: ['description'],
    others: [],
};
function deriveSummary(variant, argsRaw) {
    const parsed = parseArgs(argsRaw);
    if (typeof parsed !== 'object' || parsed === null)
        return firstLine(argsRaw);
    const args = parsed;
    if (variant === 'search' && Array.isArray(args.queries)) {
        const queries = args.queries.filter((query) => typeof query === 'string' && query !== '');
        if (queries.length > 0)
            return queries.map(firstLine).join(', ');
    }
    const picked = pickString(args, SUMMARY_KEYS[variant]);
    if (picked !== undefined)
        return firstLine(picked);
    for (const v of Object.values(args)) {
        if (typeof v === 'string' && v !== '')
            return firstLine(v);
    }
    return firstLine(argsRaw);
}
const FILE_PATH_KEYS = ['path', 'file_path'];
const FILE_PATH_VARIANTS = new Set(['read', 'write', 'edit']);
function argumentSummary(variant, args, cwd, home) {
    if (FILE_PATH_VARIANTS.has(variant)) {
        const path = args.complete('file_path') ? args.text('file_path') : undefined;
        const filePath = path !== undefined && path !== '' && args.complete('file_path') ? firstLine(path) : undefined;
        return { summary: filePath === undefined ? '' : abbreviateHomePath(relativizeToCwd(filePath, cwd), home), filePath };
    }
    const description = args.text('description');
    return { summary: description === undefined ? '' : firstLine(description), filePath: undefined };
}
function patchSummary(args, cwd, home) {
    const patch = args.complete('input') ? args.text('input') : undefined;
    let operations = [];
    if (patch !== undefined) {
        try {
            operations = parsePatch(patch);
        }
        catch (error) {
            if (!(error instanceof PatchParseError))
                throw error;
        }
    }
    const display = (path) => abbreviateHomePath(relativizeToCwd(path, cwd), home);
    const targets = operations.map((operation) => {
        const moveTo = operation.kind === 'update' ? operation.moveTo : undefined;
        return moveTo === undefined
            ? { id: operation.lineNumber, label: display(operation.path), filePath: operation.kind === 'delete' ? undefined : operation.path }
            : { id: operation.lineNumber, from: display(operation.path), label: display(moveTo), filePath: moveTo };
    });
    const summary = targets.map(target => target.from === undefined ? target.label
        : `${target.from}${FILE_TARGET_MOVE}${target.label}`).join(FILE_TARGET_SEPARATOR);
    const only = operations.length === 1 ? operations[0] : undefined;
    return {
        summary, targets,
        filePath: only?.kind === 'add' || only?.kind === 'update' && only.moveTo === undefined ? only.path : undefined,
    };
}
function deriveFilePath(variant, argsRaw) {
    if (!FILE_PATH_VARIANTS.has(variant))
        return undefined;
    const parsed = parseArgs(argsRaw);
    if (typeof parsed !== 'object' || parsed === null)
        return undefined;
    const picked = pickString(parsed, FILE_PATH_KEYS);
    return picked === undefined ? undefined : firstLine(picked);
}
export function formatToolBody(variant, argsRaw) {
    if (argsRaw === '')
        return null;
    const parsed = parseArgs(argsRaw);
    if (parsed === undefined)
        return argsRaw;
    if (variant === 'code' && typeof parsed === 'object' && parsed !== null) {
        const code = parsed.code;
        if (typeof code === 'string' && code !== '')
            return code;
    }
    return JSON.stringify(parsed, null, 2);
}
export function toolRowModel(toolName, block, cwd, home, formatImage) {
    const variant = classifyTool(toolName);
    const titleKey = toolTitleKey(toolName);
    const done = 'kind' in block;
    const argsRaw = done ? block.call?.argsRaw ?? '' : block.phase === 'start' ? block.argsRaw : null;
    const stopped = done && typeof block.meta === 'object' && block.meta !== null
        && !Array.isArray(block.meta) && block.meta.stopped === true;
    const patch = toolName === 'apply_patch' ? patchSummary(block.args, cwd, home) : undefined;
    const primary = patch ?? argumentSummary(variant, block.args, cwd, home);
    const argumentPath = primary.filePath ?? (argsRaw === null ? undefined : deriveFilePath(variant, argsRaw));
    const recordedPath = done ? recordedAbsolutePath(block.meta, 'path') : undefined;
    const usableArgumentPath = (path) => isAbsoluteWorkspacePath(path)
        || done && !block.isError && block.parentCallId === undefined;
    const canUseArgumentPath = argumentPath !== undefined && usableArgumentPath(argumentPath);
    const fileTargets = patch !== undefined && (patch.targets.length > 1 || patch.targets.some(target => target.from !== undefined))
        ? patch.targets.map(target => target.filePath === undefined || usableArgumentPath(target.filePath) ? target
            : { ...target, filePath: undefined })
        : undefined;
    const filePath = argumentPath === undefined ? undefined
        : recordedPath ?? (canUseArgumentPath ? argumentPath : undefined);
    const state = !done ? block.phase === 'preparing' ? 'preparing' : 'running'
        : block.error?.code === 'interrupted' ? 'stopped'
            : block.isError || stopped ? 'error' : 'ok';
    const base = toolName === 'apply_patch' || primary.summary !== '' || argsRaw === null ? primary.summary
        : argsRaw === '' ? block.callId
            : abbreviateHomePath(relativizeToCwd(deriveSummary(variant, argsRaw), cwd), home);
    const summary = [titleKey === 'tool.title.generic' ? toolName : '', base].filter(Boolean).join(' · ');
    const output = done ? (resultText(block, formatImage) || null) : null;
    const errorSummary = state === 'error' && output !== null ? firstLine(output) : null;
    const bodyRaw = argsRaw === '' ? null : argsRaw;
    return {
        variant,
        titleKey,
        summary,
        filePath,
        fileTargets,
        bodyRaw,
        output,
        errorSummary,
        autoReviewDenial: deriveAutoReviewDenial(block),
        state,
    };
}
