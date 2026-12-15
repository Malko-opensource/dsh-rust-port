import ts from 'typescript';

export const welcomeFlowSources = ['apps/desktop/src/main.ts', 'apps/desktop/src/preload-app.ts'];
function only(root, predicate) {
  const matches = [];
  function visit(node) {
    if (predicate(node)) matches.push(node);
    ts.forEachChild(node, visit);
  }
  visit(root);
  if (matches.length !== 1) throw Error('Ambiguous or missing welcome operation in '+root.getSourceFile().fileName);
  return matches[0];
}
const call = (root, method, argument) => only(root, n => ts.isCallExpression(n)
  && n.expression.getText() === method && n.arguments[0]?.getText() === argument);
const name = (root, id) => only(root, n => ts.isVariableDeclaration(n) && n.name.getText() === id).initializer;
const shape = (node, snippets) => {
  const source = node.getText().replace(/\s+/g, ' ');
  let offset = 0;
  for (const snippet of snippets) {
    const pos = source.indexOf(snippet, offset);
    if (pos === -1) throw Error('Unsupported welcome selection: '+snippet);
    offset = pos + snippet.length;
  }
};
export function welcomeFlowFiles(inputs) {
  const [main, preload] = welcomeFlowSources.map(path => {
    const tree = ts.createSourceFile(path, inputs.get(path).toString(), ts.ScriptTarget.Latest, true);
    if (tree.parseDiagnostics.length) throw Error('Invalid welcome startup source '+path);
    return tree;
  });
  shape(name(main, 'openInitialWindow'), ['if (quitting || recovery.active) return','await readWelcomeState()',
    "if (isQuitting() || backend.state.phase !== 'ready') return",'nativeTheme.themeSource = state.themePreference',
    'resolveDesktopStartupLocale(state.localePreference, systemLanguages)', 'writeDesktopLocaleCache(',
    'if (!enteredWorkspace && needsWelcome({ loggedIn: state.loggedIn, hasApiKey: state.hasApiKey }))',
    'raiseAfterUpdate = false', 'await showWelcome()', 'else { await enterWorkspace()']);
  shape(name(main,'enterWorkspace'), ['await navigateMain(applicationUrl)','if (isQuitting() || recovery.active || window.isDestroyed()) return',
    'if (activate) window.show() else window.showInactive()', 'enteredWorkspace = true', 'welcomeWindow.close()',
    'window.webContents.send(DESKTOP_IPC.enterWorkspace)']);
  const readKey = call(main, 'ipcMain.handle', 'DESKTOP_IPC.onboardingApiKey');
  shape(readKey, ['assertProductSender(event)', 'return (await readWelcomeState()).hasApiKey']);
  const setSize = call(main,'ipcMain.on','DESKTOP_IPC.onboardingActive');
  shape(setSize, ["!fromProductDocument(event) || typeof active !== 'boolean') return",'window.setMinimumSize(active ?',
    'if (active)', 'window.getBounds()', 'if (width <','window.setSize(']);
  const minimum = only(setSize, n => ts.isCallExpression(n) && n.expression.getText() === 'window.setMinimumSize').arguments;
  const condition = only(setSize, n => ts.isIfStatement(n) && ts.isBinaryExpression(n.expression)
    && n.expression.left.getText() === 'width').expression;
  const resize = only(setSize, n => ts.isCallExpression(n) && n.expression.getText() === 'window.setSize');
  if (!ts.isConditionalExpression(minimum[0]) || minimum[0].condition.getText() !== 'active'
      || ![minimum[0].whenTrue,minimum[0].whenFalse,minimum[1]].every(ts.isNumericLiteral)
      || condition.operatorToken.kind !== ts.SyntaxKind.LessThanToken || condition.right.text !== minimum[0].whenTrue.text
      || resize.arguments[0].text !== condition.right.text || resize.arguments[1].getText() !== 'height') {
    throw Error('Unsupported onboarding window bounds');
  }
  const bridge = call(preload,'contextBridge.exposeInMainWorld',"'dshOnboarding'");
  const shapeOfBridge = bridge.arguments[1].properties.map(p => [p.name.getText(), p.initializer.body.getText()]);
  if (shapeOfBridge.length !== 2 || shapeOfBridge[0][0] !== 'hasApiKey' || shapeOfBridge[1][0] !== 'setActive'
      || shapeOfBridge[0][1] !== 'ipcRenderer.invoke(DESKTOP_IPC.onboardingApiKey) as Promise<boolean>'
      || shapeOfBridge[1][1] !== '{ ipcRenderer.send(DESKTOP_IPC.onboardingActive, active) }') throw Error('Unsupported onboarding bridge');
  const focus = call(preload, 'ipcRenderer.on', 'DESKTOP_IPC.enterWorkspace').arguments[1];
  if (!ts.isArrowFunction(focus) || focus.parameters.length || !ts.isBlock(focus.body)) throw Error('Unsupported workspace focus listener');
  const compilerOptions = {target:ts.ScriptTarget.ES2022,moduleDetection:ts.ModuleDetectionKind.Auto};
  const script = ts.transpileModule('('+focus.getText()+')()', {compilerOptions}).outputText;
  const bridgeJs = [
    '(function (token) {', '  if (window !== window.top || !["/", "/index.html"].includes(location.pathname)) return;',
    '  const invoke = window.__TAURI_INTERNALS__.invoke.bind(window.__TAURI_INTERNALS__);',
    '  const owner = {token, documentId: window.__DSH_BOOT_DOCUMENT_ID__ ?? ""};',
    '  let resize = Promise.resolve();',
    '  Object.defineProperty(window, "dshOnboarding", {value: Object.freeze({',
    '    hasApiKey: () => invoke("shell_onboarding_api_key", owner),',
    '    setActive: active => { resize = resize.then(() => invoke("shell_onboarding_active", {...owner, active})).catch(console.error); },',
    '  })});', '})', '',
  ].join('\n');
  return new Map([
    ['desktop/src/welcome_focus.js',script], ['desktop/src/onboarding_bridge.js',bridgeJs],
    ['desktop/src/welcome_geometry.rs','// Generated from the primary onboarding size handler.\n'
      +'pub(super) const ACTIVE: (f64, f64) = ('+minimum[0].whenTrue.text+'.0, '+minimum[1].text+'.0);\n'
      +'pub(super) const NORMAL: (f64, f64) = ('+minimum[0].whenFalse.text+'.0, '+minimum[1].text+'.0);\n'],
  ]);
}
