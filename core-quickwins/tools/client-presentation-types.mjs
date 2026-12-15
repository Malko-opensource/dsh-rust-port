import ts from 'typescript';
import {parse} from 'yaml';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join,posix} from 'node:path';
import {moduleSpecifier} from './client-modules.mjs';

export const presentationTypeTarget='app/src/presentation-types.d.ts';
const copied=['RefObject','MutableRefObject','RefCallback','Key','SetStateAction','Dispatch','DispatchWithoutAction'];
const names=new Set([...copied,'ReactNode','ComponentType']);
// Public props and hook results carry a component to its renderer. Type
// operations on React's call signature or static properties have no such ABI.
function carriedFunctionComponent(binding){
  const tree=binding.getSourceFile(),local=binding.name.text;
  let valid=true,used=false;
  function visit(node){
    if(node===binding||!valid)return;
    if(ts.isIdentifier(node)&&node.text===local){
      const ref=node.parent;
      if(!ts.isTypeReferenceNode(ref)||ref.typeName!==node||(ref.typeArguments?.length??0)>1){valid=false;return;}
      const slot=ref.parent;
      if(slot.type!==ref||!([ts.isFunctionDeclaration,ts.isFunctionTypeNode,ts.isMethodSignature,
        ts.isPropertySignature,ts.isParameter].some(check=>check(slot)))){valid=false;return;}
      used=true;
    }
    ts.forEachChild(node,visit);
  }
  visit(tree);return valid&&used;
}
const nativeDomKeys=new Map(['onContextMenu','onKeyDown','onKeyUp','onMouseDown','onMouseUp','onPointerDown',
  'onPointerUp','onClick','onFocus','onBlur','tabIndex'].map(key=>[key,key.toLowerCase()]));

