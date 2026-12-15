import ts from 'typescript';
import {guestRequestGuards} from './browser-request-guards.mjs';
import {guestOwnerLifecycle} from './browser-owner.mjs';
import { browserModule } from './browser-declarations.mjs';

const prefix = 'apps/desktop/src/';
const compile = (path, sources) => ts.createSourceFile(path, sources.get(prefix + path).toString(), ts.ScriptTarget.Latest, true);

export function desktopBrowserContract(sources) {
  const tree = compile('browser-guests.ts', sources);
  const owner = tree.statements.find(n => ts.isClassDeclaration(n) && n.name?.text === 'DesktopBrowserGuests');
  const acquire = owner?.members.find(n => ts.isMethodDeclaration(n) && n.name.getText(tree) === 'acquire');
  const guard = acquire?.body?.statements[0];
  const last = guard && ts.isIfStatement(guard) && guard.expression;
  if (!last || !ts.isBinaryExpression(last) || last.operatorToken.kind !== ts.SyntaxKind.BarBarToken ||
      last.left.getText(tree) !== "typeof workspace !== 'string' || workspace.length === 0" ||
      !ts.isBinaryExpression(last.right) || last.right.left.getText(tree) !== 'workspace.length' ||
      last.right.operatorToken.kind !== ts.SyntaxKind.GreaterThanToken || !ts.isNumericLiteral(last.right.right))
    throw Error('unsupported guest workspace guard');
  const max = Number(last.right.right.text);
  if (!Number.isSafeInteger(max) || max <= 0) throw Error('invalid guest workspace limit');
  let partition;
  function visit(n) {
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.EqualsToken &&
        n.left.getText(tree) === 'partition' && ts.isTemplateExpression(n.right) &&
        n.right.templateSpans.length === 1 && n.right.templateSpans[0].expression.getText(tree) === 'randomUUID()' &&
        !n.right.templateSpans[0].literal.text) partition = n.right.head.text;
    ts.forEachChild(n, visit);
  }
  visit(acquire);
  if (!partition || !/^[a-z0-9-]+$/.test(partition)) throw Error('unsupported guest partition identifier');
  const ipc = compile('ipc.ts', sources);
  const channels = {};
  const keys = ['browserAcquire', 'browserRelease', 'browserOpenRequested'];
  function readChannels(node) {
    if (ts.isVariableDeclaration(node) && node.name.getText(ipc) === 'DESKTOP_IPC') {
      const obj = ts.isAsExpression(node.initializer) ? node.initializer.expression : node.initializer;
      if (!ts.isObjectLiteralExpression(obj)) throw Error('unsupported desktop IPC registry');
      for (const prop of obj.properties) {
        const key = prop.name?.getText(ipc);
        if (keys.includes(key) && ts.isPropertyAssignment(prop) && ts.isStringLiteral(prop.initializer)) channels[key] = prop.initializer.text;
      }
    }
    ts.forEachChild(node, readChannels);
  }
  readChannels(ipc);
  if (Object.keys(channels).length !== keys.length || new Set(Object.values(channels)).size !== keys.length)
    throw Error('missing or duplicate browser IPC channels');
  const method = name => owner.members.find(n => ts.isMethodDeclaration(n) && n.name.getText(tree) === name);
  const findSchemes = (name, expr) => {
    const matches = [];
    function walk(n) {
      if (ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) && n.expression.name.text === 'includes' &&
          n.arguments.length === 1 && n.arguments[0].getText(tree) === expr && ts.isArrayLiteralExpression(n.expression.expression)) {
        const values = n.expression.expression.elements.map(x => {
          if (!ts.isStringLiteral(x)) throw Error('dynamic guest policy entry');
          return x.text;
        });
        matches.push(values);
      }
      ts.forEachChild(n, walk);
    }
    const source = method(name);
    if (!source) throw Error('missing native guest policy ' + name);
    walk(source);
    return matches;
  };
  // Validate the predicates surrounding the schemes as well as the allowed values.
  // Scan tokens so comments, indentation and quote style do not affect comparison.
  function tokens(value) {
    const scan = ts.createScanner(ts.ScriptTarget.Latest, true, ts.LanguageVariant.Standard, value);
    const all = [];
    for (let kind = scan.scan(); kind !== ts.SyntaxKind.EndOfFileToken; kind = scan.scan()) {
      all.push([kind, kind === ts.SyntaxKind.StringLiteral ? scan.getTokenValue() : scan.getTokenText()]);
    }
    return JSON.stringify(all);
  }
  function requireBody(name, expected, selectedStatements) {
    const body = selectedStatements ? '{' + selectedStatements.map(s => s.getText(tree)).join('\n') + '}' : method(name)?.body?.getText(tree);
    if (!body || tokens(body) !== tokens(expected))
      throw Error('unsupported guest policy predicate: ' + name);
  }
  const [navigation] = findSchemes('allowedNavigation','url.protocol');
  const [network, passive] = findSchemes('configureSession','url.protocol');
  const [loopback] = findSchemes('isApplicationHost','url.hostname');
  const list = (name, values, permitted, stripColon) => {
    if (!values?.length || values.some(v => !permitted.includes(v))) throw Error('unsupported guest policy ' + name);
    const platform = ['NETWORK_SCHEMES', 'RESOURCE_SCHEMES'].includes(name) ? '#[cfg(any(windows, test))]\n' : '';
    return platform + 'pub const ' + name + ': &[&str] = &[' +
      values.map(v => JSON.stringify(stripColon ? v.slice(0,-1) : v)).join(', ') + '];\n';
  };
  const policy = list('NAVIGATION_SCHEMES',navigation,['http:','https:'],true) +
    list('NETWORK_SCHEMES',network,['http:','https:','ws:','wss:'],true) +
    list('RESOURCE_SCHEMES',passive,['about:','data:','blob:'],true) +
    list('LOOPBACK_HOSTS',loopback,['localhost','127.0.0.1','[::1]'],false);
  requireBody('allowedNavigation', `{
    if (!URL.canParse(value)) return false
    const url = new URL(value)
    return ${JSON.stringify(navigation)}.includes(url.protocol) && url.username === '' && url.password === ''
      && !this.isApplicationHost(url)
  }`);
  requireBody('isApplicationHost', `{
    const value = this.hostUrl()
    if (value === undefined) return false
    const host = new URL(value)
    return url.port === host.port && (url.hostname === host.hostname || ${JSON.stringify(loopback)}.includes(url.hostname))
  }`);
  const requests = guestRequestGuards(method('configureSession'));
  requireBody('configureSession', `{
    browserSession.setPermissionCheckHandler(() => false)
    browserSession.setDevicePermissionHandler(() => false)
    browserSession.webRequest.onBeforeRequest((details, callback) => {
      const url = new URL(details.url)
      const network = ${JSON.stringify(network)}.includes(url.protocol)
      callback({ cancel: network ? url.username !== '' || url.password !== '' || this.isApplicationHost(url)
        : !${JSON.stringify(passive)}.includes(url.protocol) })
    })
  }`, requests.rest);
  const openHandlers = [];
  function findOpenHandler(node) {
    if (ts.isCallExpression(node) && node.expression.getText(tree) === 'guest.setWindowOpenHandler') {
      openHandlers.push(node.arguments[0]);
    }
    ts.forEachChild(node, findOpenHandler);
  }
  const bind = method('bind');
  if (bind) findOpenHandler(bind);
  const expectedOpen = `({ url, postBody }) => {
    const lease = attachedLease === undefined ? undefined : this.leases.get(attachedLease)
    if (attachedLease !== undefined && lease?.guest === guest && lease.owner === owner && !owner.isDestroyed()
      && postBody === undefined && this.allowedNavigation(url)) {
      const request: DesktopBrowserOpenRequest = { lease: attachedLease, url: new URL(url).href }
      owner.send(DESKTOP_IPC.browserOpenRequested, request)
    }
    return { action: 'deny' }
  }`;
  if (openHandlers.length !== 1 || tokens(openHandlers[0].getText(tree)) !== tokens(expectedOpen))
    throw Error('unsupported guest window-open policy');
  return {
    rust: '// Generated from the desktop guest registry.\n' +
      'pub const MAX_WORKSPACE_UNITS: usize = ' + max + ';\n' +
      'pub const PARTITION_PREFIX: &str = ' + JSON.stringify(partition) + ';\n' + policy + requests.rust + guestOwnerLifecycle(bind,tree,tokens) +
      '#[cfg(windows)]\npub const OPEN_REQUESTED: &str = ' + JSON.stringify(channels.browserOpenRequested) + ';\n',
    ipc: 'export const DESKTOP_IPC = Object.freeze(' + JSON.stringify(channels, null, 2) + ');\n'
  };
}

