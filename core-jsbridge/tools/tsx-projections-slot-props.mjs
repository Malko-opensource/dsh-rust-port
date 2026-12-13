import ts from 'typescript';
import {posix} from 'node:path';
import {slotCorePath} from './root-slots.mjs';

const named=(n,name)=>ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&n.typeName.text===name;
const str=n=>n&&ts.isLiteralTypeNode(n)&&ts.isStringLiteral(n.literal)?n.literal.text:undefined;
const exposed=n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
const print=ts.createPrinter({removeComments:true});
const text=(n,file)=>print.printNode(ts.EmitHint.Unspecified,n,file);
const relative=(from,to)=>{const p=posix.relative(posix.dirname(from),to);return p.startsWith('.')?p:'./'+p;};

const canonicalCache=new WeakMap();
function checkedCanonical(row){
  if(!row||row.target!=='app/src/client-modules/'+slotCorePath.replace(/\.ts$/,'.d.ts')||!row.declaration)return false;
  const value=row.declaration.toString(),prior=canonicalCache.get(row);
  if(prior?.value===value)return prior.valid;
  const file=ts.createSourceFile(row.target,value,ts.ScriptTarget.Latest,true);
  const node=name=>file.statements.find(s=>s.name?.text===name);
  const output={slotKey:'typeof key',ownerProps:'typeof owner',opts:'typeof opts',declaredInline:'boolean',moduleName:'string'};
  const signatures=[];
  function scan(n){
    if(ts.isCallSignatureDeclaration(n))signatures.push(n);
    ts.forEachChild(n,scan);
  }
  if(node('RenderSlotFn'))scan(node('RenderSlotFn'));
  const valid=!file.parseDiagnostics.length&&ts.isInterfaceDeclaration(node('SlotMap')??file)&&
    ts.isTypeAliasDeclaration(node('PropsRenderSlots')??file)&&signatures.length>0&&signatures.every(sig=>{
      const ret=sig.type;
      return sig.parameters.map(p=>p.name.text).join(',')==='key,owner,opts'&&ret&&ts.isTypeLiteralNode(ret)&&
        ret.members.length===Object.keys(output).length&&ret.members.every(m=>ts.isPropertySignature(m)&&!m.questionToken&&
        m.type&&output[m.name.text]===m.type.getText(file));
    });
  canonicalCache.set(row,{valid,value});return valid;
}

// MemoExoticComponent also has React-specific observable statics. Whole-file
// lowering needs an element consumer; a namespace, re-export or inspection of
// the original wrapper keeps its source module partial.
function memoConsumersUseElements(program,checker,scope,path,resolvePath,fn){
  const call=fn.parent,variable=call.parent;
  if(!ts.isCallExpression(call)||!ts.isVariableDeclaration(variable)||!ts.isIdentifier(variable.name))return false;
  const name=variable.name.text;
  for(const tree of program.getSourceFiles()){
    if(!tree.fileName.startsWith(scope)||tree.fileName===scope+path)continue;
    const from=tree.fileName.slice(scope.length),aliases=new Map();
    for(const st of tree.statements){
      if(!ts.isImportDeclaration(st)&&!ts.isExportDeclaration(st)||!st.moduleSpecifier||!ts.isStringLiteralLike(st.moduleSpecifier)||
        resolvePath(from,st.moduleSpecifier.text)!==path)continue;
      if(ts.isExportDeclaration(st)){
        if(!st.exportClause||!ts.isNamedExports(st.exportClause)||st.exportClause.elements.some(e=>(e.propertyName??e.name).text===name))return false;
        continue;
      }
      const names=st.importClause?.namedBindings;
      if(!names)continue;
      if(!ts.isNamedImports(names))return false;
      for(const e of names.elements)if((e.propertyName??e.name).text===name)aliases.set(checker.getSymbolAtLocation(e.name),e.name);
    }
    if(!aliases.size&&!tree.text.includes('import'))continue;
    let valid=true;
    function visit(n){
      if(!valid)return;
      if(ts.isCallExpression(n)&&n.expression.kind===ts.SyntaxKind.ImportKeyword&&n.arguments[0]&&ts.isStringLiteralLike(n.arguments[0])&&
          resolvePath(from,n.arguments[0].text)===path)valid=false;
      if(ts.isImportTypeNode(n)&&ts.isLiteralTypeNode(n.argument)&&ts.isStringLiteralLike(n.argument.literal)&&
          resolvePath(from,n.argument.literal.text)===path)valid=false;
      if(aliases.size&&ts.isExportSpecifier(n)&&!n.parent.parent.moduleSpecifier&&aliases.has(checker.getExportSpecifierLocalTargetSymbol(n)))valid=false;
      if(aliases.size&&ts.isIdentifier(n)&&aliases.has(checker.getSymbolAtLocation(n))&&
         aliases.get(checker.getSymbolAtLocation(n))!==n&&!ts.isImportSpecifier(n.parent)){
        const jsx=ts.isJsxOpeningElement(n.parent)||ts.isJsxSelfClosingElement(n.parent)||ts.isJsxClosingElement(n.parent);
        if(!jsx||n.parent.tagName!==n)valid=false;
      }
      ts.forEachChild(n,visit);
    }
    visit(tree);if(!valid)return false;
  }
  return true;
}