// This is a property projection. A reference to all HTMLAttributes, a
// namespace, or an unconstrained mapped key would expose a different ABI.
function selectedHtmlAttributes(node,binding){
  if(!ts.isImportDeclaration(node)||!node.importClause.isTypeOnly&&!binding.isTypeOnly)return false;
  const tree=node.getSourceFile(),name=binding.name.text;
  function redefinesPick(n){
    if(ts.isIdentifier(n)&&n.text==='Pick'&&n.parent?.name===n&&!ts.isPropertySignature(n.parent))return true;
    return ts.forEachChild(n,redefinesPick);
  }
  if(redefinesPick(tree))return false;
  let used=false,valid=true;
  function visit(n){
    if(!valid||n===binding)return;
    if(ts.isIdentifier(n)&&n.text===name){
      const ref=n.parent,pick=ref?.parent;
      if(!ts.isTypeReferenceNode(ref)||ref.typeName!==n||ref.typeArguments?.length!==1||
          !ts.isTypeReferenceNode(pick)||!ts.isIdentifier(pick.typeName)||pick.typeName.text!=='Pick'||
          pick.typeArguments?.length!==2||pick.typeArguments[0]!==ref){valid=false;return;}
      const keys=pick.typeArguments[1],members=ts.isUnionTypeNode(keys)?keys.types:[keys];
      if(!members.every(member=>ts.isLiteralTypeNode(member)&&ts.isStringLiteral(member.literal)&&nativeDomKeys.has(member.literal.text))){valid=false;return;}
      used=true;
    }
    ts.forEachChild(n,visit);
  }
  visit(tree);return used&&valid;
}
const support=['VoidOrUndefinedOnly','DO_NOT_USE_OR_YOU_WILL_BE_FIRED_CALLBACK_REF_RETURN_VALUES','DO_NOT_USE_OR_YOU_WILL_BE_FIRED_EXPERIMENTAL_KEY_TYPES'];
export function presentationTypeImport(node){
  if(ts.isImportTypeNode(node))return !node.isTypeOf && !!node.qualifier && ts.isIdentifier(node.qualifier)&&names.has(node.qualifier.text);
  if(!ts.isImportDeclaration(node)&&!ts.isExportDeclaration(node))return false;
  if(ts.isImportDeclaration(node)&&(!node.importClause||node.importClause.name))return false;
  const list=ts.isImportDeclaration(node)?node.importClause.namedBindings:node.exportClause;
  return !!list && (ts.isNamedImports(list)||ts.isNamedExports(list))&&list.elements.length>0&&
    list.elements.every(e=>names.has((e.propertyName??e.name).text)||
      ts.isImportDeclaration(node)&&(node.importClause.isTypeOnly||e.isTypeOnly)&&
        ['FC','FunctionComponent'].includes((e.propertyName??e.name).text)&&carriedFunctionComponent(e)||
      (e.propertyName??e.name).text==='HTMLAttributes'&&selectedHtmlAttributes(node,e));
}
export function presentationTypes(root,lockText,npmPackages){
  const {importers,packages,snapshots}=parse(lockText),name='@types/react',dependency=importers['.']?.devDependencies?.[name];
  const actual=npmPackages['node_modules/'+name],version=dependency?.version;
  if(!actual?.integrity||actual.version!==version||packages[name+'@'+version]?.resolution.integrity!==actual.integrity)
    throw Error('Presentation source definitions differ from the compiler lock');
  const cssVersion=snapshots?.[name+'@'+version]?.dependencies?.csstype;
  const cssTypes=npmPackages['node_modules/csstype'];
  if(!cssTypes?.integrity||cssTypes.version!==cssVersion||packages['csstype@'+cssVersion]?.resolution.integrity!==cssTypes.integrity)
    throw Error('CSS property definitions differ from the source compiler');
  const source=readFileSync(join(root,'node_modules',name,'index.d.ts'),'utf8');
  const tree=ts.createSourceFile('index.d.ts',source,ts.ScriptTarget.Latest,true),ns=tree.statements.find(s=>ts.isModuleDeclaration(s)&&s.name.text==='React');
  if(!ns?.body||!ts.isModuleBlock(ns.body))throw Error('Missing presentation source namespace');
  const printer=ts.createPrinter({removeComments:true}),emit=s=>printer.printNode(ts.EmitHint.Unspecified,s,tree);
  const byName=new Map([...tree.statements,...ns.body.statements].map(s=>[s.name?.text,s]));
  const symbol=tree.statements.find(s=>ts.isVariableStatement(s)&&s.declarationList.declarations.some(d=>d.name.getText(tree)==='UNDEFINED_VOID_ONLY'));
  if(!symbol||[...copied,...support,'ReactNode','ComponentType'].some(n=>!byName.has(n)))throw Error('Incomplete source presentation public types');
  const nativeProps=readFileSync(join(root,'app/src/primitives/control-dom.js'),'utf8');
  if(!nativeProps.includes("else if(/^on[A-Z]/.test(key)) name=key.toLowerCase();")||
     !nativeProps.includes("else if(key==='tabIndex') name='tabindex';"))throw Error('DOM property mapping differs');
  const domProperties=['export interface HTMLAttributes<T extends EventTarget> {',...[...nativeDomKeys].map(([from,to])=>
    '    '+from+'?: NonNullable<import("svelte/elements").HTMLAttributes<T>["'+to+'"]> | undefined;'),'}'];
  const lines=[emit(symbol),...support.map(n=>emit(byName.get(n))),...copied.map(n=>'export '+emit(byName.get(n))),...domProperties,
    'export type ComponentType<P = {}> = (internals: Parameters<import("svelte").Component>[0], props: P) => ReturnType<import("svelte").Component>;',
    'export type FC<P = {}> = ComponentType<P>;',
    'export type FunctionComponent<P = {}> = ComponentType<P>;',
    'export type ReactNode = import("svelte").Snippet | string | number | bigint | boolean | null | undefined | Iterable<ReactNode> | PromiseLike<ReactNode>;',''];
  return {target:presentationTypeTarget,version,cssTypes:{version:cssVersion,integrity:cssTypes.integrity},integrity:actual.integrity,domPropsHash:createHash('sha256').update(nativeProps).digest('hex'),sourceHash:createHash('sha256').update(source).digest('hex'),declaration:lines.join('\n')};
}

export function checkPresentationTypeLink(row,original){
  const target=row.declarationTarget??row.target;
  let expected=posix.relative(posix.dirname(target),presentationTypeTarget.replace(/\.d\.ts$/,'.js'));
  if(!expected.startsWith('.'))expected='./'+expected;
  if(!Object.hasOwn(row.typeLinks??{},'react'))return false;
  if(row.typeLinks.react!==expected)throw Error('Unexpected presentation declaration target: '+row.path);
  const tree=ts.createSourceFile(target,original,ts.ScriptTarget.Latest,true);
  let found=false,valid=true;
  function visit(n){
    if(moduleSpecifier(n)?.text==='react'){found=true;if(!presentationTypeImport(n))valid=false;}
    if(ts.isModuleDeclaration(n)&&n.name.text==='react')valid=false;
    ts.forEachChild(n,visit);
  }
  visit(tree);
  if(!found||!valid)throw Error('Unverified Svelte presentation import: '+row.path);
  return true;
}
