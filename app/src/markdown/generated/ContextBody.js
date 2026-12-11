import { element, Fragment, widgetNames } from "../elements.svelte.js";
const JsonBlock = widgetNames.JsonBlock;
import css from "../../ported/packages/client/ui-chat/src/client/chat/ContextBody.module.css";
const MAX_CHARS = 20_000;
const MAX_ENTRIES = 200;
function asRecord(value) {
    return typeof value === 'object' && value !== null && !Array.isArray(value)
        ? value
        : null;
}
function contentRuns(content) {
    const runs = [];
    for (const block of content) {
        if (block.type !== 'text') {
            runs.push({ block });
            continue;
        }
        const last = runs[runs.length - 1];
        if (last !== undefined && 'text' in last)
            last.text += block.text;
        else
            runs.push({ text: block.text });
    }
    return runs;
}
function unknownBlocks(content) {
    return contentRuns(content).flatMap(run => 'block' in run ? [run.block] : []);
}
function boundedText(text, t) {
    return text.length > MAX_CHARS
        ? `${text.slice(0, MAX_CHARS)}\n${t('json.truncated', { total: text.length })}`
        : text;
}
function fieldValue(value, t) {
    const text = typeof value === 'string'
        ? value
        : typeof value === 'number' || typeof value === 'boolean' ? String(value) : JSON.stringify(value);
    return boundedText(text, t);
}
function SourceFields({ source, formRendered, t }) {
    const record = asRecord(source);
    if (record === null)
        return null;
    const hidden = formRendered ? ['kind', 'form'] : ['kind'];
    const rows = Object.entries(record).filter(([key]) => !hidden.includes(key));
    if (rows.length === 0)
        return null;
    return (element("dl", { className: css.fields, "data-context-fields": true }, rows.map(([key, value]) => (element("div", { key: key, className: css.field },
        element("dt", { className: css.fieldKey }, key),
        element("dd", { className: css.fieldValue }, fieldValue(value, t)))))));
}
function UnknownBlocks({ blocks, t }) {
    return (element(Fragment, null, blocks.map((block, index) => (element(JsonBlock, { key: index, label: t('message.unknownBlock'), payload: block, truncatedLabel: total => t('json.truncated', { total }) })))));
}
function ModelFacingContent({ content, t }) {
    return (element(Fragment, null, contentRuns(content).map((run, index) => ('text' in run
        ? run.text !== '' && (element("pre", { key: index, className: css.text, "data-context-text": true }, boundedText(run.text, t)))
        : (element(JsonBlock, { key: index, label: t('message.unknownBlock'), payload: run.block, truncatedLabel: total => t('json.truncated', { total }) }))))));
}
export function OpaqueBody({ content, source, t }) {
    return (element(Fragment, null,
        element(ModelFacingContent, { content: content, t: t }),
        element(SourceFields, { source: source, formRendered: false, t: t })));
}
function instructionChanges(source) {
    const record = asRecord(source);
    const list = record === null ? undefined : record['changes'];
    if (!Array.isArray(list))
        return null;
    const changes = [];
    const seen = new Set();
    for (const entry of list) {
        const change = asRecord(entry);
        if (change === null)
            return null;
        const path = change['path'];
        if (typeof path !== 'string' || path === '')
            return null;
        const action = change['action'];
        if (action !== 'set' && action !== 'replace' && action !== 'remove')
            return null;
        const digest = change['digest'];
        if (seen.has(path))
            continue;
        seen.add(path);
        changes.push({ action, path, ...typeof digest === 'string' ? { digest } : {} });
    }
    return changes.length === 0 ? null : changes;
}
function instructionAction(action, baseline) {
    if (action === 'remove')
        return 'message.context.instructions.removed';
    if (baseline)
        return 'message.context.instructions.loaded';
    return action === 'set' ? 'message.context.instructions.added' : 'message.context.instructions.updated';
}
export function InstructionsBody({ content, source, t }) {
    const changes = instructionChanges(source);
    if (changes === null)
        return element(OpaqueBody, { content: content, source: source, t: t });
    const baseline = asRecord(source)?.['baseline'] === true;
    return (element(Fragment, null,
        element("ul", { className: css.files, "data-context-files": true }, changes.map(change => (element("li", { key: change.path, className: css.file, title: change.digest },
            element("span", { className: css.filePath }, change.path),
            element("span", { className: css.fileAction }, t(instructionAction(change.action, baseline))))))),
        element(ModelFacingContent, { content: content, t: t })));
}
function catalogEntries(source) {
    const record = asRecord(source);
    const list = record === null ? undefined : record['entries'];
    if (!Array.isArray(list))
        return null;
    const entries = [];
    for (const item of list) {
        const entry = asRecord(item);
        if (entry === null)
            return null;
        const name = entry['name'];
        const description = entry['description'];
        if (typeof name !== 'string' || name === '' || typeof description !== 'string')
            return null;
        entries.push({ name, description });
    }
    return entries;
}
export function CatalogBody({ content, source, t }) {
    const entries = catalogEntries(source);
    if (entries === null)
        return element(OpaqueBody, { content: content, source: source, t: t });
    const update = asRecord(source)?.['update'] === true;
    const shown = entries.slice(0, MAX_ENTRIES);
    const rest = unknownBlocks(content);
    return (element(Fragment, null,
        update && element("p", { className: css.catalogNotice, "data-context-catalog-update": true }, t('message.context.catalog.replaced')),
        element("ul", { className: css.entries, "data-context-entries": true }, shown.map((entry, index) => (element("li", { key: index, className: css.entry },
            element("code", { className: css.entryName }, entry.name),
            element("span", { className: css.entryDescription }, entry.description))))),
        shown.length < entries.length && (element("p", { className: css.catalogNotice, "data-context-entries-truncated": true }, t('message.context.catalog.more', { count: entries.length - shown.length }))),
        element(UnknownBlocks, { blocks: rest, t: t })));
}
function snapshotSections(source) {
    const record = asRecord(source);
    const list = record === null ? undefined : record['sections'];
    if (!Array.isArray(list))
        return null;
    const sections = [];
    for (const item of list) {
        const section = asRecord(item);
        if (section === null)
            return null;
        const name = section['name'];
        const text = section['text'];
        if (typeof name !== 'string' || name === '' || typeof text !== 'string')
            return null;
        sections.push({ name, text });
    }
    return sections.length === 0 ? null : sections;
}
export function SnapshotBody({ content, source, t }) {
    const sections = snapshotSections(source);
    if (sections === null)
        return element(OpaqueBody, { content: content, source: source, t: t });
    return (element(Fragment, null,
        element("p", { className: css.catalogNotice, "data-context-snapshot-supersedes": true }, t('message.context.snapshot.supersedes')),
        element("dl", { className: css.sections, "data-context-sections": true }, sections.map((section, index) => (element("div", { key: index, className: css.section },
            element("dt", { className: css.sectionName }, section.name),
            element("dd", { className: css.sectionText }, boundedText(section.text, t))))))));
}
export function SystemSectionsBody({ message, t }) {
    return (element(Fragment, null,
        message.reset && (element("p", { className: css.catalogNotice, "data-system-reset": true }, t('message.systemPromptReset'))),
        message.notices.map((notice, index) => (element("p", { key: index, className: css.catalogNotice, "data-system-notice": true }, boundedText(notice, t)))),
        element("dl", { className: css.sections, "data-system-sections": true }, message.changes.map(change => (element("div", { key: change.name, className: css.section, "data-system-section": change.change },
            element("dt", { className: css.sectionName }, t(`message.systemSection.${change.change}`, { name: change.name })),
            change.notices.map((notice, index) => (element("dd", { key: index, className: css.sectionNotice, "data-system-notice": true }, boundedText(notice, t)))),
            change.text !== '' && element("dd", { className: css.sectionText }, boundedText(change.text, t))))))));
}
export function NoticeBody({ content, t }) {
    return element(ModelFacingContent, { content: content, t: t });
}
export function RelayBody({ content, source, t }) {
    const sender = relaySender(source);
    if (sender === null)
        return element(OpaqueBody, { content: content, source: source, t: t });
    return (element(Fragment, null,
        element("p", { className: css.relaySender, "data-context-relay-sender": true }, t('message.context.relay.from', { session: sender })),
        element(ModelFacingContent, { content: content, t: t })));
}
function relaySender(source) {
    const sender = asRecord(source)?.['senderSessionId'];
    return typeof sender === 'string' && sender !== '' ? sender : null;
}
function recalledSessions(source) {
    const record = asRecord(source);
    const list = record === null ? undefined : record['references'];
    if (!Array.isArray(list))
        return null;
    const sessions = [];
    for (const item of list) {
        const reference = asRecord(item);
        if (reference === null)
            return null;
        const label = reference['label'];
        const retained = reference['retainedMessages'];
        const omitted = reference['omittedMessages'];
        const truncated = reference['truncated'];
        if (typeof label !== 'string' || label === ''
            || typeof retained !== 'number' || typeof omitted !== 'number'
            || typeof truncated !== 'boolean')
            return null;
        sessions.push({ label, retained, omitted, truncated });
    }
    return sessions.length === 0 ? null : sessions;
}
export function RecallBody({ content, source, t }) {
    const sessions = recalledSessions(source);
    if (sessions === null)
        return element(OpaqueBody, { content: content, source: source, t: t });
    return (element(Fragment, null,
        element("ul", { className: css.recalls, "data-context-recalls": true }, sessions.map((session, index) => (element("li", { key: index, className: css.recall },
            element("span", { className: css.recallLabel }, session.label),
            element("span", { className: css.recallCounts }, t('message.context.recall.counts', {
                retained: session.retained,
                omitted: session.omitted,
            })),
            session.truncated && (element("span", { className: css.recallCounts }, t('message.context.recall.truncated'))))))),
        element(ModelFacingContent, { content: content, t: t })));
}
function noticeSummary(source) {
    const summary = asRecord(source)?.['summary'];
    return typeof summary === 'string' && summary !== '' ? summary : null;
}
export function contextBody(form, props) {
    const opaque = { rendered: null, summary: null, body: element(OpaqueBody, { ...props }) };
    switch (form) {
        case 'instructions':
            return instructionChanges(props.source) === null
                ? opaque
                : { rendered: 'instructions', summary: null, body: element(InstructionsBody, { ...props }) };
        case 'catalog':
            return catalogEntries(props.source) === null
                ? opaque
                : { rendered: 'catalog', summary: null, body: element(CatalogBody, { ...props }) };
        case 'snapshot':
            return snapshotSections(props.source) === null
                ? opaque
                : { rendered: 'snapshot', summary: null, body: element(SnapshotBody, { ...props }) };
        case 'notice': {
            const summary = noticeSummary(props.source);
            return summary === null
                ? opaque
                : { rendered: 'notice', summary, body: element(NoticeBody, { ...props }) };
        }
        case 'relay':
            return relaySender(props.source) === null
                ? opaque
                : { rendered: 'relay', summary: null, body: element(RelayBody, { ...props }) };
        case 'recall':
            return recalledSessions(props.source) === null
                ? opaque
                : { rendered: 'recall', summary: null, body: element(RecallBody, { ...props }) };
        case null:
            return opaque;
        default: {
            const unreachable = form;
            throw new Error(`unreachable context form: ${String(unreachable)}`);
        }
    }
}
