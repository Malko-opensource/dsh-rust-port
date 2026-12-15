import ts from 'typescript';

const prefix = 'packages/client/ui-dockkit/src/client/';
export const dockIndex = prefix + 'index.ts';

// The upstream package has separate engine and React surface exports. Preserve
// each named value (including aliases) and reject a new, unclassified dependency.
export function dockEngineExports(sources) {
  const source = ts.createSourceFile(dockIndex, sources.get(dockIndex).toString(), ts.ScriptTarget.Latest, true);
  const lines = [];
  for (const node of source.statements) {
    if (!ts.isExportDeclaration(node)) {
      if (ts.isFunctionDeclaration(node) && node.name?.text === 'apply' && node.body?.statements.length === 0) continue;
      throw Error('Unsupported docking package initialization');
    }
    if (node.isTypeOnly) continue;
    const spec = node.moduleSpecifier?.text;
    if (['./components/DockSurface.tsx','./components/FloatLayer.tsx'].includes(spec)) continue;
    if (!/^\.\/engine\/[a-z]+\.ts$/.test(spec) || !node.exportClause || !ts.isNamedExports(node.exportClause))
      throw Error('Unsupported docking export');
    const names = node.exportClause.elements.filter(e => !e.isTypeOnly).map(e => e.getText(source));
    if (names.length) lines.push('export { '+names.join(', ')+' } from '+JSON.stringify(spec.replace(/\.ts$/,'.js'))+';');
  }
  if (!lines.length) throw Error('Missing docking engine');
  return lines.join('\n')+'\n';
}

// A Svelte consumer calls this reader inside $derived. Keep the source's
// layout/member checks and copied fields, replacing only React's memo boundary.
export const infoPath = 'packages/client/ui-sidebar-right/src/client/tab-info.ts';
export function sidebarTabInfo(sources) {
  const source = ts.createSourceFile(infoPath, sources.get(infoPath).toString(), ts.ScriptTarget.Latest, true);
  const value = source.statements.find(n => ts.isVariableStatement(n) &&
    n.declarationList.declarations[0].name.getText(source) === 'tabInfoFactory')?.declarationList.declarations[0].initializer;
  const result = value?.body?.statements?.at(-1)?.expression;
  const memo = result?.body?.statements?.at(-1)?.expression;
  if (!value || !ts.isArrowFunction(value) || !result || !ts.isFunctionExpression(result) ||
    !memo || !ts.isCallExpression(memo) || memo.expression.getText(source) !== 'useMemo' ||
    memo.arguments.length !== 2 || !ts.isArrowFunction(memo.arguments[0]) || memo.arguments[0].parameters.length)
    throw Error('Unsupported sidebar tab info reader');
  const start = value.getStart(source);
  const declaration = value.getText(source);
  const replacement = '('+memo.arguments[0].getText(source)+')()';
  const rewritten = declaration.slice(0,memo.getStart(source)-start)+replacement+declaration.slice(memo.end-start);
  return ts.transpileModule('import {findTabPane} from "./client-modules/packages/client/ui-dockkit/src/client/index.js";\n'+
    'export const tabInfoFactory = '+rewritten+';', {compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
}

export const browserBodyPath = 'packages/client/ui-sidebar-browser/src/client/view/BrowserBody.tsx';
export function sidebarPopupDestination(sources) {
  const source = ts.createSourceFile(browserBodyPath,sources.get(browserBodyPath).toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const destinations = [];
  function inspect(node) {
    if (ts.isCallExpression(node) && node.expression.getText(source)==='mount' && ts.isObjectLiteralExpression(node.arguments[0])) {
      for (const prop of node.arguments[0].properties) {
        if (ts.isPropertyAssignment(prop) && prop.name.getText(source)==='openTab') destinations.push(prop.initializer);
      }
    }
    ts.forEachChild(node,inspect);
  }
  inspect(source);
  const cb=destinations[0];
  if (destinations.length!==1 || !ts.isArrowFunction(cb) || cb.parameters.length!==1 ||
      cb.body.statements?.length!==1 || cb.body.statements[0].expression?.expression?.getText(source)!=='tab.actions.openTab')
    throw Error('Unsupported sidebar popup destination');
  const raw='export function browserOpenDestination(tab) { return '+cb.getText(source)+'; }';
  return ts.transpileModule(raw,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
}
