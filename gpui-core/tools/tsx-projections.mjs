import ts from 'typescript';
import {privateCallRoots} from './tsx-projections-private-calls.mjs';
import {lookupProofs,lookupUse} from './tsx-projections-lookups.mjs';
import {earlyReturns,staticSvgChoice} from './tsx-projections-branches.mjs';
import {directState, noEventArgument} from './tsx-projections-events.mjs';
import {presentationFields} from './tsx-projections-content.mjs';
import {posix} from 'node:path';
import {fileURLToPath} from 'node:url';
import {nativeBinding} from './tsx-projections-native.mjs';
import {renderValue} from './popup-markup.mjs';
import {literalDataFlow,privateLiteralData} from './tsx-projections-data.mjs';
import {projectIds,idAttributes} from './tsx-projections-id.mjs';
import {slotComponentSurface,slotInputCases} from './tsx-projections-slot-props.mjs';
import {slotTarget,snapshotSelector,translationCall,scalarDataField} from './tsx-projections-slots.mjs';

const options={module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,verbatimModuleSyntax:false,removeComments:true};
const html=new Set('article aside button code dd div dl dt em footer h1 h2 h3 h4 header i img label li main nav ol p pre section small span strong td th tr ul'.split(' '));
const svg=new Set('svg circle ellipse g line path polygon polyline rect defs clipPath linearGradient radialGradient stop mask foreignObject'.split(' '));
const svgAttrs=new Set('className width height viewBox fill stroke d cx cy r rx ry x y x1 y1 x2 y2 points opacity id clipPath clipPathUnits mask maskUnits maskContentUnits offset gradientUnits gradientTransform spreadMethod fx fy fr stopColor stopOpacity xmlns role focusable fillRule clipRule strokeWidth strokeLinecap strokeLinejoin strokeDasharray strokeDashoffset fillOpacity strokeOpacity vectorEffect transform'.split(' '));
const svgCaseSensitive=new Set('viewBox clipPathUnits maskUnits maskContentUnits gradientUnits gradientTransform spreadMethod'.split(' '));
const svgAttributeName=key=>svgCaseSensitive.has(key)?key:key.replace(/[A-Z]/g,x=>'-'+x.toLowerCase());
const htmlAttrs=new Set('className type role title lang dir alt src id tabIndex width height'.split(' '));
const literalStyles=new Set(['background','color','display','height','width','opacity','minHeight','minWidth','maxHeight','maxWidth']);
const binary=new Set(['===','!==','==','!=','<','>','<=','>=','&&','||','??','+','-','*','/','%','**','&','|','^','>>','>>>','<<']);
const scalarGlobal=new Set(['undefined','NaN','Infinity']);
const safeStatic=new Map([['Math',new Set('abs ceil floor round trunc sign min max sqrt pow log log2 log10'.split(' '))],
  ['Number',new Set(['isFinite','isInteger','isNaN','isSafeInteger'])],['Array',new Set(['isArray'])]]);
const languageGlobals=new Set(('undefined NaN Infinity Array ArrayBuffer BigInt Boolean DataView Date Error EvalError '+
  'Float32Array Float64Array Int8Array Int16Array Int32Array Intl JSON Map Math Number Object Promise RangeError '+
  'ReferenceError RegExp Set String Symbol SyntaxError TypeError Uint8Array Uint8ClampedArray Uint16Array Uint32Array '+
  'URIError WeakMap WeakSet decodeURI decodeURIComponent encodeURI encodeURIComponent isFinite isNaN parseFloat parseInt').split(' '));
const exported=n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
const unwrap=n=>ts.isParenthesizedExpression(n)?unwrap(n.expression):n;
function imports(tree) {
  const result=[];
  for(const s of tree.statements.filter(ts.isImportDeclaration)){
    const specifier=s.moduleSpecifier.text, clause=s.importClause;
    if(!clause){result.push({specifier,local:null,name:null});continue;}
    if(clause.name)result.push({specifier,local:clause.name.text,name:'default'});
    const bindings=clause.namedBindings;
    if(bindings && ts.isNamespaceImport(bindings)) result.push({specifier,local:bindings.name.text,name:'*'});
    else for(const i of bindings?.elements??[])result.push({specifier,local:i.name.text,name:(i.propertyName??i.name).text});
    if(!clause.name&&bindings&&ts.isNamedImports(bindings)&&!bindings.elements.length)result.push({specifier,local:null,name:null});
  }
  return result;
}
// The product and the pinned source both depend on clsx 2.1.1. Its ESM
// default and named clsx export are the same function; keep that real binding.
function classModuleShape(statement){
  if(statement.attributes||statement.moduleSpecifier.text!=='clsx')return false;
  const bindings=statement.importClause?.namedBindings;
  return !bindings||ts.isNamedImports(bindings)&&bindings.elements.every(e=>
    ['clsx','default'].includes((e.propertyName??e.name).text));
}
// Make only the exact retained type dependencies visible. The checker must
// not reach a local checkout or resolve unverified imports from node_modules.
function linkTypeFiles(host,tree,files,target){
  const byName=new Map(),byFile=new Map(),get=host.getSourceFile.bind(host),packages=new Set();
  const opts={target,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler};
  const installed=ts.createCompilerHost(opts),client=fileURLToPath(new URL('../app/src/main.js',import.meta.url));
  for(const [name,bytes] of files){
    if(bytes?.files instanceof Map&&bytes.files.has(bytes.entry)){
      for(const [path,text] of bytes.files)byFile.set('/projected-declarations/'+path,text);
      byName.set(name,{resolvedFileName:'/projected-declarations/'+bytes.entry,extension:ts.Extension.Dts});
      continue;
    }
    if(bytes?.typePackage==='react'&&name==='react'){
      const module=ts.resolveModuleName(name,client,opts,installed).resolvedModule;
      if(module?.packageId?.name==='@types/react'){packages.add(module.resolvedFileName);byName.set(name,module);}
      continue;
    }
    const file='/projected-type-'+byName.size+'.ts';
    byName.set(name,{resolvedFileName:file,extension:ts.Extension.Ts});byFile.set(file,bytes);
  }
  const vendor=p=>packages.size>0&&p.replaceAll('\\','/').includes('/node_modules/');
  host.getSourceFile=(p,...args)=>p===tree.fileName?tree:byFile.has(p)
    ?ts.createSourceFile(p,byFile.get(p).toString(),target,true):vendor(p)?installed.getSourceFile(p,...args):get(p,...args);
  host.resolveModuleNames=(names,importer)=>names.map(name=>{
    if(importer===tree.fileName)return byName.get(name);
    if(importer.startsWith('/projected-declarations/')&&name.startsWith('.')){
      const p=posix.join(posix.dirname(importer),name.replace(/\.js$/,'.d.ts'));
      if(byFile.has(p))return {resolvedFileName:p,extension:ts.Extension.Dts};
    }
    if(vendor(importer))return ts.resolveModuleName(name,importer,opts,installed).resolvedModule;
  });
}
function bound(tree,files) {
  const opts={...options,noLib:true,noResolve:!files?.size,allowJs:true,strictNullChecks:true,types:[]};
  const host=ts.createCompilerHost(opts);
  host.getSourceFile=name=>name===tree.fileName?tree:undefined;
  if(files?.size)linkTypeFiles(host,tree,files,opts.target);
  const checker=ts.createProgram([tree.fileName],opts,host).getTypeChecker();
  const symbol=id=>ts.isShorthandPropertyAssignment(id.parent) && id.parent.name===id
    ?checker.getShorthandAssignmentValueSymbol(id.parent):checker.getSymbolAtLocation(id);
  return {symbol,checker};
}
function isJsxCall(n,factory){return ts.isCallExpression(n)&&ts.isIdentifier(n.expression)&&n.expression.text===factory;}
function inside(n,ancestor){for(let p=n;p;p=p.parent)if(p===ancestor)return true;return false;}
function propertyName(n){
  const p=n.parent;
  return ts.isPropertyAccessExpression(p)&&p.name===n ||
    (ts.isPropertyAssignment(p)||ts.isMethodDeclaration(p)||ts.isGetAccessor(p)||ts.isSetAccessor(p)||
     ts.isPropertyDeclaration(p))&&p.name===n ||
    ts.isBindingElement(p)&&p.propertyName===n ||
    (ts.isBreakStatement(p)||ts.isContinueStatement(p)||ts.isLabeledStatement(p))&&p.label===n;
}
function generatedFile(path,extension){return typeof path==='string'&&path.startsWith('app/src/')&&posix.normalize(path)===path&&extension.test(path);}
function jsxAst(source,path,unique) {
  const factory=unique('__tsxElement'),fragment=unique('__tsxFragment');
  const js=ts.transpileModule(source,{fileName:path,compilerOptions:{...options,jsx:ts.JsxEmit.React,jsxFactory:factory,jsxFragmentFactory:fragment}}).outputText;
  const tree=ts.createSourceFile('/isolated.jsx',js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  return {factory,fragment,tree};
}
function reject(reason){throw new ProjectionFailure(reason);}
class ProjectionFailure extends Error {}

// Return a JavaScript object literal for the deferred original/port suite. Only
// synthesised literal values appear in it. Keeping it as code preserves bigint,
// undefined and callable props without evaluating the source module.
export function projectionInputCases(path, bytes, names, fixtureTypes=new Map()) {
  if(fixtureTypes.slotInputs)return slotInputCases(names,fixtureTypes);
  const file='/projected-inputs.tsx',source=bytes.toString();
  const opts={...options,noEmit:true,noResolve:!fixtureTypes.size,strict:true,exactOptionalPropertyTypes:true,types:[],
    moduleResolution:ts.ModuleResolutionKind.Bundler,jsx:ts.JsxEmit.Preserve,lib:['lib.es2022.d.ts'],skipLibCheck:true};
  function program(text){
    const tree=ts.createSourceFile(file,text,opts.target,true,ts.ScriptKind.TSX);
    const host=ts.createCompilerHost(opts);
    linkTypeFiles(host,tree,fixtureTypes,opts.target);
    return {tree,program:ts.createProgram([file],opts,host)};
  }
  const model=program(source),checker=model.program.getTypeChecker();
  const F=ts.TypeFlags;
  const fail=detail=>{throw Error('Cannot construct projection fixture for '+path+': '+detail);};
  const render=(type,round,key)=>{
    if(key==='children'&&fixtureTypes.get('react')?.typePackage==='react'&&type.isUnion()&&
        checker.isTypeAssignableTo(checker.getStringType(),type)&&checker.isTypeAssignableTo(checker.getNumberType(),type))
      return ['null',JSON.stringify('child text'), '0'][round];
    if(type.isUnion()){
      // Optional reads include undefined even if the exact write type excludes
      // it. Exercise omission first, then use a non-undefined member.
      const present=type.types.filter(t=>!(t.flags&F.Undefined));
      return present.length ? render(present[round%present.length],round,key) : 'undefined';
    }
    if(type.flags&F.StringLiteral)return JSON.stringify(type.value);
    if(type.flags&F.NumberLiteral)return String(type.value);
    if(type.flags&F.BooleanLiteral)return type.intrinsicName;
    if(type.flags&F.BigIntLiteral)return (type.value.negative?'-':'')+type.value.base10Value+'n';
    if(type.flags&F.String)return JSON.stringify(round===2?'':key+'-'+(round+1));
    if(type.flags&F.Number)return String([0,7,-1][round]);
    if(type.flags&F.Boolean)return round%2===1?'true':'false';
    if(type.flags&F.BigInt)return ['0n','7n','-1n'][round];
    if(type.flags&(F.Undefined|F.Void))return 'undefined';
    if(type.flags&F.Null)return 'null';
    if(checker.isArrayType(type)){
      const item=checker.getTypeArguments(type)[0];
      return round===0||item.flags&F.Never?'[]':'['+render(item,round,key+'-item')+']';
    }
    const signatures=checker.getSignaturesOfType(type,ts.SignatureKind.Call);
    if(signatures.length){
      if(signatures.length===1)return '(() => ('+render(checker.getReturnTypeOfSignature(signatures[0]),round,key+'-return')+'))';
      // A never-returning implementation satisfies all overloads, including
      // incompatible returns. Whole projected views cannot invoke prop callbacks.
      return '(() => { throw new Error("Overloaded fixture callback invoked"); })';
    }
    if(!(type.flags&(F.Object|F.Intersection)))fail('unsupported or uninhabitable type '+checker.typeToString(type));
    const fields=[];
    for(const prop of checker.getPropertiesOfType(type)){
      if(round===0&&prop.flags&ts.SymbolFlags.Optional)continue;
      const member=checker.getTypeOfSymbolAtLocation(prop,prop.valueDeclaration??model.tree);
      if(member.flags&F.Never&&prop.flags&ts.SymbolFlags.Optional)continue;
      fields.push('['+JSON.stringify(prop.name)+']: '+render(member,round,prop.name));
    }
    return '{'+fields.join(', ')+'}';
  };
  const cases=[],checks=[];
  for(const name of names){
    const fn=model.tree.statements.find(st=>ts.isFunctionDeclaration(st)&&st.name?.text===name&&exported(st)) ??
      model.tree.statements.filter(st=>ts.isVariableStatement(st)&&exported(st)).flatMap(st=>[...st.declarationList.declarations])
        .find(d=>d.name.text===name&&d.initializer&&ts.isArrowFunction(d.initializer))?.initializer;
    if(!fn||fn.parameters.length>1)fail('unknown whole component '+name);
    const param=fn.parameters[0];
    let inputs=['{}'];
    if(param){
      if(!param.type)fail('missing props type for '+name);
      const type=checker.getTypeFromTypeNode(param.type);
      if(!(type.flags&(F.Object|F.Intersection)))fail('unsupported or uninhabitable props type for '+name);
      if(checker.getPropertiesOfType(type).length)inputs=[0,1,2].map(round=>render(type,round,name));
      // Check the generated JS as source-context TS. This catches bad unions,
      // intersections, accidental prototype keys and invalid required fields.
      for(const input of inputs)checks.push('{ const sample: '+param.type.getText(model.tree)+' = '+input+'; }');
    }
    cases.push('['+JSON.stringify(name)+']: ['+inputs.join(', ')+']');
  }
  if(checks.length){
    const proof=program(source+'\n'+checks.join('\n'));
    const errors=[...proof.program.getSyntacticDiagnostics(proof.tree),...proof.program.getSemanticDiagnostics(proof.tree)]
      .filter(d=>d.start>=source.length&&d.category===ts.DiagnosticCategory.Error);
    if(errors.length)fail(ts.flattenDiagnosticMessageText(errors[0].messageText,' '));
  }
  return '{'+cases.join(', ')+'}';
}

function propShapes(types,external){
  const kept=new Set(),active=new Set(),foreign=new Map();
  const intrinsic=new Set([ts.SyntaxKind.StringKeyword,ts.SyntaxKind.NumberKeyword,ts.SyntaxKind.BooleanKeyword,
    ts.SyntaxKind.BigIntKeyword,ts.SyntaxKind.NullKeyword,ts.SyntaxKind.UndefinedKeyword,ts.SyntaxKind.VoidKeyword]);
  function members(fields){
    return fields.every(m=>ts.isPropertySignature(m)&&
      (ts.isIdentifier(m.name)||ts.isStringLiteral(m.name))&&m.type&&
      !m.modifiers?.some(mod=>mod.kind!==ts.SyntaxKind.ReadonlyKeyword)&&closed(m.type));
  }
  function include(name){
    const d=types.get(name);
    if(!d){const owner=foreign.get(name)??external?.(name);if(!owner)return false;foreign.set(name,owner);return true;}
    if(kept.has(d))return true;
    if(active.has(d))return false;
    active.add(d);
    const ok=ts.isInterfaceDeclaration(d)?
      (d.heritageClauses??[]).every(c=>c.token===ts.SyntaxKind.ExtendsKeyword&&c.types.every(t=>
        ts.isIdentifier(t.expression)&&!t.typeArguments&&include(t.expression.text)&&objectName(t.expression.text,new Set())))&&members(d.members):closed(d.type);
    active.delete(d);
    if(ok)kept.add(d);
    return ok;
  }
  function closed(t){
    if(intrinsic.has(t.kind))return true;
    if(ts.isTypeReferenceNode(t))return !t.typeArguments&&ts.isIdentifier(t.typeName)&&include(t.typeName.text);
    if(ts.isUnionTypeNode(t)||ts.isIntersectionTypeNode(t))return t.types.every(closed);
    if(ts.isArrayTypeNode(t))return closed(t.elementType);
    if(ts.isParenthesizedTypeNode(t))return closed(t.type);
    if(ts.isTypeOperatorNode(t))return t.operator===ts.SyntaxKind.ReadonlyKeyword&&ts.isArrayTypeNode(t.type)&&closed(t.type);
    if(ts.isLiteralTypeNode(t))return ts.isStringLiteral(t.literal)||ts.isNumericLiteral(t.literal)||
      [ts.SyntaxKind.NullKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.TrueKeyword].includes(t.literal.kind);
    if(ts.isTypeLiteralNode(t))return members(t.members);
    return ts.isFunctionTypeNode(t)&&!t.typeParameters&&t.parameters.every(p=>ts.isIdentifier(p.name)&&!p.initializer&&p.type&&closed(p.type))&&closed(t.type);
  }
  // A component input must be an object. Primitive aliases and unions may be
  // used in fields, but cannot be assumed to satisfy Svelte's props constraint.
  function object(t,seen=new Set()){
    if(ts.isTypeLiteralNode(t))return true;
    if(ts.isIntersectionTypeNode(t))return t.types.every(x=>object(x,seen));
    if(!ts.isTypeReferenceNode(t)||!ts.isIdentifier(t.typeName))return false;
    return objectName(t.typeName.text,seen);
  }
  function objectName(name,seen){
    const d=types.get(name);
    if(!d)return foreign.get(name)?.object===true;
    if(seen.has(d))return false;
    return ts.isInterfaceDeclaration(d)||object(d.type,new Set([...seen,d]));
  }
  return {closed,object,objectName,include,kept,foreign};
}

// Only link a retained type from a closed, declaration-only module. Import it
// by reference so its identity and original export visibility stay intact.
export function retainedPropShape(path,bytes,name){
  const tree=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length)return;
  const types=new Map();
  for(const s of tree.statements){
    if(!ts.isInterfaceDeclaration(s)&&!ts.isTypeAliasDeclaration(s))return;
    if(types.has(s.name.text)||s.typeParameters||s.modifiers?.some(m=>m.kind!==ts.SyntaxKind.ExportKeyword))return;
    types.set(s.name.text,s);
  }
  const decl=types.get(name);
  if(!decl||!exported(decl))return;
  const shapes=propShapes(types);
  if(shapes.include(name))return {object:shapes.objectName(name,new Set())};
}