// Follow a checked Pick to the exact property and original slot registration.
// Its key is moved into the same open SlotMap as the ported renderer. We only
// publish the complete source member. A dropped inject/owner/context field
// could silently change a subsequent dispatch or conflict with another plugin.
export function pickedSlotProps({fn,path,program,checker,scope,sources,resolvePath,projectedSlotTypes,seats,reachable}){
  const canonical=projectedSlotTypes?.get(slotCorePath);
  if(!checkedCanonical(canonical))return;
  const param=fn.parameters[0],input=param?.type;
  if(!input||!named(input,'Pick')||input.typeArguments?.length!==2)return;
  const pick=checker.getSymbolAtLocation(input.typeName);
  if(!pick?.declarations?.every(d=>program.isSourceFileDefaultLibrary(d.getSourceFile())))return;
  const [from,property]=input.typeArguments;
  if(str(property)!=='renderSlot'||!ts.isTypeReferenceNode(from)||!ts.isIdentifier(from.typeName)||from.typeArguments?.length!==1)return;
  const attached=checker.getSymbolAtLocation(from.typeName);
  if(!(attached?.flags&ts.SymbolFlags.Alias))return;
  const decl=checker.getAliasedSymbol(attached).declarations;
  if(decl?.length!==1||decl[0].name?.text!=='PropsRenderSlots'||decl[0].getSourceFile().fileName!==scope+slotCorePath)return;
  const keys=ts.isUnionTypeNode(from.typeArguments[0])?from.typeArguments[0].types:[from.typeArguments[0]];
  const names=keys.map(str);
  if(names.some(k=>!k)||new Set(names).size!==names.length)return;
  const props=checker.getTypeAtLocation(param).getProperties();
  if(props.length!==1||props[0].name!=='renderSlot'||props[0].flags&ts.SymbolFlags.Optional)return;
  const source=program.getSourceFile(scope+slotCorePath),map=checker.getExportsOfModule(checker.getSymbolAtLocation(source))
    .find(s=>s.name==='SlotMap');
  if(!map)return;
  const mapType=checker.getDeclaredTypeOfSymbol(map),registrations=[];
  for(const key of names){
    if(!seats.has(JSON.stringify(['renderSlot',key]))||!seats.get(JSON.stringify(['renderSlot',key])))return;
    const m=mapType.getProperty(key)?.declarations;
    if(m?.length!==1||!ts.isPropertySignature(m[0])||m[0].questionToken||!m[0].type||!ts.isTypeLiteralNode(m[0].type))return;
    const member=m[0],parent=member.parent,mod=parent.parent.parent;
    if(!ts.isInterfaceDeclaration(parent)||parent.name.text!=='SlotMap'||!ts.isModuleDeclaration(mod)||!ts.isStringLiteral(mod.name))return;
    const file=member.getSourceFile(),owner=file.fileName.slice(scope.length);
    if(!file.fileName.startsWith(scope)||!sources.has(owner)||!reachable(path,owner)||resolvePath(owner,mod.name.text)!==slotCorePath)return;
    const fields={};
    for(const f of member.type.members){
      if(!ts.isPropertySignature(f)||!ts.isIdentifier(f.name)||!f.type||f.questionToken||f.modifiers?.length||
         !['kind','scope','inline'].includes(f.name.text)||Object.hasOwn(fields,f.name.text))return;
      const value=f.name.text==='inline'?ts.isLiteralTypeNode(f.type)&&f.type.literal.kind===ts.SyntaxKind.TrueKeyword&&true:str(f.type);
      if(!value)return;
      fields[f.name.text]=value;
    }
    if(!['single','list'].includes(fields.kind)||!['root','session','session-maybe'].includes(fields.scope))return;
    registrations.push({key,owner,member:text(member,file),fields});
  }
  if(ts.isFunctionExpression(fn)&&!memoConsumersUseElements(program,checker,scope,path,resolvePath,fn))return;
  return {target:canonical.target,registrations,input:`Pick<PropsRenderSlots<${names.map(k=>JSON.stringify(k)).join(' | ')}>, "renderSlot">`};
}

