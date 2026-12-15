import { SummaryPreview, SummaryTitle } from "./components.js";
import { TextPreview } from "./components.js";
import { TextTitle } from "./components.js";
import { TEXTPREVIEW_ID, textDefinition } from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/definition.js";
import { textFace } from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/face.js";
import { createReadPage } from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
import { createTextStore } from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/store.js";
import { en, ja, es, fr, de, ru, pt, zh } from "../ported/packages/client/ui-sidebar-documentpreview/src/client/locales.ts";
import { DocumentPreviewRegistry } from "../ported/packages/client/ui-sidebar-documentpreview/src/client/document/registry.ts";
import { documentTabInfoFactory } from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/document/contract.js";
import { apply as registerText } from "./text-plugin.js";
import { apply as registerMarkdown } from "./markdown-plugin.js";
import { apply as registerHtml } from "./html-plugin.js";
import { apply as registerImage } from "./image-plugin.js";
import { apply as registerPdf } from "./pdf-plugin.js";
import { apply as registerCode } from "./code-plugin.js";
import { apply as registerOffice } from "./office-plugin.js";
import { apply as registerExcel } from "./excel-plugin.js";
import { EXCEL_DEFAULTS, OFFICE_DEFAULTS } from "./preview-defaults.js";
/** This package's copy namespace. */
const NS = 'sidebarDocumentPreview';
/**
 * Required browser services: the tab registry, the slot registry, copy, and the
 * workspace Remote for bytes and paged text reads.
 */
export const inject = ['slots', 'locale', 'sidebarRightTabs', 'remote', 'remote.workspaceFiles', 'configForms', 'resources', 'fileDrag'];
/**
 * Client plugin body: register the type, its dictionaries, its body, and its chip title.
 * @param ctx - client root context carrying the registry, slots, copy, and file readers.
 * @param config - Host-synced Office and Excel limits, read once here; an absent value uses the schema defaults.
 */
export function apply(ctx, config) {
    const previews = new DocumentPreviewRegistry();
    const disposePreviews = ctx.reflect.provide('documentPreviews', previews);
    ctx.effect(() => disposePreviews);
    ctx.effect(() => ctx.sidebarRightTabs.register(textDefinition()), 'ui-sidebar-documentpreview: text type');
    ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'ui-sidebar-documentpreview: dictionaries');
    const store = createTextStore();
    const face = textFace(createReadPage(ctx.remote), (file, signal) => ctx.remote.workspaceFiles.readBytes(file.sessionId, file.path, {}, signal), ctx.resources);
    const source = { getSnapshot: previews.getSnapshot, subscribe: previews.subscribe };
    ctx.effect(() => ctx.slots.inject('sidebar.right.pane.tab', () => ctx.slots.register({
        name: 'sidebar.right.pane.tab', key: TEXTPREVIEW_ID, locale: NS, store,
        children: {
            'sidebar.right.tab.document': { kind: 'keyed', scope: 'session', inject: { hooks: { tabInfo: documentTabInfoFactory } } },
            'sidebar.right.tab.document.actions': { kind: 'list', scope: 'session' },
            'sidebar.right.tab.document.unpreviewable': { kind: 'list', scope: 'session' },
            'sidebar.right.tab.document.action': { kind: 'keyed', scope: 'session', inject: { hooks: { tabInfo: documentTabInfoFactory } } },
        },
        inject: (sessionId, actions) => ({
            ...face(sessionId, actions),
            hooks: { documentPreviews: source },
        }),
    }, TextPreview)), 'ui-sidebar-documentpreview: text body');
    ctx.effect(() => ctx.slots.inject('sidebar.right.pane.tab.title', () => ctx.slots.register({ name: 'sidebar.right.pane.tab.title', key: TEXTPREVIEW_ID }, TextTitle)), 'ui-sidebar-documentpreview: text title');
    registerText(ctx);
    registerMarkdown(ctx);
    registerHtml(ctx);
    registerImage(ctx);
    registerPdf(ctx);
    registerOffice(ctx, config.office.get() ?? OFFICE_DEFAULTS);
    registerExcel(ctx, config.excel.get() ?? EXCEL_DEFAULTS);
    registerCode(ctx);
    const summaryId = '@deepseek-ai/dsh-client-ui-sidebar-documentpreview/compaction';
    const t = ctx.locale.bind('documentMarkdown');
    ctx.effect(() => ctx.sidebarRightTabs.register({
        id: summaryId, kind: 'compaction-summary',
        priority: 'builtin', title: () => t('summary.title'),
    }), 'ui-sidebar-documentpreview: compaction summaries');
    ctx.effect(() => ctx.slots.inject('sidebar.right.pane.tab', () => ctx.slots.register({
        name: 'sidebar.right.pane.tab', key: summaryId, locale: 'documentMarkdown',
    }, SummaryPreview)), 'ui-sidebar-documentpreview: summary body');
    ctx.effect(() => ctx.slots.inject('sidebar.right.pane.tab.title', () => ctx.slots.register({
        name: 'sidebar.right.pane.tab.title', key: summaryId, locale: 'documentMarkdown',
    }, SummaryTitle)), 'ui-sidebar-documentpreview: summary title');
}
