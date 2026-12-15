import ts from 'typescript';
import {clientValueSource} from './client-values.mjs';
import {linkClientSource} from './client-modules.mjs';

export const slotCorePath='packages/client/ui-slots/src/client/index.ts';
export const assemblyPath='packages/client/ui-renderer/src/client/app.tsx';
export const registryPath='packages/client/ui-renderer/src/client/registry.ts';
export const scopedPath='packages/client/ui-renderer/src/client/scoped-slots.tsx';

export function rendererSlotSources(sources) {
  const compilerInput=path=>{
    const raw=sources.get(path);
    if(!raw)throw Error('missing renderer input '+path);
    const tree=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
    if(tree.parseDiagnostics.length)throw Error('invalid renderer source '+path);
    return tree;
  };
  const core=compilerInput(slotCorePath);
  const output=clientValueSource(core.text);
  const js=ts.createSourceFile('slots.js',output,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const links=Object.create(null);
  const expected=new Set(['./store.ts','./renderer.ts']);
  function check(node){
    if(ts.isImportDeclaration(node)||ts.isImportEqualsDeclaration(node)||
      ts.isCallExpression(node)&&(node.expression.kind===ts.SyntaxKind.ImportKeyword||node.expression.getText(js)==='require'))
      throw Error('unexpected SlotCore runtime import');
    if(ts.isExportDeclaration(node)&&node.moduleSpecifier){
      const spec=node.moduleSpecifier.text;
      if(node.exportClause||!expected.delete(spec))throw Error('unexpected SlotCore re-export');
      links[spec]=spec.replace(/\.ts$/,'.js');
    }
    ts.forEachChild(node,check);
  }
  check(js);
  if(expected.size)throw Error('SlotCore facade is incomplete');
  const app=compilerInput(assemblyPath);
  const build=app.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==='buildRenderApp');
  const returns=build?.body?.statements.at(-1);
  const call=returns&&ts.isReturnStatement(returns)&&ts.isArrowFunction(returns.expression)?returns.expression.body:undefined;
  if(!call||!ts.isCallExpression(call)||call.expression.getText(app)!=='ctx.slots.renderSlot'||
    !ts.isStringLiteral(call.arguments[0])||call.arguments[1]?.getText(app)!=='{}'||call.arguments.length!==2)
    throw Error('unsupported root assembly');
  const appJs=clientValueSource(app.text);
  const appModule=ts.createSourceFile('app.js',appJs,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  if(appModule.statements.length!==1||!ts.isFunctionDeclaration(appModule.statements[0]))throw Error('unexpected root assembly dependency');

  const registry=compilerInput(registryPath);
  const clazz=registry.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='SlotRegistry');
  const method=name=>clazz?.members.find(m=>ts.isMethodDeclaration(m)&&m.name.getText(registry)===name);
  const install=method('install'), render=method('renderSlot');
  const effect=install?.body?.statements[1]?.expression;
  if(install?.body?.statements.length!==2||!ts.isIfStatement(install.body.statements[0])||
    !effect||!ts.isCallExpression(effect)||effect.expression.getText(registry)!=='this.ctx.effect'||
    !ts.isArrowFunction(effect.arguments[0])||!render?.body)throw Error('unsupported renderer registry lifecycle');
  // The native application retains the cleanup that the Cordis effect owner retained upstream.
  const bridge=clientValueSource([
    'export class RootSlotRegistry {',
    '  constructor(core) { this._core = core; }',
    '  hostFace() { return this._core; }',
    '  install(renderer) {',install.body.statements[0].getText(registry),
    '    return ('+effect.arguments[0].getText(registry)+')();','  }',
    '  '+render.getText(registry),'}',
  ].join('\n'));
  const scoped=compilerInput(scopedPath);
  const outlet=scoped.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==='RootOutlet');
  const assemblyErrors=[];
  function visit(n){
    if(ts.isNewExpression(n)&&n.expression.getText(scoped)==='SlotAssemblyError'&&ts.isStringLiteral(n.arguments?.[0]))assemblyErrors.push(n.arguments[0].text);
    ts.forEachChild(n,visit);
  }
  if(outlet)visit(outlet);
  if(assemblyErrors.length!==1)throw Error('unsupported root assembly failure');
  const declaration=[
    '// Root render output is supplied by the installed presentation framework.',
    'export interface AssemblyDeps<Result> {',
    '  ctx: { slots: { renderSlot(key: '+JSON.stringify(call.arguments[0].text)+', owner: Record<string, never>): Result } };',
    '}',
    'export declare function buildRenderApp<Result>(deps: AssemblyDeps<Result>): () => Result;','',
  ].join('\n');
  return {bridge,declaration,core:linkClientSource('slots.js',output,links),app:appJs,
    contract:'// Generated from the application assembly and root outlet.\nexport const rootName = '+JSON.stringify(call.arguments[0].text)+';\nexport const absentRootMessage = '+JSON.stringify(assemblyErrors[0])+';\n'};
}