export function slotComponentSurface(tree,components,dir,evidence,fixtures){
  const views=components.filter(c=>c.public);
  if(!views.length||!evidence)return;
  const records=new Map(),keys=new Map();
  let target;
  for(const c of views){
    const info=evidence.get(c.name)?.get('component:slot-props');
    if(!info||target&&target!==info.target)return;
    target=info.target;records.set(c.name,info);
    for(const r of info.registrations){
      const old=keys.get(r.key);if(old&&(old.member!==r.member||old.owner!==r.owner))return;
      keys.set(r.key,r);
    }
  }
  const actual=[];
  for(const s of tree.statements){
    if(ts.isImportDeclaration(s))continue;
    if(ts.isFunctionDeclaration(s)&&exposed(s)&&s.name){actual.push(s.name.text);continue;}
    if(ts.isVariableStatement(s)&&exposed(s)&&s.declarationList.flags&ts.NodeFlags.Const&&
       s.declarationList.declarations.every(d=>ts.isIdentifier(d.name))){actual.push(...s.declarationList.declarations.map(d=>d.name.text));continue;}
    // This path cannot replace any other public type or module augmentation.
    return;
  }
  if(actual.length!==records.size||actual.some(n=>!records.has(n)))return;
  const entry=dir+'index.d.ts',spec=JSON.stringify(relative(entry,target.replace(/\.d\.ts$/,'.js')));
  const output=new Map(),lines=['import type { Component } from "svelte";','import type { PropsRenderSlots } from '+spec+';',
    'declare module '+spec+' {','  interface SlotMap {',...[...keys.values()].map(r=>'    '+r.member),'  }','}'];
  for(const c of views){
    lines.push('export declare const '+c.name+': Component<'+records.get(c.name).input+'>;');
    output.set(c.target+'.d.ts','export { '+c.name+' as default } from "./index.js";\n');
  }
  output.set(entry,lines.join('\n')+'\n');
  fixtures.slotInputs=new Map([...records].map(([name,v])=>[name,v.registrations.map(({key,fields})=>[key,fields])]));
  return output;
}

// The original's renderSlot returns ReactNode, the Svelte host's returns a
// dispatch request. The Windows differential fixture installs the actual carrier
// for each renderer. The sample itself also satisfies the published Svelte contract.
export function slotInputCases(names,fixtures){
  return '{'+names.map(name=>{
    const slots=fixtures.slotInputs.get(name);if(!slots)throw Error('Missing checked slot inputs for '+name);
    const data=JSON.stringify(slots);
    return '['+JSON.stringify(name)+']: ['+[0,1,2].map(round=>
      '{renderSlot: (slotKey,ownerProps,opts) => ({slotKey,ownerProps,opts,declaredInline:false,moduleName:"original-case-'+round+'"}), '+
      '[Symbol.for("dsh.test.slot-input")]: {slots:'+data+',round:'+round+'}}').join(', ')+']';
  }).join(', ')+'}';
}