// Keep the entire listener and callback implementation. Inject the Tauri transport
// into each bridge instance so disposing a renderer cannot detach another instance.
export function desktopBrowserBridge(sources) {
  const source = compile('preload-browser.ts', sources);
  const js = browserModule(source, { target: 'browser-bridge.js', imports: {
    electron: './browser-transport.js', './ipc.ts': './browser-ipc.js'
  } });
  const ast = ts.createSourceFile('bridge.js', js, ts.ScriptTarget.Latest, true, ts.ScriptKind.JS);
  const transport = ast.statements.find(n => ts.isImportDeclaration(n) && n.moduleSpecifier.text === './browser-transport.js');
  const names = transport?.importClause?.namedBindings;
  const factory = ast.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === 'createDesktopBrowserBridge');
  if (ast.statements.length !== 3 || !names || !ts.isNamedImports(names) || names.elements.length !== 1 ||
      names.elements[0].name.text !== 'ipcRenderer' || names.elements[0].propertyName || !factory || factory.parameters.length)
    throw Error('unsupported browser preload factory');
  const insertion = factory.parameters.pos;
  return js.slice(0, transport.getFullStart()) + js.slice(transport.end, insertion) + 'ipcRenderer' + js.slice(insertion);
}


export function externalWindowPolicy(sources) {
  const tree = compile('main.ts', sources);
  const create = tree.statements.find(s => ts.isFunctionDeclaration(s) && s.name?.text === 'createWindow');
  const calls = create?.body?.statements.filter(s => ts.isExpressionStatement(s) && ts.isCallExpression(s.expression) &&
    s.expression.expression.getText(tree) === 'window.webContents.setWindowOpenHandler');
  const handler = calls?.length === 1 && calls[0].expression.arguments[0];
  const statements = handler && ts.isArrowFunction(handler) && ts.isBlock(handler.body) && handler.body.statements;
  const guard = statements?.[0], refusal = statements?.[1];
  const check = guard && ts.isIfStatement(guard) && guard.expression;
  if (statements?.length !== 2 || !check || !ts.isCallExpression(check) || !ts.isPropertyAccessExpression(check.expression) ||
      check.expression.name.text !== 'includes' || !ts.isArrayLiteralExpression(check.expression.expression) ||
      check.arguments.length !== 1 || check.arguments[0].getText(tree) !== 'new URL(url).protocol' ||
      guard.elseStatement || guard.thenStatement.getText(tree) !== 'void shell.openExternal(url)' ||
      !ts.isReturnStatement(refusal) || refusal.expression?.getText(tree) !== "{ action: 'deny' }") {
    throw Error('unsupported external window policy');
  }
  const schemes = check.expression.expression.elements.map(node => {
    if (!ts.isStringLiteral(node) || !['http:', 'https:'].includes(node.text)) throw Error('unexpected external scheme');
    return JSON.stringify(node.text.slice(0,-1));
  });
  const handlerCalls = create.body.statements.filter(s => ts.isExpressionStatement(s) &&
    ts.isCallExpression(s.expression) && s.expression.expression.getText(tree) === 'window.webContents.on' &&
    s.expression.arguments[0]?.text === 'will-navigate');
  const listen = handlerCalls.length === 1 && handlerCalls[0].expression.arguments[1];
  const body = listen && ts.isArrowFunction(listen) && ts.isBlock(listen.body) && listen.body.statements;
  const block = body?.[2];
  const branch = block && ts.isIfStatement(block) && !block.elseStatement && block.thenStatement;
  const routes = branch && ts.isBlock(branch) && branch.statements;
  const web = routes?.[1];
  const test = web && ts.isIfStatement(web) && !web.elseStatement && web.expression;
  const flat = n => n?.getText(tree).replace(/\s+/g, ' ');
  if (body?.length !== 3 || flat(body[0]) !== 'const destination = new URL(url)' ||
      flat(body[1]) !== 'const current = new URL(window.webContents.getURL())' ||
      flat(block.expression) !== "destination.protocol !== \`${SCHEME}:\` && !(destination.protocol === 'http:' && destination.origin === current.origin)" ||
      routes?.length !== 2 || flat(routes[0]) !== 'event.preventDefault()' ||
      !test || !ts.isCallExpression(test) || !ts.isPropertyAccessExpression(test.expression) ||
      test.expression.name.text !== 'includes' || !ts.isArrayLiteralExpression(test.expression.expression) ||
      test.arguments.length !== 1 || flat(test.arguments[0]) !== 'destination.protocol' ||
      flat(web.thenStatement) !== 'void shell.openExternal(url)') throw Error('unsupported shell navigation policy');
  const navigationSchemes = test.expression.expression.elements.map(value => {
    if (!ts.isStringLiteral(value) || !['http:', 'https:'].includes(value.text)) throw Error('unexpected navigation scheme');
    return JSON.stringify(value.text.slice(0, -1));
  });
  return '// Generated from the desktop window-open handler.\npub const EXTERNAL_SCHEMES: &[&str] = &[' + schemes.join(', ') + '];\n' +
    'pub const EXTERNAL_NAVIGATION_SCHEMES: &[&str] = &[' + navigationSchemes.join(', ') + '];\n';
}
