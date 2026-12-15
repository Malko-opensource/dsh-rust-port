import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const rendererDiagnosticSources = ['apps/desktop/src/main.ts', 'apps/desktop/src/ipc.ts',
  'apps/desktop/src/preload-app.ts', 'apps/web/src/main.ts', 'apps/desktop/src/web-document.ts'];
export function rendererDiagnosticFiles(sources) {
  const [main, ipc, preload, web, localDocument] = rendererDiagnosticSources.map(name => {
    const file = ts.createSourceFile(name, sources.get(name).toString(), ts.ScriptTarget.Latest, true);
    if (file.parseDiagnostics.length) throw Error('Invalid renderer diagnostic input ' + name);
    return file;
  });
  function one(file, match) {
    const hits = [];
    const visit = n => { if (match(n)) hits.push(n); ts.forEachChild(n, visit); };
    visit(file);
    if (hits.length !== 1) throw Error('Missing or ambiguous renderer diagnostic declaration in ' + file.fileName);
    return hits[0];
  }
  function requireText(node, expected) {
    if (!node.getText().replace(/\s+/g, '').includes(expected.replace(/\s+/g, '')))
      throw Error('Unreviewed renderer diagnostic source: ' + expected);
  }
  const handler = event => one(main, n => ts.isCallExpression(n) && n.expression.getText() === 'window.webContents.on'
    && n.arguments[0]?.text === event).arguments[1];
  const consoleEvent = handler('console-message'), load = handler('did-fail-load'), gone = handler('render-process-gone');
  requireText(consoleEvent, "if (details.level !== 'error') return");
  requireText(load, "if (isMainFrame && code !== -3 && !quitting && !window.isDestroyed())");
  requireText(gone, "if (!quitting && !window.isDestroyed() && details.reason !== 'clean-exit')");
  const preloadError = handler('preload-error');
  requireText(preloadError, "if (!quitting && !window.isDestroyed()) reportFatal(error, 'renderer')");
  requireText(load, "), 'renderer')"); requireText(gone, "), 'renderer')");
  const boot = one(main, n => ts.isCallExpression(n) && n.expression.getText() === 'ipcMain.handle'
    && n.arguments[0]?.getText() === 'DESKTOP_IPC.bootFailed').arguments[1];
  requireText(boot, "assertDesktopSender(event, ['app'])");
  requireText(boot, "event.sender !== mainWindow?.webContents || event.senderFrame !== event.sender.mainFrame");
  requireText(boot, "typeof message !== 'string'");
  requireText(boot, "reportFatal(new Error(message), 'web-boot')");
  const operation = one(ipc, n => ts.isPropertyAssignment(n) && n.name.getText() === 'bootFailed').initializer.text;
  const api = one(preload, n => ts.isCallExpression(n) && n.expression.getText() === 'contextBridge.exposeInMainWorld'
    && n.arguments[0]?.text === 'dshDesktopBoot');
  requireText(api, 'ipcRenderer.invoke(DESKTOP_IPC.bootFailed, message)');
  const readyHandler = one(main, n => ts.isCallExpression(n) && n.expression.getText() === 'ipcMain.handle'
    && n.arguments[0]?.getText() === 'DESKTOP_IPC.boot').arguments[1];
  requireText(readyHandler, "assertDesktopSender(event, ['app'])");
  requireText(readyHandler, "await startup");
  requireText(readyHandler, "if (backend.host === undefined || hostUrl === undefined) throw new Error('Desktop Host is unavailable')");
  requireText(readyHandler, "return { injections, streamBaseUrl: new URL(hostUrl).origin }");
  requireText(api, 'ready: () => ipcRenderer.invoke(DESKTOP_IPC.boot)');
  const readyChannel = one(ipc, n => ts.isPropertyAssignment(n) && n.name.getText() === 'boot').initializer.text;
  if (readyChannel !== 'dsh-desktop:boot') throw Error('Unknown boot IPC');
  const gateMarkup = one(localDocument, n => ts.isVariableDeclaration(n) && n.name.getText() === 'BOOT').initializer.text;
  const gate = /^<script>globalThis\.(\w+) = Promise\.withResolvers\(\)<\/script>$/.exec(gateMarkup);
  if (!gate) throw Error('Unreviewed application document boot gate');
  const failure = one(web, n => ts.isVariableDeclaration(n) && n.name.getText() === 'reportFailure').initializer.body;
  requireText(failure, "void desktop.failed(reason instanceof Error ? reason.message : String(reason)).catch(console.error)");
  function rustTemplate(event, parameters, names) {
    const template = one(event, ts.isTemplateExpression);
    if (template.templateSpans.map(span => span.expression.getText()).join('|') !== names.join('|'))
      throw Error('Unreviewed renderer diagnostic interpolation');
    const escaped = text => text.replaceAll('{', '{{').replaceAll('}', '}}');
    return rustString(escaped(template.head.text) + template.templateSpans.map((part, i) =>
      '{' + parameters[i] + '}' + escaped(part.literal.text)).join(''));
  }
  const error = one(boot, n => ts.isStringLiteral(n) && n.text.includes('non-primary frame')).text;
  const types = one(boot, n => ts.isStringLiteral(n) && n.text.includes('must be text')).text;
  const rs = [
    'pub(super) const FOREIGN_FRAME: &str = ' + rustString(error) + ';',
    'pub(super) const NON_TEXT: &str = ' + rustString(types) + ';',
    'pub(super) fn console_line(source: &str, line: u64, message: &str) -> String { format!(' +
      rustTemplate(consoleEvent, ['source','line','message'], ['details.sourceId','String(details.lineNumber)','details.message']) + ') }',
    'pub(super) fn load_error(url: &str, code: i32, description: &str) -> String { format!(' +
      rustTemplate(load, ['url','code','description'], ['url','String(code)','description']) + ') }',
    'pub(super) fn process_error(reason: &str) -> String { format!(' +
      rustTemplate(gone, ['reason'], ['details.reason']) + ') }',
  ].join('\n') + '\n';
  // The credential stays in the top-level initialization closure. Even a direct Tauri
  // invocation from a different webview cannot claim this instance as its sender.
  if (operation !== 'dsh-desktop:boot-failed') throw Error('Unknown boot failure IPC');
  const bridge = '(function (token, origin, initialize) {\n' +
    '  if (window !== window.top || location.origin !== origin) return;\n' +
    // Older WebView2 releases can express the same one-shot promise without the static method.
    '  let resolve, reject;\n' +
    '  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });\n' +
    '  window[' + JSON.stringify(gate[1]) + '] = {promise, resolve, reject};\n' +
    '  const documentId = Array.from(crypto.getRandomValues(new Uint8Array(16)), x => x.toString(16).padStart(2, "0")).join("");\n' +
    '  Object.defineProperty(window, "__DSH_BOOT_DOCUMENT_ID__", {value: documentId});\n' +
    '  const invoke = window.__TAURI_INTERNALS__.invoke.bind(window.__TAURI_INTERNALS__);\n' +
    '  const report = (message, preload) => invoke("shell_boot_failed", {token, documentId, message, preload});\n' +
    '  Object.defineProperty(window, "dshDesktopBoot", {value: Object.freeze({\n' +
    '    ready: () => invoke("shell_boot_ready", {token, documentId}),\n' +
    '    failed: message => report(message, false),\n' +
    '  })});\n' +
    '  try { initialize(); } catch (error) {\n' +
    '    void report(error instanceof Error ? error.message : String(error), true).catch(console.error);\n' +
    '  }\n})\n';
  const reporter = ts.transpileModule('export function reportDesktopBootFailure(desktop, reason) ' + failure.getText(), {
    compilerOptions:{target:ts.ScriptTarget.ES2022, module:ts.ModuleKind.ESNext},
  }).outputText;
  return new Map([['desktop/src/renderer_diagnostics_contract.rs',rs],['desktop/src/renderer_boot.js',bridge],
    ['app/src/renderer-diagnostics.js',reporter]]);
}