// Preserve a completed module's public type surface only when its value exports
// are exclusively generated components and its prop types close locally.
function componentDeclarations(tree,components,dir,componentType,resolveType,fixtureTypes,publicHelpers,reactNodeTypes){
  const published=new Map(components.filter(c=>c.public).map(c=>[c.name,c]));
  if(!published.size)return;
  const types=new Map(),imported=new Map(),functions=[],reactReturns=new Set(),helpers=[],childrenTypes=new Map();
  for(const row of imports(tree)){
    if(row.specifier==='react'&&['ReactNode','ReactElement'].includes(row.name)){
      reactReturns.add(row.local);
      if(row.name==='ReactNode'&&reactNodeTypes)childrenTypes.set(row.local,row);
    }
    else if(row.local&&row.name&&row.name!=='*')imported.set(row.local,row);
  }
  for(const s of tree.statements){
    if(ts.isExportDeclaration(s)||ts.isModuleDeclaration(s))return;
    if(ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s)){
      if(types.has(s.name.text)||s.typeParameters||s.modifiers?.some(m=>m.kind!==ts.SyntaxKind.ExportKeyword))return;
      types.set(s.name.text,s);
    }else if(exported(s)){
      const add=(name,fn)=>{
        if(!published.has(name)||fn.typeParameters||fn.parameters.length>1)return false;
        if(fn.type&&!(ts.isTypeReferenceNode(fn.type)&&!fn.type.typeArguments&&ts.isIdentifier(fn.type.typeName)&&reactReturns.has(fn.type.typeName.text)))return false;
        functions.push({name,fn});return true;
      };
      if(ts.isFunctionDeclaration(s)){
        if(publicHelpers.has(s.name?.text)&&s.body&&s.type&&!s.typeParameters&&!s.asteriskToken&&
           !s.modifiers?.some(m=>m.kind!==ts.SyntaxKind.ExportKeyword)&&
           s.parameters.every(p=>ts.isIdentifier(p.name)&&p.type&&!p.initializer&&!p.dotDotDotToken))helpers.push(s);
        else if(!add(s.name?.text,s))return;
      }
      else if(ts.isVariableStatement(s)&&(s.declarationList.flags&ts.NodeFlags.Const)){
        for(const d of s.declarationList.declarations)if(!ts.isIdentifier(d.name)||d.type||!d.initializer||
          !ts.isArrowFunction(d.initializer)||!add(d.name.text,d.initializer))return;
      }else return;
    }
  }
  if(functions.length!==published.size)return;
  const {closed,object,include,kept,foreign}=propShapes(types,name=>{
    const child=childrenTypes.get(name);
    if(child){
      let valid=true,seen=false;
      function check(n){
        if(ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&n.typeName.text===name){
          if(ts.isFunctionDeclaration(n.parent)&&n.parent.type===n)return;
          const field=n.parent,object=field.parent,param=object.parent;
          const allows=c=>ts.isPropertySignature(field)&&(field.name.text==='children'&&c?.childrenNamespace||Object.hasOwn(c?.namedContent??{},field.name.text));
          const direct=ts.isTypeLiteralNode(object)&&ts.isParameter(param)&&allows(published.get(param.parent.name?.text));
          const iface=ts.isInterfaceDeclaration(object)&&!object.typeParameters&&functions.some(({name,fn})=>{
            const input=fn.parameters[0]?.type;
            return allows(published.get(name))&&input&&ts.isTypeReferenceNode(input)&&ts.isIdentifier(input.typeName)&&
              !input.typeArguments&&input.typeName.text===object.name.text;
          });
          if(!ts.isPropertySignature(field)||!direct&&!iface)valid=false;
          else seen=true;
        }
        ts.forEachChild(n,check);
      }
      check(tree);
      if(seen&&valid){return {...child,target:reactNodeTypes,bytes:{typePackage:'react'}};}
      return;
    }
    const row=imported.get(name),owner=row&&resolveType?.(row.specifier,row.name);
    if(owner)return {...owner,...row};
  });
  for(const [name,d] of types)if(exported(d)&&!include(name))return;
  const printer=ts.createPrinter({removeComments:true});
  const print=n=>printer.printNode(ts.EmitHint.Unspecified,n,tree);
  const values=[],artifacts=new Map();
  function helperType(t){
    if(closed(t))return true;
    if(ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName)&&!t.typeArguments&&!types.has(t.typeName.text)&&!imported.has(t.typeName.text))
      return nativeBinding(t.typeName.text,ts.SymbolFlags.Type);
    return false;
  }
  for(const fn of helpers){
    if(!helperType(fn.type)||!fn.parameters.every(p=>helperType(p.type)))return;
    values.push('export declare function '+fn.name.text+'('+fn.parameters.map(print).join(', ')+'): '+print(fn.type)+';');
  }
  for(const {name,fn:f} of functions){
    const p=f.parameters[0],type=p?.type;
    if(p&&(!type||p.dotDotDotToken||p.initializer||!closed(type)||!object(type)))return;
    values.push('export declare const '+name+': '+componentType+'<'+(type?print(type):'{ [prop: string]: never }')+'>;');
    artifacts.set(published.get(name).target+'.d.ts','export { '+name+' as default } from "./index.js";\n');
  }
  // With named declaration exports but no export list TypeScript implicitly
  // exports private helpers in .d.ts files. Keep the source's visibility.
  artifacts.set(dir+'index.d.ts',['import type { Component as '+componentType+' } from "svelte";',
    ...[...foreign].map(([local,owner])=>{
      fixtureTypes.set(owner.specifier,owner.bytes);
      const relative=posix.relative(dir,owner.target).replace(/(?:\.d)?\.ts$/,'.js');
      return 'import type { '+owner.name+(owner.name===local?'':' as '+local)+' } from '+JSON.stringify(relative.startsWith('.')?relative:'./'+relative)+';';
    }),
    ...tree.statements.filter(s=>kept.has(s)).map(print),...values,'export {};',''].join('\n'));
  return artifacts;
}

