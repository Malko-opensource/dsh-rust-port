import ts from 'typescript';
import {parse} from 'svelte/compiler';
import {posix} from 'node:path';

const declared=n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
const types=n=>ts.isTypeAliasDeclaration(n)||ts.isInterfaceDeclaration(n);

// The public control index exports a Svelte default under its original name.
// Give direct imports the same live component and the props actually accepted
// by its generated Svelte module, including forwarded DOM attributes.
export function controlTypeModule(path,source,target,component,publicOwners){
  const name=posix.basename(path,'.tsx');
  if(publicOwners.get(name)!==path)return;
  const sourceTree=ts.createSourceFile(path,source.toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const api=sourceTree.statements.filter(n=>declared(n)||ts.isExportDeclaration(n)||ts.isExportAssignment(n));
  const values=api.filter(n=>!types(n));
  if(values.length!==1||!ts.isFunctionDeclaration(values[0])||values[0].name?.text!==name||
     values[0].typeParameters?.length||values[0].parameters.length!==1)return;
  const param=values[0].parameters[0].type;
  if(!param||!ts.isTypeReferenceNode(param)||!ts.isIdentifier(param.typeName)||param.typeArguments?.length)return;
  const content=component.toString(),ast=parse(content,{modern:true});
  if(!ast.module)return;
  const raw=content.slice(ast.module.content.start,ast.module.content.end);
  const module=ts.createSourceFile(name+'.ts',raw,ts.ScriptTarget.Latest,true);
  if(module.parseDiagnostics.length||!module.statements.every(types))return;
  const names=module.statements.filter(declared).map(s=>s.name.text).sort();
  const expected=api.filter(types).map(s=>s.name.text).sort();
  if(!names.includes(param.typeName.text)||JSON.stringify(expected)!==JSON.stringify(names))return;
  const base='app/src/client-controls/'+path.replace(/\.tsx$/,''),js=base+'.js',dts=base+'.d.ts',componentTypes=target+'.d.ts';
  let spec=posix.relative(posix.dirname(js),target);if(!spec.startsWith('.'))spec='./'+spec;
  const facade='export {default as '+name+'} from '+JSON.stringify(spec)+';\n';
  const declaration=raw.trim()+'\ndeclare const component: import("svelte").Component<'+param.typeName.text+'>;\nexport default component;\n';
  return {path,name,component:target,componentTypes,target:js,declarationTarget:dts,
    files:new Map([[js,facade],[dts,facade+'export type { '+names.join(', ')+' } from '+JSON.stringify(spec)+';\n'],[componentTypes,declaration]])};
}
