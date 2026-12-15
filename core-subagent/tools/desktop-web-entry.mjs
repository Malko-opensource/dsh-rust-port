import ts from 'typescript';

// This is the source operation replaced by the two transport implementations.
// Compare TS tokens so changes to a hook, assignment, ordering or error path
// require a reviewed transport change, while comments and formatting can vary.
const reviewedReady = `void desktop.ready().then(async ({ injections, streamBaseUrl }) => {
      const transport = globalThis as { __DSH_TRANSPORT__?: { ownsHost: boolean; streamBaseUrl: string } }
      transport.__DSH_TRANSPORT__ = { ownsHost: true, streamBaseUrl }
      await applyIndexInjections(injections, src => new Promise<void>((resolve, reject) => {
        const script = document.createElement('script')
        script.src = src
        script.onload = () => { resolve() }
        script.onerror = () => { reject(new Error(\`desktop web: failed to load \${src}\`)) }
        document.head.append(script)
      }))
      gate.resolve()
    }).catch((error: unknown) => { gate.reject(error) })`;

function sourceTokens(code) {
  const file = ts.createSourceFile('ready.ts', code, ts.ScriptTarget.Latest, true);
  if (file.parseDiagnostics.length) throw Error('Invalid desktop injection protocol');
  const result = [];
  function visit(node) {
    const children = node.getChildren(file);
    if (children.length) children.forEach(visit);
    else result.push([node.kind, node.getText(file)]);
  }
  visit(file);
  return JSON.stringify(result);
}

export const desktopWebEntrySource = 'apps/web/src/main.ts';
export function desktopWebEntry(raw) {
  const source = ts.createSourceFile(desktopWebEntrySource,raw.toString(),ts.ScriptTarget.Latest,true);
  let code = source.text;
  function replace(before,after) {
    if (code.split(before).length !== 2) throw Error('Unreviewed Web desktop entry near '+before.slice(0,60));
    code = code.replace(before,() => after);
  }
  replace("'@deepseek-ai/dsh-client-ui-theme/brand-font.css'", "'./ported/packages/client/ui-theme/src/styles/brand-font.css'");
  replace("'@deepseek-ai/dsh-client-web'", "'./primary-web-entry.js'\nimport {createReadyScope, startDesktopReady} from './desktop-ready.js'\nimport {reportDesktopBootFailure} from './renderer-diagnostics.js'");
  const report = source.statements.find(node => ts.isVariableStatement(node) &&
    node.declarationList.declarations.some(decl => decl.name.getText(source) === 'reportFailure'));
  if (!report?.getText().includes('desktop.failed(reason instanceof Error ? reason.message : String(reason)).catch(console.error)')) throw Error('Unreviewed desktop failure receiver');
  replace(report.getText(), `const reportFailure = reason => { if (!retired) reportDesktopBootFailure(desktop,reason) }
const scope = createReadyScope()
let entry, retired = false
async function retire() {
  if (retired) return
  retired = true
  window.removeEventListener('pagehide', onHide)
  scope.abort()
  try {
    await entry?.dispose?.()
  } finally {
    scope.dispose()
  }
}
function onHide(event) {
  if (!event.persisted) void retire().catch(console.error)
}
window.addEventListener('pagehide',onHide)
if (import.meta.hot) import.meta.hot.dispose(retire)`);
  replace('const entry = new AppWebEntry(el)','entry = new AppWebEntry(el)');
  const start = code.indexOf('    void desktop.ready().then(');
  const end = code.indexOf('\n  }\n  void entry.run',start);
  const ready = code.slice(start,end);
  if (start < 0 || end < 0 || sourceTokens(ready) !== sourceTokens(reviewedReady))
    throw Error('Unreviewed desktop injection protocol');
  replace(ready,'    void startDesktopReady(desktop,gate,applyIndexInjections,scope)');
  replace('void entry.run(desktop === undefined ? undefined : reportFailure)',
    'void Promise.resolve(entry.run(desktop === undefined ? undefined : reportFailure)).catch(reason => { if (!retired) reportFailure(reason) })');
  return ts.transpileModule(code,{fileName:desktopWebEntrySource,compilerOptions:{
    module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,
  }}).outputText;
}

export const desktopWebViteSource = 'apps/web/vite.config.ts';
export function desktopBrandFontLicense(raw) {
  const source = ts.createSourceFile(desktopWebViteSource,raw.toString(),ts.ScriptTarget.Latest,true);
  const fn = source.statements.find(n=>ts.isFunctionDeclaration(n) && n.name?.text==='brandFontLicense');
  const read = "src('../../packages/client/ui-theme/src/styles/Montserrat-OFL.txt')";
  if (!fn?.getText(source).includes(read)) throw Error('Unreviewed brand font license source');
  const body = fn.getText(source).replace(read,"new URL('./src/ported/packages/client/ui-theme/src/styles/Montserrat-OFL.txt',import.meta.url)");
  return ts.transpileModule("import {readFile} from 'node:fs/promises'\nexport "+body,{
    compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext},
  }).outputText;
}

export const desktopInjectionSources = ['packages/client/web/src/apply-injections.ts','packages/host/webserver/src/injections.ts'];
export function desktopInjectionClientFiles(sources) {
  const [client,host] = desktopInjectionSources;
  const raw = sources.get(client).toString(), hostRaw = sources.get(host).toString();
  const source = ts.createSourceFile(client,raw,ts.ScriptTarget.Latest,true);
  const schema = ts.createSourceFile(host,hostRaw,ts.ScriptTarget.Latest,true);
  const dependency = source.statements.filter(node => ts.isImportDeclaration(node) && node.moduleSpecifier.text === '@deepseek-ai/dsh-host-webserver');
  const names = ['IndexInjectionPlacement','IndexInjection'];
  const aliases = schema.statements.filter(node => ts.isTypeAliasDeclaration(node) && names.includes(node.name.text));
  if(source.parseDiagnostics.length || schema.parseDiagnostics.length || aliases.length !== names.length ||
    dependency.length !== 1 || !dependency[0].importClause.isTypeOnly ||
    dependency[0].importClause.namedBindings.elements.map(n=>n.name.text).join() !== 'IndexInjection')
    throw Error('Unreviewed structured injection type dependency');
  const opts = {target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext};
  const typePath = '../../../host/webserver/src/index-injection-types.js';
  const linked = raw.replace(dependency[0].moduleSpecifier.getText(source),JSON.stringify(typePath));
  const declaration = (path,text) => {
    const result=ts.transpileDeclaration(text,{fileName:path,reportDiagnostics:true,compilerOptions:opts});
    if(result.diagnostics?.length) throw Error('Cannot emit injection declaration: '+path);
    return result.outputText;
  };
  const stem = 'app/src/client-modules/'+client.slice(0,-3);
  return new Map([
    [stem+'.js',ts.transpileModule(raw,{fileName:client,compilerOptions:{...opts,removeComments:true}}).outputText],
    [stem+'.d.ts',declaration(client,linked)],
    ['app/src/client-modules/packages/host/webserver/src/index-injection-types.d.ts',
      declaration(host,aliases.map(node=>node.getText(schema)).join('\n'))],
  ]);
}