/** Project only top-level declarations with a closed runtime binding graph. A partial
 * artifact is never registered as a replacement for its original module. */
export function tsxProjections(path,bytes,{styles=new Set(),resolveComponent,resolveInitialization,resolveType,resolveScalar,clsxVersion,slotEvidence,reactNodeTypes,lookupTypes,includePrivateCalls=false}={}) {
  const classModule=statement=>clsxVersion==='2.1.1' && classModuleShape(statement);
  const source=bytes.toString(),original=ts.createSourceFile('/original.tsx',source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const output=new Map(),diagnostics=[];
  if(original.parseDiagnostics.length)return {components:[],values:[],output,whole:false,erasedImports:[],diagnostics:['invalid TSX']};
  if(['jsx','jsxfrag','jsximportsource','jsxruntime'].some(key=>original.pragmas.has(key)))
    return {components:[],values:[],output,whole:false,erasedImports:[],diagnostics:['explicit JSX runtime requires its owner']};
  const sourceNames=new Set();
  function scanNames(n){if(ts.isIdentifier(n))sourceNames.add(n.text);ts.forEachChild(n,scanNames);}
  scanNames(original);
  function unique(base){let key=base;while(sourceNames.has(key))key+='_';sourceNames.add(key);return key;}
  const contentSnippet=unique('renderValue'),attrHelper=unique('attributeValue'),scalarHelper=unique('scalarText');
  const classHelper=unique('classAttributes'),emptyClass=unique('keepEmptyClass'),attachmentKey=unique('newAttachmentKey');
  const classKey=unique('classAttachment');
  const {tree,factory,fragment}=jsxAst(source,path,unique),{symbol,checker}=bound(tree);
  let originalChecker;
  const sourceFunction=new Map();
  for(const s of original.statements){
    if(ts.isFunctionDeclaration(s)&&s.name)sourceFunction.set(s.name.text,s);
    if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations){
      if(!ts.isIdentifier(d.name)||!d.initializer)continue;
      if(ts.isArrowFunction(d.initializer))sourceFunction.set(d.name.text,d.initializer);
      const wrapped=ts.isCallExpression(d.initializer)&&d.initializer.arguments[0];
      if(slotEvidence?.has(d.name.text)&&wrapped&&ts.isFunctionExpression(wrapped)&&wrapped.name?.text===d.name.text)
        sourceFunction.set(d.name.text,wrapped);
    }
  }
  const runtimeImports=imports(tree);
  const erasedImports=imports(original).filter(x=>!runtimeImports.some(y=>x.specifier===y.specifier&&x.local===y.local));
  const dir='app/src/projected-ui/'+path.replace(/\.tsx$/,'')+'/';
  const refs=new Map(),immutable=new Map(),helpers=new Map(),candidates=[],views=new Map();
  const unsupported=new Set(),collections=new Map();
  // Function declarations can be reassigned by another, unported statement.
  // If a module writes through a binding, none of its projections can assume
  // that the declaration remains its runtime value.
  const sourceBindings=new Set();
  function originalBindings(n){
    if(ts.isVariableDeclaration(n)||ts.isFunctionDeclaration(n)||ts.isClassDeclaration(n)||ts.isParameter(n)||
        ts.isEnumDeclaration(n)||ts.isModuleDeclaration(n)||ts.isImportEqualsDeclaration(n)||ts.isImportSpecifier(n)||ts.isImportClause(n)||ts.isNamespaceImport(n)||ts.isBindingElement(n)){
      if(n.name&&ts.isIdentifier(n.name))sourceBindings.add(n.name.text);
    }
    ts.forEachChild(n,originalBindings);
  }
  originalBindings(original);
  const written=new Set();
  function assigned(n){
    if(ts.isIdentifier(n))written.add(symbol(n));
    else ts.forEachChild(n,assigned);
  }
  function scanWrites(n){
    if(ts.isBinaryExpression(n)&&n.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&n.operatorToken.kind<=ts.SyntaxKind.LastAssignment)assigned(n.left);
    if((ts.isPrefixUnaryExpression(n)||ts.isPostfixUnaryExpression(n))&&[ts.SyntaxKind.PlusPlusToken,ts.SyntaxKind.MinusMinusToken].includes(n.operator))assigned(n.operand);
    if((ts.isForOfStatement(n)||ts.isForInStatement(n))&&!ts.isVariableDeclarationList(n.initializer))assigned(n.initializer);
    ts.forEachChild(n,scanWrites);
  }
  scanWrites(tree);
  for(const s of tree.statements){
    if(ts.isImportDeclaration(s)){
      const cl=s.importClause;
      const add=(node,name)=>refs.set(symbol(node),{specifier:s.moduleSpecifier.text,name,classModule:classModule(s),annotated:!!s.attributes});
      if(cl?.name)add(cl.name,'default');
      if(cl?.namedBindings && ts.isNamedImports(cl.namedBindings))for(const e of cl.namedBindings.elements)add(e.name,(e.propertyName??e.name).text);
      continue;
    }
    if(ts.isVariableStatement(s)&&(s.declarationList.flags&ts.NodeFlags.Const)){
      for(const d of s.declarationList.declarations){
        if(!ts.isIdentifier(d.name)||!d.initializer){unsupported.add(s);continue;}
        const id=symbol(d.name),n=unwrap(d.initializer);
        if(written.has(id)){unsupported.add(s);continue;}
        const wrapped=slotEvidence?.has(d.name.text)&&ts.isCallExpression(n)&&!n.questionDotToken&&ts.isIdentifier(n.expression)&&
          refs.get(symbol(n.expression))?.specifier==='react'&&refs.get(symbol(n.expression))?.name==='memo'&&n.arguments.length===1&&n.arguments[0];
        if(wrapped&&ts.isFunctionExpression(wrapped)&&wrapped.name?.text===d.name.text){
          candidates.push({s,d,fn:wrapped,id,name:d.name.text,memo:true});continue;
        }
        if(ts.isArrowFunction(n)){candidates.push({s,d,fn:n,id,name:d.name.text});continue;}
        if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||[ts.SyntaxKind.NullKeyword,ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword].includes(n.kind)){
          immutable.set(id,{s,d,id,name:d.name.text,text:'const '+d.getText(tree)+';',public:exported(s)});continue;
        }
        if(privateLiteralData(s,d)){collections.set(id,d);continue;}
        unsupported.add(s);
      }continue;
    }
    if(ts.isFunctionDeclaration(s)&&s.name&&s.body&&!written.has(symbol(s.name))){candidates.push({s,d:s,fn:s,id:symbol(s.name),name:s.name.text});continue;}
    if(ts.isExportDeclaration(s)&&!s.moduleSpecifier&&s.exportClause?.elements?.length===0)continue;
    unsupported.add(s);
  }
  const tables=new Map(),tableStyles=new Map();
  for(const st of tree.statements){
    if(!ts.isVariableStatement(st)||!unsupported.has(st)&&!st.declarationList.declarations.some(d=>collections.has(symbol(d.name))))continue;
    if(st.declarationList.declarations.length!==1)continue;
    const d=st.declarationList.declarations[0];
    if(!ts.isIdentifier(d.name)||!d.initializer||!ts.isObjectLiteralExpression(d.initializer))continue;
    lookupTypes??=lookupProofs(original,(originalChecker??=bound(original).checker));
    const evidence=lookupTypes.get(d.name.text),id=symbol(d.name);
    if(!evidence)continue;
    const entries=new Map(d.initializer.properties.map(p=>[p.name.text,unwrap(p.initializer)]));
    const stylesUsed=new Map();
    function literal(n){return ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||[ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(n.kind);}
    function artwork(n){
      if(!isJsxCall(n,factory))return false;
      const [tag,attrs,...children]=n.arguments;
      if(!ts.isStringLiteral(tag)&&!(ts.isIdentifier(tag)&&tag.text===fragment))return false;
      if(attrs.kind!==ts.SyntaxKind.NullKeyword&&!(ts.isObjectLiteralExpression(attrs)&&attrs.properties.every(p=>
        ts.isPropertyAssignment(p)&&!ts.isComputedPropertyName(p.name)&&!['key','ref'].includes(p.name.text)&&literal(p.initializer))))return false;
      return children.every(v=>literal(v)||artwork(v));
    }
    function scalar(n){
      if(literal(n)||ts.isIdentifier(n)&&n.text==='undefined'&&!symbol(n)?.declarations?.length)return true;
      if(!ts.isPropertyAccessExpression(n)||!ts.isIdentifier(n.expression))return false;
      const ref=refs.get(symbol(n.expression));
      if(ref?.name!=='default'||!/^\.\.?\/.+\.module\.css$/.test(ref.specifier))return false;
      const pathName=posix.normalize(posix.join(posix.dirname(path),ref.specifier));
      if(!styles.has(pathName))return false;
      stylesUsed.set(n.expression.text,pathName);return true;
    }
    if(![...entries.values()].every(evidence.artwork?artwork:scalar))continue;
    tables.set(id,{evidence,entries});
    collections.delete(id);
    if(!evidence.artwork){
      immutable.set(id,{s:st,d,id,name:d.name.text,text:'const '+d.getText(tree)+';',public:false});
      tableStyles.set(id,stylesUsed);
    }
    unsupported.delete(st);
  }
  const literals=new Map(collections);
  const dataFlow=literalDataFlow(tree,factory,symbol,candidates,collections);
  for(const [id,d] of literals){
    const s=d.parent.parent;
    if(!collections.has(id)){unsupported.add(s);continue;}
    immutable.set(id,{s,d,id,name:d.name.text,text:'const '+d.getText(tree)+';',public:false});
  }
  function checkExpression(node,owner,deps,{css,scalars,classCall,localeCall}={}) {
    const expr=unwrap(node);
    if(ts.isIdentifier(expr)){
      const id=symbol(expr);
      if(id?.declarations?.every(d=>inside(d,owner)))return;
      if(immutable.has(id)){deps.add(id);return;}
      const importRef=refs.get(id),external=importRef&&scalars&&resolveScalar?.(path,importRef.specifier,importRef.name);
      if(external){
        if(!generatedFile(external,/\.[cm]?[jt]s$/)||!/^[$\w]+$/.test(importRef.name))reject('unbound scalar module');
        scalars.set(expr.text,{name:importRef.name,target:external});return;
      }
      if(scalarGlobal.has(expr.text)&&(!id||!sourceBindings.has(expr.text)&&!id.declarations?.length))return;
      reject('unresolved value '+expr.text);
    }
    if(ts.isStringLiteralLike(expr)||ts.isNumericLiteral(expr)||ts.isBigIntLiteral(expr)||
      [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(expr.kind))return;
    const descend=n=>checkExpression(n,owner,deps,{css,scalars,classCall,localeCall});
    if(ts.isPropertyAccessExpression(expr)||ts.isElementAccessExpression(expr)&&ts.isStringLiteralLike(expr.argumentExpression)){
      const entry=ts.isIdentifier(expr.expression)&&refs.get(symbol(expr.expression));
      if(css && entry?.name==='default'&&/^\.\.?\/.+\.module\.css$/.test(entry.specifier)){
        const target=posix.normalize(posix.join(posix.dirname(path),entry.specifier));
        if(!styles.has(target))reject('unretained stylesheet '+entry.specifier);
        css.set(expr.expression.text,target);return;
      }
      descend(expr.expression);if(ts.isElementAccessExpression(expr))descend(expr.argumentExpression);return;
    }
    if(ts.isElementAccessExpression(expr)){descend(expr.expression);descend(expr.argumentExpression);return;}
    if(ts.isBinaryExpression(expr)&&binary.has(expr.operatorToken.getText(tree))){descend(expr.left);descend(expr.right);return;}
    if(ts.isConditionalExpression(expr)){descend(expr.condition);descend(expr.whenTrue);descend(expr.whenFalse);return;}
    if(ts.isPrefixUnaryExpression(expr)&&[ts.SyntaxKind.ExclamationToken,ts.SyntaxKind.MinusToken,ts.SyntaxKind.PlusToken,ts.SyntaxKind.TildeToken].includes(expr.operator)){descend(expr.operand);return;}
    if(ts.isTypeOfExpression(expr)){descend(expr.expression);return;}
    if(ts.isTemplateExpression(expr)){expr.templateSpans.forEach(span=>descend(span.expression));return;}
    if(ts.isArrayLiteralExpression(expr)){expr.elements.forEach(descend);return;}
    if(ts.isObjectLiteralExpression(expr)){
      for(const field of expr.properties){
        if(ts.isShorthandPropertyAssignment(field)){descend(field.name);continue;}
        if(!ts.isPropertyAssignment(field)||ts.isComputedPropertyName(field.name))reject('computed or effectful object member');
        descend(field.initializer);
      }return;
    }
    if(ts.isCallExpression(expr)){
      const callee=expr.expression,id=ts.isIdentifier(callee)&&symbol(callee);
      if(localeCall?.(expr)){expr.arguments.forEach(descend);return;}
      if(refs.get(id)?.classModule && classCall){classCall(expr,refs.get(id),descend);return;}
      else if(helpers.has(id)){deps.add(id);}
      else if(ts.isPropertyAccessExpression(callee)&&ts.isIdentifier(callee.expression)&&!symbol(callee.expression)&&safeStatic.get(callee.expression.text)?.has(callee.name.text)){}
      else reject('unprojected call '+callee.getText(tree));
      expr.arguments.forEach(descend);return;
    }
    reject('unsupported '+ts.SyntaxKind[expr.kind]);
  }
  function pureStatement(st,owner,deps){
    if(ts.isReturnStatement(st)){if(st.expression)checkExpression(st.expression,owner,deps);return;}
    if(ts.isIfStatement(st)){
      checkExpression(st.expression,owner,deps);pureStatement(st.thenStatement,owner,deps);if(st.elseStatement)pureStatement(st.elseStatement,owner,deps);return;
    }
    if(ts.isBlock(st)){st.statements.forEach(s=>pureStatement(s,owner,deps));return;}
    if(ts.isVariableStatement(st)&&(st.declarationList.flags&ts.NodeFlags.Const)){
      for(const d of st.declarationList.declarations){if(!ts.isIdentifier(d.name)||!d.initializer)reject('complex local declaration');checkExpression(d.initializer,owner,deps);}return;
    }
    reject('effectful or unsupported statement '+ts.SyntaxKind[st.kind]);
  }
  function params(fn,deps){
    if(fn.modifiers?.some(m=>[ts.SyntaxKind.AsyncKeyword,ts.SyntaxKind.DefaultKeyword].includes(m.kind))||fn.asteriskToken)reject('async/generator/default declaration');
    for(const p of fn.parameters){
      if(!ts.isIdentifier(p.name)&&!ts.isObjectBindingPattern(p.name))reject('complex parameter');
      if(p.initializer)checkExpression(p.initializer,fn,deps);
      for(const b of p.name.elements??[]){
        if(!ts.isIdentifier(b.name)||b.dotDotDotToken||b.propertyName&&!ts.isIdentifier(b.propertyName))reject('complex binding');
        if(b.initializer)checkExpression(b.initializer,fn,deps);
      }
    }
  }
  const anyFactory=node=>isJsxCall(node,factory)||ts.forEachChild(node,anyFactory);
  function visualCandidate(c){
    if(c.memo||anyFactory(c.fn.body))return true;
    const seats=slotEvidence?.get(c.name);
    if(!seats||!/^[A-Z]/.test(c.name))return false;
    function slot(n){return slotTarget(n,c.fn,seats,symbol)||ts.forEachChild(n,slot);}
    return !!slot(c.fn.body);
  }
  const visual=candidates.filter(visualCandidate),plain=candidates.filter(c=>!visual.includes(c));
  const ids=projectIds(symbol,refs,plain);
  const callableIds=new Set(plain.map(c=>c.id));
  const helperRecord=(c,deps)=>({...c,deps,public:exported(c.s),text:ts.isFunctionDeclaration(c.fn)?
    c.fn.getText(tree).replace(/^export\s+/,''):'const '+c.d.getText(tree)+';'});
  let more;
  do{
    more=false;
    for(const c of plain.filter(c=>!helpers.has(c.id))){
      const deps=new Set();
      try{
        params(c.fn,deps);
        if(ts.isBlock(c.fn.body))pureStatement(c.fn.body,c.fn,deps);else checkExpression(c.fn.body,c.fn,deps);
        helpers.set(c.id,helperRecord(c,deps));more=true;
      }catch(error){if(!(error instanceof ProjectionFailure))throw error;c.diagnostic=error.message;}
    }
  }while(more);
  // A module declaration creates a function without invoking its body. Its
  // original JS can retain loops, callbacks, throws and local mutation provided
  // all runtime bindings resolve. This does not authorize those calls during
  // a Svelte render, where a derived expression can run a different number of times.
  const deferred=new Map();
  function closure(node,owner,deps){
    if(ts.isWithStatement(node)||node.kind===ts.SyntaxKind.ImportKeyword||
        node.kind===ts.SyntaxKind.ThisKeyword||node.kind===ts.SyntaxKind.SuperKeyword||ts.isMetaProperty(node))
      reject('requires original execution context '+ts.SyntaxKind[node.kind]);
    if(ts.isCallExpression(node) && (ts.isIdentifier(node.expression)||ts.isPropertyAccessExpression(node.expression)) &&
        /^use[A-Z0-9]/.test((node.expression.name??node.expression).text))reject('hook invocation requires its owner');
    if(ts.isIdentifier(node)&&!propertyName(node)){
      const id=symbol(node),local=id?.declarations?.every(d=>inside(d,owner));
      if(local)return;
      if(immutable.has(id)){deps.add(id);return;}
      if(callableIds.has(id)&&ts.isCallExpression(node.parent)&&node.parent.expression===node){
        deps.add(id);return;
      }
      if(!id&&(languageGlobals.has(node.text)||!sourceBindings.has(node.text)&&nativeBinding(node.text,ts.SymbolFlags.Value)))return;
      reject('uncaptured runtime binding '+node.text);
    }
    ts.forEachChild(node,child=>closure(child,owner,deps));
  }
  for(const c of plain){
    if(helpers.has(c.id))continue;
    try{
      if(/^(?:[A-Z]|use[A-Z0-9])/.test(c.name)||c.fn.modifiers?.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword))
        reject('component, hook or default export requires its owner');
      const deps=new Set();
      closure(c.fn,c.fn,deps);
      deferred.set(c.id,helperRecord(c,deps));
    }catch(error){if(!(error instanceof ProjectionFailure))throw error;c.diagnostic=error.message;}
  }
  // Mutual calls are valid. Reject a complete chain if any callee lost its
  // own closure proof, including functions declared later in the source.
  do{
    more=false;
    for(const [id,c] of deferred)for(const dep of c.deps){
      if(immutable.has(dep)||helpers.has(dep)||deferred.has(dep))continue;
      deferred.delete(id);candidates.find(candidate=>candidate.id===id).diagnostic='unprojected callee '+dep.name;
      more=true;break;
    }
  }while(more);
  const valuesById=new Map([...helpers,...deferred,...immutable]);
  const safeSource=n=>{const text=n.getText(tree);if(/<\/script/i.test(text))reject('unsafe script boundary');return text;};
  function lower(c){
    const fn=c.fn,deps=new Set(),css=new Map(),scalars=new Map(),links=new Map(),locals=[];
    const idWrappers=new Set(),opaqueIds=[],nestedIds=new Map(),outlets=new Map();
    const seats=slotEvidence?.get(c.name),declarations=[],selectorReads=new Set();
    // A default React.memo wrapper can only disappear on this path when
    // the one declared input is the host renderer and the surrounding JSX
    // reads no other input or mutable state.
    if(c.memo){
      const fields=fn.parameters[0]?.name.elements,body=fn.body;
      if(!fields||fields.length!==1||!ts.isBlock(body)||body.statements.length!==1||
        !ts.isReturnStatement(body.statements[0]))reject('unproven memo dispatch');
      let count=0;
      function staticShell(v){
        if(ts.isCallExpression(v)){
          if(slotTarget(v,fn,seats,symbol)){
            count++;return v.arguments.length===2&&ts.isObjectLiteralExpression(v.arguments[1])&&!v.arguments[1].properties.length;
          }
          return isJsxCall(v,factory)&&ts.isStringLiteralLike(v.arguments[0])&&v.arguments.slice(1).every(staticShell);
        }
        if(ts.isObjectLiteralExpression(v))return v.properties.every(i=>ts.isPropertyAssignment(i)&&staticShell(i.initializer));
        if(ts.isPropertyAccessExpression(v)&&ts.isIdentifier(v.expression))return refs.get(symbol(v.expression))?.specifier.endsWith('.module.css')===true;
        return ts.isStringLiteralLike(v)||ts.isNumericLiteral(v)||[ts.SyntaxKind.NullKeyword,ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword].includes(v.kind);
      }
      if(!body.statements[0].expression||!staticShell(unwrap(body.statements[0].expression))||count!==1)reject('unproven memo dispatch');
    }
    params(fn,deps);
    if(fn.parameters.length>1)reject('extra component parameters');
    const p=fn.parameters[0];
    if(p&&(p.initializer||p.dotDotDotToken))reject('unsupported component parameters');
    for(const b of p?.name.elements??[]){
      const v=b.initializer&&unwrap(b.initializer);
      if(v&&!ts.isStringLiteralLike(v)&&!ts.isNumericLiteral(v)&&
          ![ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.NullKeyword].includes(v.kind)&&
          !(ts.isIdentifier(v)&&immutable.has(symbol(v))))reject('non-constant prop default');
    }
    const wholeProps=p&&ts.isIdentifier(p.name)?p.name:undefined;
    const childrenProp=p?.name.elements?.find(b=>(b.propertyName??b.name).text==='children')?.name;
    const sourceParam=sourceFunction.get(c.name)?.parameters[0]?.name;
    if(wholeProps && sourceParam && ts.isIdentifier(sourceParam)){
      originalChecker??=bound(original).checker;
      const type=originalChecker.getTypeAtLocation(sourceParam);
      const scalar=ts.TypeFlags.StringLike|ts.TypeFlags.NumberLike|ts.TypeFlags.BigIntLike|ts.TypeFlags.BooleanLike|
        ts.TypeFlags.ESSymbolLike|ts.TypeFlags.Null|ts.TypeFlags.Undefined|ts.TypeFlags.Void;
      if((type.isUnion()?type.types:[type]).some(t=>t.flags&scalar))reject('JSX helper takes a scalar argument');
    }
    let sourceFields;
    const namedContent = new Map();
    function fieldOf(n){
      if(wholeProps&&ts.isPropertyAccessExpression(n)&&!n.questionDotToken&&ts.isIdentifier(n.expression)&&
        symbol(n.expression)===symbol(wholeProps))return n.name.text;
      if(ts.isIdentifier(n)){
        const field=p?.name.elements?.find(b=>symbol(b.name)===symbol(n));
        return (field?.propertyName??field?.name)?.text;
      }
    }
    function fieldType(name){
      if(!name)return;
      originalChecker??=bound(original).checker;
      sourceFields??=presentationFields(sourceFunction.get(c.name),originalChecker);
      return sourceFields.get(name);
    }
    const listBindings=new Set(), setters=new Map(), claimedSetters=new Set();
    let lazyDepth=0;
    function primitiveChild(n){
      if(wholeProps&&fieldType(fieldOf(n))==='scalar')return true;
      if(ts.isIdentifier(n)&&listBindings.has(symbol(n))&&dataFlow.scalar(n)||scalarDataField(n,fn,seats,symbol))return true;
      if(!sourceParam||!ts.isIdentifier(n)||!ts.isObjectBindingPattern(sourceParam))return false;
      const runtime=p?.name.elements?.find(b=>symbol(b.name)===symbol(n));
      if(!runtime)return false;
      if(seats?.has('scalar:'+(runtime.propertyName??runtime.name).text))return true;
      const binding=sourceParam.elements.find(b=>b.name.text===n.text);
      if(!binding)return false;
      originalChecker??=bound(original).checker;
      const type=originalChecker.getTypeAtLocation(binding.name);
      const primitives=ts.TypeFlags.StringLike|ts.TypeFlags.NumberLike|ts.TypeFlags.BigIntLike|ts.TypeFlags.Null|ts.TypeFlags.Undefined|ts.TypeFlags.BooleanLike;
      return (type.isUnion()?type.types:[type]).every(t=>(t.flags&primitives)!==0);
    }
    // Preserve actual field names from the source destructuring. Locals may not shadow a Svelte rune.
    const names=new Set(wholeProps?[wholeProps.text]:(p?.name.elements??[]).map(b=>b.name.text));
    const safeName=id=>{if(/^\$/.test(id)||id==='derived')reject('reserved component binding '+id);};
    for(const id of names)safeName(id);
    const classImports=new Map();
    function classInput(node){
      const n=unwrap(node);
      if(stableScalar(n))return true;
      if(ts.isArrayLiteralExpression(n))return n.elements.every(classInput);
      // clsx enumerates object values. Only data fields constructed here are
      // known not to invoke getters or enumerate a caller's proxy.
      return ts.isObjectLiteralExpression(n)&&n.properties.every(f=>{
        if(ts.isShorthandPropertyAssignment(f))return stableScalar(f.name);
        if(!ts.isPropertyAssignment(f)||!stableScalar(f.initializer))return false;
        if(ts.isComputedPropertyName(f.name))return stableScalar(f.name.expression);
        return (ts.isIdentifier(f.name)||ts.isStringLiteralLike(f.name))&&f.name.text!=='__proto__';
      });
    }
    // The original locale seat supplies a new bound translator for each revision.
    // Keep the caller's function as a reactive input; interpolations may only
    // stringify primitives so reevaluation cannot invoke user coercion.
    function localeCall(call){
      if(!translationCall(call,fn,seats,symbol))return false;
      const [key,params]=call.arguments;
      function stringKey(k){
        k=unwrap(k);
        if(ts.isStringLiteralLike(k)||ts.isIdentifier(k)&&listBindings.has(symbol(k))&&dataFlow.strings(k))return true;
        if(ts.isConditionalExpression(k))return stringKey(k.whenTrue)&&stringKey(k.whenFalse);
        if(ts.isTemplateExpression(k))return k.templateSpans.every(s=>stableScalar(s.expression));
        return false;
      }
      if(!stringKey(key))return false;
      if(!params)return true;
      return ts.isObjectLiteralExpression(params)&&params.properties.every(f=>{
        if(!ts.isPropertyAssignment(f)&&!ts.isShorthandPropertyAssignment(f))return false;
        return !ts.isComputedPropertyName(f.name)&&f.name.text!=='__proto__'&&
          (stableScalar(f.initializer??f.name)||(!lazyDepth&&scalarDataField(f.initializer??f.name,fn,seats,symbol)));
      });
    }
    const opts={css,scalars,localeCall,classCall(call,ref,descend){
      if(call.questionDotToken||!call.arguments.every(classInput))reject('unproven class argument');
      classImports.set(call.expression.text,ref.name);
      function capture(node){
        const n=unwrap(node);
        if(ts.isArrayLiteralExpression(n)){n.elements.forEach(capture);return;}
        if(ts.isObjectLiteralExpression(n)){
          for(const f of n.properties){
            if(ts.isComputedPropertyName(f.name))descend(f.name.expression);
            descend(f.initializer??f.name);
          }
          return;
        }
        descend(n);
      }
      call.arguments.forEach(capture);
    }};
    let result=fn.body,switchResult,early;
    if(ts.isBlock(fn.body)){
      const list=fn.body.statements,ret=list.at(-1);
      if(ret&&ts.isSwitchStatement(ret)&&ts.isIdentifier(ret.expression)){
        const tags=new Set(),cases=[],values=new Set();
        for(const arm of ret.caseBlock.clauses){
          const branch=arm.statements[0],choice=ts.isCaseClause(arm)?arm.expression:undefined;
          if(arm.statements.length!==1||!ts.isReturnStatement(branch)||!branch.expression||
            choice&&!ts.isStringLiteralLike(choice)&&!ts.isNumericLiteral(choice))reject('unproven render switch');
          const value=unwrap(branch.expression);
          if(!isJsxCall(value,factory))reject('unproven render switch target');
          const tag=value.arguments[0];
          if(!ts.isIdentifier(tag)&&!ts.isStringLiteralLike(tag)||tags.has(tag.getText(tree)))reject('unproven switch branch identity');
          if(choice&&values.has(choice.getText(tree))||!choice&&arm!==ret.caseBlock.clauses.at(-1))reject('duplicate or nonterminal switch case');
          tags.add(tag.getText(tree));if(choice)values.add(choice.getText(tree));cases.push({choice,value});
        }
        if(!cases.length||!cases[0].choice)reject('empty render switch');
        switchResult={input:ret.expression,cases};
      }else{
        if(!ret||!ts.isReturnStatement(ret)||!ret.expression)reject('requires final render return');
        result=ret.expression;
      }
      const preceding=list.slice(0,-1);
      if(!switchResult)early=earlyReturns(preceding,symbol);
      for(const st of early?.locals??preceding){
        if(!ts.isVariableStatement(st)||!(st.declarationList.flags&ts.NodeFlags.Const))reject('render lifetime or control flow');
        for(const d of st.declarationList.declarations){
          const state=directState(d,symbol,refs);
          if(state){
            if(state.value.text===state.setter.text||[state.value,state.setter].some(v=>names.has(v.text)))reject('duplicate state binding');
            for(const id of [state.value,state.setter]){safeName(id.text);names.add(id.text);}
            setters.set(symbol(state.setter),state);
            locals.push('let '+state.value.text+' = $state.raw('+(state.initial?safeSource(state.initial):'undefined')+');');
            // Only an owned synchronous event can invoke this dispatch. Preserve
            // React's updater argument for values supplied by JS callers.
            const next=unique('nextState');
            locals.push('function '+state.setter.text+'('+next+'){ '+state.value.text+' = typeof '+next+' === "function" ? '+next+'('+state.value.text+') : '+next+'; }');
            continue;
          }
          if(!ts.isIdentifier(d.name)||!d.initializer||names.has(d.name.text))reject('unsupported local binding');
          safeName(d.name.text);
          const opaque=ids.shape(d.initializer);
          if(opaque){
            const anchors=idAttributes(fn,symbol(d.name),symbol,factory);
            if(!anchors||opaqueIds.length)reject('opaque id escapes its DOM references');
            const token=unique('componentId');
            const literal=s=>JSON.stringify(s).replaceAll('<','\\u003c');
            locals.push('const '+token+' = $props.id();','const '+d.name.text+' = '+literal(opaque.before)+' + '+
              (opaque.clean?token+'.replace(/[^\\w-]/g, "")':token)+' + '+literal(opaque.after)+';');
            for(const [before,after] of anchors)opaqueIds.push([before+opaque.before,opaque.after+after]);
            if(opaque.wrapper)idWrappers.add(opaque.wrapper);
            names.add(d.name.text);continue;
          }
          if(snapshotSelector(d.initializer,fn,seats,symbol))selectorReads.add(d);
          else checkExpression(d.initializer,fn,deps,opts);
          declarations.push(d);
          names.add(d.name.text);locals.push('let '+d.name.text+' = $derived('+safeSource(d.initializer)+');');
        }
      }
    }
    // A keyed block can reuse rows without re-evaluating unchanged siblings.
    // Keep row expressions and short-circuit guards free of calls or getters
    // whose order or frequency could then change.
    function stableScalar(node){
      const n=unwrap(node);
      if(ts.isIdentifier(n))return primitiveChild(n)||early?.inertLocals&&early.locals.some(st=>st.declarationList.declarations.some(d=>symbol(d.name)===symbol(n)))||immutable.has(symbol(n))&&!tables.has(symbol(n))&&!collections.has(symbol(n))||(scalarGlobal.has(n.text)&&(!symbol(n)||!sourceBindings.has(n.text)&&!symbol(n).declarations?.length));
      const lookup=lookupUse(n,tables,symbol);
      if(lookup&&!lookup.table.evidence.artwork)return ts.isIdentifier(n.argumentExpression)||stableScalar(n.argumentExpression);
      if(ts.isElementAccessExpression(n)&&ts.isStringLiteralLike(n.argumentExpression)&&ts.isIdentifier(n.expression)){
        const ref=refs.get(symbol(n.expression));if(ref?.name==='default'&&/\.module\.css$/.test(ref.specifier))return true;
      }
      if(ts.isPropertyAccessExpression(n)&&dataFlow.scalar(n))return true;
      if(localeCall(n))return stableScalar(n.arguments[0]);
      if(ts.isCallExpression(n)&&!n.questionDotToken&&ts.isIdentifier(n.expression)&&refs.get(symbol(n.expression))?.classModule)
        return n.arguments.every(classInput);
      if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||ts.isBigIntLiteral(n)||
          [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(n.kind))return true;
      if(ts.isPropertyAccessExpression(n)&&ts.isIdentifier(n.expression)){
        const entry=refs.get(symbol(n.expression));
        return entry?.name==='default' && /\.module\.css$/.test(entry.specifier);
      }
      if(ts.isTemplateExpression(n))return n.templateSpans.every(s=>stableScalar(s.expression));
      if(ts.isTypeOfExpression(n)||ts.isPrefixUnaryExpression(n))return stableScalar(n.expression??n.operand);
      if(ts.isBinaryExpression(n)){
        if([ts.SyntaxKind.EqualsEqualsEqualsToken,ts.SyntaxKind.ExclamationEqualsEqualsToken].includes(n.operatorToken.kind)){
          // Strict equality never coerces its operands. Reading a lexical
          // input is safe here even when its declaration comes from a peer.
          const operand=x=>ts.isIdentifier(x)&&symbol(x)?.declarations?.every(d=>inside(d,fn))||stableScalar(x);
          return operand(n.left)&&operand(n.right);
        }
        return binary.has(n.operatorToken.getText(tree))&&stableScalar(n.left)&&stableScalar(n.right);
      }
      return ts.isConditionalExpression(n)&&stableScalar(n.condition)&&stableScalar(n.whenTrue)&&stableScalar(n.whenFalse);
    }
    const dataReference=n=>ts.isIdentifier(n)||ts.isPropertyAccessExpression(n)&&!n.questionDotToken&&dataReference(n.expression);
    const read=(n,privateInput=false)=>{
      const closedList=privateInput&&dataReference(n)&&dataFlow.lists(n);
      if(lazyDepth&&!closedList&&!stableScalar(n))reject('effectful or unproven conditional or list expression');
      checkExpression(n,fn,deps,opts);return safeSource(n);
    };
    let needsScalarText=false,scalarAttr=false,needsClass=false,childrenNamespace;
    function keyedMap(call,namespace){
      const method=call.expression,cb=call.arguments[0];
      if(call.questionDotToken||method.questionDotToken||call.arguments.length!==1||!ts.isArrowFunction(cb)||
          cb.modifiers?.length||cb.parameters.length<1||cb.parameters.length>2||
          cb.parameters.some(p=>!ts.isIdentifier(p.name)||p.dotDotDotToken||p.initializer))
        reject('unsupported map callback');
      const root=unwrap(cb.body);
      const params=cb.parameters.map(p=>p.name),roots=ts.isConditionalExpression(root)?[unwrap(root.whenTrue),unwrap(root.whenFalse)]:[root];
      const keys=new Map();
      let index;
      for(const branch of roots){
        if(!isJsxCall(branch,factory)||!ts.isStringLiteral(branch.arguments[0])&&!views.has(symbol(branch.arguments[0])))reject('list row requires a keyed native element or resolved local component');
        const attrs=branch.arguments[1],entries=ts.isObjectLiteralExpression(attrs)?
          attrs.properties.filter(f=>ts.isPropertyAssignment(f)&&f.name.text==='key'):[];
        const key=entries.length===1&&unwrap(entries[0].initializer);
        const i=key&&ts.isIdentifier(key)?params.findIndex(p=>symbol(p)===symbol(key)):-1;
        if(i<0||index!==undefined&&i!==index)reject('unproven list key');
        index=i;keys.set(branch,entries[0]);
      }
      if(roots.length===2){
        const target=b=>ts.isStringLiteral(b.arguments[0])?'dom:'+b.arguments[0].text:views.get(symbol(b.arguments[0])).target;
        if(target(roots[0])===target(roots[1]))reject('conditional row identity is unproven');
      }
      // React reconciles by the stringified key. Check each possible list,
      // including numeric/string collisions; never admit sparse or opaque data.
      function literalList(node){
        const n=unwrap(node);
        if(ts.isConditionalExpression(n)){
          if(!stableScalar(n.condition))return false;
          return literalList(n.whenTrue)&&literalList(n.whenFalse);
        }
        const arrays=dataFlow.lists(n);
        if(!arrays)return false;
        return arrays.every(list=>{
          if(index===1)return true;
          const used=new Set();
          for(const item of list.elements){
            if(!ts.isNumericLiteral(item)&&!ts.isStringLiteralLike(item))return false;
            const value=ts.isNumericLiteral(item)?String(Number(item.text)):item.text;
            if(used.has(value))return false;
            used.add(value);
          }
          return true;
        });
      }
      if(!literalList(method.expression))reject('map receiver or key uniqueness is unproven');
      checkExpression(method.expression,fn,deps,opts);
      for(const p of params){safeName(p.text);listBindings.add(symbol(p));}
      lazyDepth++;
      try{
        const body=roots.length===1?render(root,namespace,keys.get(root)):
          '{#if '+read(root.condition)+'}'+render(roots[0],namespace,keys.get(roots[0]))+
          '{:else}'+render(roots[1],namespace,keys.get(roots[1]))+'{/if}';
        const key=params[index];
        return '{#each '+safeSource(method.expression)+' as '+params.map(p=>p.text).join(', ')+' ("" + '+key.text+')}'+body+'{/each}';
      }finally{lazyDepth--;for(const p of params)listBindings.delete(symbol(p));}
    }
    function render(n,namespace,rowKey,anchor){
      n=unwrap(n);
      if(n.kind===ts.SyntaxKind.NullKeyword || n.kind===ts.SyntaxKind.FalseKeyword || n.kind===ts.SyntaxKind.TrueKeyword)return '';
      if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n))return '{'+JSON.stringify(n.text).replaceAll('<','\\u003c')+'}';
      if(ts.isConditionalExpression(n)){
        if(namespace==='svg'){
          const leaf=staticSvgChoice(n,{unwrap,jsx:value=>isJsxCall(value,factory),tags:svg,attributes:svgAttrs,attributeName:svgAttributeName,read});
          if(leaf)return leaf;
        }
        if(lazyDepth){
          if(stableScalar(n)){needsScalarText=true;return '{'+scalarHelper+'('+read(n)+')}';}
          const empty=branch=>[ts.SyntaxKind.NullKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.TrueKeyword].includes(unwrap(branch).kind);
          // React can retain a native node between two element branches of the
          // same type; switching Svelte if-blocks would recreate that node.
          if(!empty(n.whenTrue)&&!empty(n.whenFalse))reject('conditional row identity is unproven');
        }
        return '{#if '+read(n.condition)+'}'+render(n.whenTrue,namespace)+'{:else}'+render(n.whenFalse,namespace)+'{/if}';
      }
      if(ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken&&isJsxCall(unwrap(n.right),factory)){
        if(!stableScalar(n.left))reject('unproven short-circuit operand');
        const left=read(n.left);
        let right;
        lazyDepth++;
        try{right=render(n.right,namespace);}finally{lazyDepth--;}
        // A false branch may still render 0, -0, 0n or the empty string.
        // The one-entry block binds the actual operand once per evaluation.
        const value=unique('guardValue');needsScalarText=true;
        return '{#each ['+left+'] as '+value+'}{#if '+value+'}'+right+'{:else}{'+scalarHelper+'('+value+')}{/if}{/each}';
      }
      if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)&&n.expression.name.text==='map')return keyedMap(n,namespace);
      const outlet=slotTarget(n,fn,seats,symbol);
      if(outlet){
        if(namespace!=='html'||lazyDepth)reject('unproven slot placement');
        // Factory local overrides are component identities, not child markup.
        // Capture the exact projected local binding in the factory selection.
        for(const [i,arg] of n.arguments.entries()){
          if(i===2&&ts.isObjectLiteralExpression(arg)){
            for(const option of arg.properties){
              if(option.name.text!=='slots'){checkExpression(option.initializer??option.name,fn,deps,opts);continue;}
              for(const sel of option.initializer.properties){
                const view=views.get(symbol(sel.initializer));
                if(!view)reject('unprojected factory local '+sel.initializer.text);
                links.set(sel.initializer.text,view.target);
              }
            }
          }else if(i===1&&ts.isObjectLiteralExpression(arg)){
            for(const field of arg.properties){
              if(!ts.isPropertyAssignment(field)&&!ts.isShorthandPropertyAssignment(field)||ts.isComputedPropertyName(field.name))reject('unproven slot owner');
              const value=field.initializer??field.name;
              if(ts.isIdentifier(value)&&deferred.has(symbol(value))){deps.add(symbol(value));continue;}
              checkExpression(value,fn,deps,opts);
            }
          }else checkExpression(arg,fn,deps,opts);
        }
        if(!outlets.has(outlet))outlets.set(outlet,unique('HostOutlet'));
        const name=outlets.get(outlet);
        links.set(name,outlet);
        return '<'+name+' request={'+safeSource(n)+'}/>';
      }
      if(!isJsxCall(n,factory)){
        // Do not coerce arbitrary ReactNode props, elements or arrays to text.
        if(ts.isIdentifier(n)&&childrenProp&&symbol(n)===symbol(childrenProp)){
          if(childrenNamespace&&childrenNamespace!==namespace)reject('children span multiple namespaces');
          childrenNamespace=namespace;return '{@render '+contentSnippet+'('+read(n)+')}';
        }
        const lookup=lookupUse(n,tables,symbol);
        if(lookup?.table.evidence.artwork){
          if(!ts.isIdentifier(n.argumentExpression)&&!stableScalar(n.argumentExpression))reject('unproven artwork lookup key');
          const rootName=value=>{
            const [tag,attrs,...children]=value.arguments;
            if(ts.isStringLiteral(tag))return tag.text;
            if(children.length===1&&isJsxCall(children[0],factory))return rootName(children[0]);
          };
          const seen=new Set(),selected=unique('artworkKey');
          const branches=[...lookup.keys].map((key,i)=>{
            const value=lookup.table.entries.get(key),root=rootName(value);
            if(lookup.keys.size>1&&(!root||seen.has(root)))reject('unproven artwork branch identity');
            seen.add(root);
            return (i?'{:else if ':'{#if ')+selected+' === '+JSON.stringify(key).replaceAll('<','\\u003c')+'}'+render(value,namespace);
          }).join('');
          return '{#each ['+read(n.argumentExpression)+'] as '+selected+'}'+branches+'{/if}{/each}';
        }
        if(lookup&&!lookup.table.evidence.artwork){
          if(!ts.isIdentifier(n.argumentExpression)&&!stableScalar(n.argumentExpression))reject('unproven scalar lookup key');
          needsScalarText=true;return '{'+scalarHelper+'('+read(n)+')}';}
        const field=fieldOf(n);
        if(fieldType(field)==='content'){
          if(field==='children'){
            if(childrenNamespace&&childrenNamespace!==namespace)reject('children span multiple namespaces');
            childrenNamespace=namespace;
          }else{
            if(namedContent.has(field)&&namedContent.get(field)!==namespace)reject('content spans multiple namespaces');
            namedContent.set(field,namespace);
          }
          checkExpression(n,fn,deps,opts);
          return '{@render '+contentSnippet+'('+safeSource(n)+')}';
        }
        if(localeCall(n))return '{'+read(n)+'}';
        if(primitiveChild(n)){needsScalarText=true;return '{'+scalarHelper+'('+read(n)+')}';}
        if(ts.isTemplateExpression(n)||ts.isTypeOfExpression(n))return '{'+read(n)+'}';
        reject('unproven render child '+ts.SyntaxKind[n.kind]);
      }
      const [tag,attributes,...children]=n.arguments;
      if(ts.isIdentifier(tag)&&tag.text===fragment && attributes.kind===ts.SyntaxKind.NullKeyword)return children.map(v=>render(v,namespace)).join('');
      let name,dom=false,ns=namespace,local,contract;
      if(ts.isStringLiteral(tag)){
        name=tag.text;dom=true;
        if(name==='svg')ns='svg';
        if(!(ns==='svg'?svg:html).has(name))reject('unsupported intrinsic '+name);
      }else if(ts.isIdentifier(tag)){
        name=tag.text;const id=symbol(tag),imp=refs.get(id);local=views.get(id);
        const resolved=imp&&!imp.annotated&&resolveComponent?.(path,imp.specifier,imp.name);
        contract=local??(typeof resolved==='object'&&resolved);
        if(lazyDepth&&!contract?.passive&&(!local||local.hasOwnedState||local.opaqueIds.length||local.links.length&&!local.localOnly))
          reject('conditional or list component lifecycle requires its owner');
        for(const pattern of contract?.opaqueIds??[])nestedIds.set(JSON.stringify(pattern),pattern);
        const target=contract?.target??resolved;
        if(!generatedFile(target,/\.svelte$/))reject('component binding '+name);
        links.set(name,target);
      }else reject('dynamic JSX tag');
      const props=[],seated=[];
      let childKey;
      if(attributes.kind!==ts.SyntaxKind.NullKeyword){
        const ownSpread=node=>!dom&&local&&wholeProps&&ts.isIdentifier(node)&&symbol(node)===symbol(wholeProps);
        if(ownSpread(attributes))props.push('{...'+read(attributes)+'}');
        else if(!ts.isObjectLiteralExpression(attributes))reject('spread JSX props');
        const seen=new Set();
        for(const field of attributes.properties??[]){
          if(field===rowKey)continue;
          if(ts.isSpreadAssignment(field)&&ownSpread(field.expression)){props.push('{...'+read(field.expression)+'}');continue;}
          if(!ts.isPropertyAssignment(field)||(!ts.isStringLiteral(field.name)&&!ts.isIdentifier(field.name)))reject('spread or computed JSX prop');
          const key=field.name.text,value=unwrap(field.initializer);
          if(dom&&ns==='html'&&key==='style'&&ts.isConditionalExpression(value)){
            // A single optional string-valued style is equivalent to assigning
            // its CSS property directly. Keep numeric styles (React's implicit
            // px), DOM property names and priority-sensitive values separate.
            const test=value.condition,object=value.whenFalse;
            const f=ts.isObjectLiteralExpression(object)&&object.properties.length===1&&object.properties[0];
            const source=f&&(ts.isPropertyAssignment(f)?f.initializer:ts.isShorthandPropertyAssignment(f)?f.name:undefined);
            const p=source&&ts.isIdentifier(source)&&sourceParam?.elements?.find(b=>b.name.text===source.text);
            if(!f||!ts.isIdentifier(f.name)||!['width','height','minWidth','minHeight','maxWidth','maxHeight'].includes(f.name.text)||
               !p||!dataFlow.safeLength(source)||!ts.isBinaryExpression(test)||
               test.operatorToken.kind!==ts.SyntaxKind.EqualsEqualsEqualsToken||!ts.isIdentifier(test.left)||symbol(test.left)!==symbol(source)||
               !ts.isIdentifier(test.right)||test.right.text!=='undefined'||symbol(test.right)?.declarations?.length||
               !ts.isIdentifier(value.whenTrue)||value.whenTrue.text!=='undefined'||symbol(value.whenTrue)?.declarations?.length||seen.has(key))reject('unsupported conditional style');
            originalChecker??=bound(original).checker;
            const type=originalChecker.getTypeAtLocation(p.name);
            if(!(type.isUnion()?type.types:[type]).every(t=>(t.flags&(ts.TypeFlags.StringLike|ts.TypeFlags.Undefined))!==0))reject('unsupported conditional style value');
            seen.add(key);props.push('style:'+f.name.text.replace(/[A-Z]/g,x=>'-'+x.toLowerCase())+'={'+read(source)+'}');
            continue;
          }
          if(dom&&ns==='html'&&key==='style'&&ts.isObjectLiteralExpression(value)){
            if(seen.has(key))reject('duplicate style');
            seen.add(key);
            const fields=new Set();
            for(const item of value.properties){
              if(!ts.isPropertyAssignment(item)||!ts.isIdentifier(item.name)||!ts.isStringLiteralLike(item.initializer)||
                !literalStyles.has(item.name.text)||/[!;{}<>\\]|\/\*/.test(item.initializer.text)||fields.has(item.name.text))reject('unsupported literal style');
              fields.add(item.name.text);
              const prop=item.name.text.replace(/[A-Z]/g,x=>'-'+x.toLowerCase()).replace(/^ms-/,'-ms-');
              props.push('style:'+prop+'={'+JSON.stringify(item.initializer.text).replaceAll('<','\\u003c')+'}');
            }
            continue;
          }
          if(key==='key'&&!dom&&local&&!seen.has(key)&&attributes.properties[0]===field&&ts.isIdentifier(value)){
            const originalBinding=sourceParam&&ts.isObjectBindingPattern(sourceParam)&&sourceParam.elements.find(b=>b.name.text===value.text);
            const field=fieldOf(value);
            if(!field||!originalBinding)reject('unproven component remount key');
            originalChecker??=bound(original).checker;
            const type=originalChecker.getTypeAtLocation(originalBinding.name);
            if(!(type.flags&ts.TypeFlags.StringLike))reject('unproven component remount key');
            childKey=read(value);seen.add(key);continue;
          }
          if(dom&&ns==='html'&&name==='img'&&['onLoad','onError'].includes(key)&&!seen.has(key)){
            const prop=node=>!!fieldOf(node)||!!wholeProps&&ts.isIdentifier(node)&&symbol(node)===symbol(wholeProps);
            const handler=noEventArgument(value,{symbol,prop,setters,claimed:claimedSetters,safeSource,unique,locals});
            if(!handler)reject('unproven image event handler');
            seen.add(key);props.push(key.toLowerCase()+'={'+handler+'}');continue;
          }
          if(contract?.namedContent&&Object.hasOwn(contract.namedContent,key)&&isJsxCall(value,factory)&&
            !seen.has(key)&&key!=='children'&&!key.startsWith('on')&&!key.startsWith('$')){
            const snippet=unique('contentSlot');
            lazyDepth++;
            try{seated.push('{#snippet '+snippet+'()}'+render(value,contract.namedContent[key])+'{/snippet}');}
            finally{lazyDepth--;}
            seen.add(key);props.push(key+'={'+snippet+'}');continue;
          }
          if(contract?.props&&!contract.props.includes(key))reject('unproven component prop '+name+'.'+key);
          if(contract?.primitiveProps&&!contract.primitiveProps.includes(key)&&!stableScalar(value))
            reject('unproven component value '+name+'.'+key);
          if(anchor&&key==='aria-describedby')reject('anchor description requires event composition');
          if(key==='key'||key==='ref'||key==='children'||key.startsWith('on')||key.startsWith('$')||seen.has(key))reject('unsupported JSX prop '+key);
          seen.add(key);
          let dest=key;
          if(dom){
            if(!(ns==='svg'?svgAttrs:htmlAttrs).has(key)&&!(ns==='html'&&name==='img'&&['draggable','loading','decoding','referrerPolicy'].includes(key))&&!/^(?:aria|data)-[a-z][a-z0-9-]*$/.test(key))reject('unsupported intrinsic attribute '+key);
            dest=key==='className'?'class':key==='tabIndex'?'tabindex':key==='referrerPolicy'?'referrerpolicy':ns==='svg'?svgAttributeName(key):key;
          }
          if(dom&&key==='src'&&ts.isStringLiteralLike(value)&&!value.text)continue;
          if(dom&&key==='className'&&(!ts.isStringLiteralLike(value)||!value.text)){
            scalarAttr=true;needsClass=true;
            props.push('{...'+classHelper+'('+attrHelper+'("className", '+read(value)+'))}');
          }else if(ts.isStringLiteralLike(value))props.push(dest+'={'+JSON.stringify(value.text).replaceAll('<','\\u003c')+'}');
          else if(ts.isNumericLiteral(value))props.push(dest+'={'+read(value)+'}');
          else{
            const expr=read(value,!!local);
            if(!dom)props.push(dest+'={'+expr+'}');
            else{
              scalarAttr=true;
              props.push(dest+'={'+attrHelper+'('+JSON.stringify(key)+', '+expr+')}');
            }
          }
        }
      }
      if(anchor)props.push('use:'+anchor.attach,'{...'+anchor.events+'({})}');
      const open='<'+[name,...props].join(' ');
      if(contract?.anchor){
        const child=children.length===1&&unwrap(children[0]);
        if(!child||!isJsxCall(child,factory)||!ts.isStringLiteral(child.arguments[0]))reject('requires one native anchor for '+name);
        const attach=unique('attachAnchor'),events=unique('anchorEvents');
        return open+'>{#snippet children('+attach+', '+events+')}'+render(child,ns,undefined,{attach,events})+'{/snippet}</'+name+'>';
      }
      if(!dom&&children.length&&!contract?.childrenNamespace)reject('unprojected component children');
      if(dom&&name==='img'){if(children.length)reject('void with children');return open+' />';}
      const element=open+'>'+children.map(v=>render(v,contract?.childrenNamespace??(dom&&name==='foreignObject'?'html':ns))).join('')+'</'+name+'>';
      const body=seated.length?'{#each [0] as '+unique('contentScope')+'}'+seated.join('')+element+'{/each}':element;
      return childKey?'{#key '+childKey+'}'+body+'{/key}':body;
    }
    if(setters.size){
      if(!result||switchResult)reject('unproven stateful branch identity');
      const top=unwrap(result),branchTag=branch=>{
        const value=unwrap(branch);
        if(!isJsxCall(value,factory))return;
        const tag=value.arguments[0];
        if(ts.isStringLiteral(tag))return 'dom:'+tag.text;
        if(ts.isIdentifier(tag)){
          const ref=refs.get(symbol(tag)),view=views.get(symbol(tag))??(ref&&resolveComponent?.(path,ref.specifier,ref.name));
          return typeof view==='string'?view:view?.target;
        }
      };
      if(setters.size!==1||declarations.length||opaqueIds.length)
        reject('unproven stateful branch identity');
      if(ts.isConditionalExpression(top)){
        const branches=[branchTag(top.whenTrue),branchTag(top.whenFalse)];
        if(!branches.includes('dom:img')||branches.some(tag=>!tag)||branches[0]===branches[1])reject('unproven stateful branch identity');
      }else if(!isJsxCall(top,factory)||!ts.isStringLiteral(top.arguments[0]))reject('unproven stateful branch identity');
    }
    let markup;
    if(early){
      if(setters.size||selectorReads.size||opaqueIds.length)reject('hook in early render branches');
      if(!early.inertLocals)reject('unproven early local evaluation');
      const values=[...early.guards.map(g=>g.value),result],types=new Set();
      for(const expression of values){
        const value=unwrap(expression);
        if([ts.SyntaxKind.NullKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.TrueKeyword].includes(value.kind))continue;
        if(!isJsxCall(value,factory))reject('unproven early branch root');
        const tag=value.arguments[0];
        const ref=ts.isIdentifier(tag)&&refs.get(symbol(tag));
        const child=ts.isIdentifier(tag)&&(views.get(symbol(tag))??(ref&&resolveComponent?.(path,ref.specifier,ref.name)));
        const identity=ts.isStringLiteral(tag)?'dom:'+tag.text:typeof child==='string'?child:child?.target;
        if(!identity||types.has(identity))reject('unproven early branch identity');
        types.add(identity);
      }
      lazyDepth++;
      try{markup=early.guards.map(({condition,value},i)=>{
        if(!stableScalar(condition))reject('unproven early return test');
        return (i?'{:else if ':'{#if ')+read(condition)+'}'+render(value,'html');
      }).join('')+'{:else}'+render(result,'html')+'{/if}';}finally{lazyDepth--;}
    }else if(switchResult){
      const selected=unique('switchValue'),targets=new Set();
      const branches=switchResult.cases.map(({choice,value},i)=>{
        const body=render(value,'html'),tag=value.arguments[0];
        const type=ts.isIdentifier(tag)?links.get(tag.text):tag.text;
        if(!type||targets.has(type))reject('unproven switch branch identity');
        targets.add(type);
        return (choice?(i?'{:else if ':'{#if ')+selected+' === '+read(choice)+'}':'{:else}')+body;
      });
      markup='{#each ['+read(switchResult.input)+'] as '+selected+'}'+branches.join('')+'{/if}{/each}';
    }else markup=render(result,'html');
    if(setters.size){
      function ensureOwned(node){
        if(ts.isIdentifier(node)&&setters.has(symbol(node))&&node!==setters.get(symbol(node)).setter&&!claimedSetters.has(node))
          reject('state setter escapes its native event');
        ts.forEachChild(node,ensureOwned);
      }
      ensureOwned(fn.body);
      if(selectorReads.size||new Set([...claimedSetters].map(symbol)).size!==setters.size)reject('unproven state dispatch');
    }
    if(!markup.includes('<'))reject('no JSX element');
    const target=dir+c.name+'.svelte',imports=[];
    const relative=target=>{const r=posix.relative(dir,target);return r.startsWith('.')?r:'./'+r;};
    for(const {local} of runtimeImports){
      if(css.has(local))imports.push('import '+local+' from '+JSON.stringify(relative('app/src/ported/'+css.get(local)))+';');
      if(classImports.has(local))imports.push('import { '+classImports.get(local)+' as '+local+' } from "clsx";');
    }
    for(const [id,target] of links)imports.push('import '+id+' from '+JSON.stringify(relative(target))+';');
    for(const [id,{target,name}] of scalars)imports.push('import { '+name+' as '+id+' } from '+JSON.stringify(relative(target))+';');
    const required=[...deps].map(id=>valuesById.get(id).name);
    if(required.length)imports.push('import { '+required.join(', ')+' } from "./values.js";');
    // The spread serializes class="" on the server. In the browser Svelte
    // removes empty classes; the attachment restores an explicitly empty class.
    if(needsClass)imports.push('import {createAttachmentKey as '+attachmentKey+'} from "svelte/attachments";',
      'const '+classKey+' = '+attachmentKey+'();',
      'function '+emptyClass+'(node){node.setAttribute("class", "");}',
      'function '+classHelper+'(value){return {class: value, ['+classKey+']: value === "" ? '+emptyClass+' : undefined};}');
    // DOM boolean and empty URL handling differs between Svelte's attribute writer and React.
    if(scalarAttr)imports.push('function '+attrHelper+'(name,value){\n  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;\n  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;\n  if(name==="src" && value==="") return undefined;\n  return String(value);\n}');
    if(needsScalarText)imports.push('function '+scalarHelper+'(value){return value == null || typeof value === "boolean" ? "" : value;}');
    if(selectorReads.size){
      if(opaqueIds.length||!outlets.size||!ts.isBlock(fn.body)||switchResult)reject('unproven selector occurrence');
      // These host hooks read an observable in a Svelte reactive computation.
      // Keep their eager straight-line reads together, even if an individual
      // selected value is used only in a later short-circuited expression.
      const frame=unique('selectionFrame');
      const all=declarations.map(d=>d.name.text);
      markup='{#each ['+frame+'] as '+unique('currentFrame')+'}'+markup+'{/each}';
      locals.splice(0,locals.length,'let '+frame+' = $derived.by(() => {',
        '  if (!$effect.tracking()) throw Error("Missing getServerSnapshot, which is required for server-rendered content. Will revert to client rendering.");',
        ...declarations.map(d=>'  const '+d.name.text+' = '+safeSource(d.initializer)+';'),
        '  return {'+all.join(', ')+'};','});','let {'+all.join(', ')+'} = $derived('+frame+');');
    }
    if(p)locals.unshift('let '+safeSource(p.name)+' = $props();');
    for(const pattern of opaqueIds)nestedIds.set(JSON.stringify(pattern),pattern);
    return {name:c.name,target,public:!!exported(c.s),hasOwnedState:!!setters.size,deps,idWrappers,localOnly:!setters.size&&!outlets.size&&!selectorReads.size&&[...links.keys()].every(name=>[...views.values()].some(v=>v.name===name&&v.localOnly)),opaqueIds:[...nestedIds.values()],styles:[...css.values()],childrenNamespace,namedContent:Object.fromEntries(namedContent),links:[...links.values()],code:['<script>',...imports,...locals,'</script>',childrenNamespace||namedContent.size?renderValue.replaceAll('renderValue',contentSnippet):'',markup,''].join('\n')};
  }
  do{
    more=false;
    for(const c of visual.filter(c=>!views.has(c.id))){
      try{const view=lower(c);views.set(c.id,view);more=true;}
      catch(error){if(!(error instanceof ProjectionFailure))throw error;c.diagnostic=error.message;}
    }
  }while(more);
  const visibleValues=new Set([...valuesById].filter(([,row])=>row.public).map(([id])=>id));
  for(const view of views.values())for(const id of view.deps)visibleValues.add(id);
  for(const id of visibleValues)for(const dep of valuesById.get(id)?.deps??[])visibleValues.add(dep);
  const privateValues=new Set();
  if(includePrivateCalls){
    const roots=privateCallRoots(tree,{functions:new Map([...helpers,...deferred]),symbol,checker});
    for(const id of roots)if(!visibleValues.has(id))privateValues.add(id);
    for(const id of privateValues)for(const dep of valuesById.get(id).deps??[])if(!visibleValues.has(dep))privateValues.add(dep);
  }
  const ordered=ids=>[...ids].map(id=>valuesById.get(id)).sort((a,b)=>a.d.getStart(tree)-b.d.getStart(tree));
  const values=ordered(visibleValues),privateCalls=ordered(privateValues);
  function emitValues(name,rows,imports=[]){
    const neededStyles=new Map(rows.flatMap(v=>[...(tableStyles.get(v.id)??[])]));
    const styles=new Map(runtimeImports.filter(row=>neededStyles.has(row.local)).map(row=>[row.local,neededStyles.get(row.local)]));
    if(rows.length)output.set(dir+name,[...imports,...[...styles].map(([local,style])=>
      'import '+local+' from '+JSON.stringify(posix.relative(dir,'app/src/ported/'+style))+';\n')].join('')+
      rows.map(v=>'export '+v.text).join('\n\n')+'\n');
    return styles;
  }
  const valueStyles=emitValues('values.js',values);
  if(privateCalls.length){
    const shared=ordered(new Set(privateCalls.flatMap(r=>[...r.deps??[]].filter(id=>visibleValues.has(id)))));
    emitValues('private-calls.js',privateCalls,shared.length?['import { '+shared.map(v=>v.name).join(', ')+' } from "./values.js";\n']:[]);
  }
  for(const view of views.values())output.set(view.target,view.code);
  const usedIdWrappers=new Set([...views.values()].flatMap(v=>[...v.idWrappers]));
  for(const c of candidates)if(!views.has(c.id)&&!valuesById.has(c.id)&&!usedIdWrappers.has(c.id))diagnostics.push(c.name+': '+c.diagnostic);
  for(const st of unsupported)diagnostics.push('unprojected '+ts.SyntaxKind[st.kind]);
  // Facades for source modules with missing public types or module initialization must
  // remain partial. An erased import alone carries no runtime initialization.
  const publicTypes=visual.some(c=>c.memo&&exported(c.s))||original.statements.some(s=>
    ts.isModuleDeclaration(s)||ts.isExportDeclaration(s)||exported(s)&&
      (ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s)||ts.isFunctionDeclaration(s)&&(s.type||s.parameters.length||s.typeParameters)||
        ts.isVariableStatement(s)&&s.declarationList.declarations.some(d=>d.type||d.initializer&&ts.isArrowFunction(d.initializer))));
  const components=[...views.values()].map(({name,target,public:published,links,childrenNamespace,namedContent,opaqueIds})=>({name,target,public:published,links,...(Object.keys(namedContent).length&&{namedContent}),...(childrenNamespace&&{childrenNamespace}),...(opaqueIds.length&&{opaqueIds})}));
  const liveStyles=new Set([...valueStyles.values(),...[...views.values()].flatMap(v=>v.styles)]);
  const moduleImports=tree.statements.filter(ts.isImportDeclaration);
  const initializers=[];
  const originalInitialization=moduleImports.every(s=>{
    if(!s.attributes&&s.moduleSpecifier.text==='react'&&!s.importClause?.name&&s.importClause?.namedBindings&&
      ts.isNamedImports(s.importClause.namedBindings)&&s.importClause.namedBindings.elements.length&&
      s.importClause.namedBindings.elements.every(e=>(e.propertyName??e.name).text==='useId'||(e.propertyName??e.name).text==='useState'&&visual.some(c=>views.get(c.id)?.hasOwnedState)||
        (e.propertyName??e.name).text==='memo'&&visual.some(c=>c.memo&&views.has(c.id))))return true;
    if(classModule(s)){initializers.push('clsx');return true;}
    const style=posix.normalize(posix.join(posix.dirname(path),s.moduleSpecifier.text));
    if(s.importClause?.name&&!s.importClause.namedBindings&&liveStyles.has(style)){
      initializers.push(posix.relative(dir,'app/src/ported/'+style));return true;
    }
    if(s.attributes||!resolveInitialization)return false;
    const paths=resolveInitialization(path,s.moduleSpecifier.text,s);
    if(!Array.isArray(paths)||!paths.every(p=>generatedFile(p,/\.[cm]?[jt]s$/)&&!/\.d\.[cm]?ts$/.test(p)))return false;
    for(const p of paths){const rel=posix.relative(dir,p);initializers.push(rel.startsWith('.')?rel:'./'+rel);}
    return true;
  });
  if(!originalInitialization)diagnostics.push('original runtime imports require their module initialization');
  if([...valuesById.values()].some(v=>!visibleValues.has(v.id)))diagnostics.push('unprojected private declarations');
  const fixtureTypes=new Map();
  const declarations=!diagnostics.length&&(componentDeclarations(original,components,dir,unique('ProjectedComponent'),
    (spec,name)=>resolveType?.(path,spec,name),fixtureTypes,new Set(values.filter(v=>v.public&&!immutable.has(v.id)).map(v=>v.name)),reactNodeTypes)||slotComponentSurface(original,components,dir,slotEvidence,fixtureTypes));
  if(publicTypes&&!declarations)diagnostics.push('public type surface or module augmentation requires its original owner');
  const whole=!diagnostics.length&&components.some(v=>v.public);
  const contracts=new Map();
  if(fixtureTypes.size)originalChecker=bound(original,fixtureTypes).checker;
  for(const v of components){
    const param=sourceFunction.get(v.name)?.parameters[0];
    let props=[];
    if(param&&ts.isObjectBindingPattern(param.name))props=param.name.elements.map(b=>(b.propertyName??b.name).text);
    else if(param?.type){
      originalChecker??=bound(original).checker;
      const type=originalChecker.getTypeFromTypeNode(param.type);
      if(!(type.flags&(ts.TypeFlags.Any|ts.TypeFlags.Unknown)))props=originalChecker.getPropertiesOfType(type).map(p=>p.name);
    }
    contracts.set(v.name,{target:v.target,props,...(v.namedContent&&{namedContent:v.namedContent}),...(v.childrenNamespace&&{childrenNamespace:v.childrenNamespace}),...(v.opaqueIds&&{opaqueIds:v.opaqueIds})});
  }
  const publishedValues=values.filter(v=>v.public).map(v=>v.name);
  if(whole){
    for(const [path,code] of declarations||[])output.set(path,code);
    const exports=components.filter(v=>v.public).map(v=>'export {default as '+v.name+'} from "./'+v.name+'.svelte";');
    exports.unshift(...initializers.map(target=>'import '+JSON.stringify(target)+';'));
    if(publishedValues.length)exports.push('export { '+publishedValues.join(', ')+' } from "./values.js";');
    output.set(dir+'index.js',exports.join('\n')+'\n');
  }
  return {components,values:[...values,...privateCalls].map(v=>({name:v.name,public:!!v.public,kind:immutable.has(v.id)?'constant':'function',
    ...(deferred.has(v.id)?{callOnly:true}:{}),target:dir+(privateValues.has(v.id)?'private-calls.js':'values.js')})),
    output,whole,erasedImports,diagnostics,contracts,fixtureTypes,importsClsx:moduleImports.some(classModule)};
}
