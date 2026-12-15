import ts from 'typescript';
import {createHash} from 'node:crypto';
import {nativeStringComparisons} from './native-string-comparisons.mjs';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {units} from './language.mjs';

const id=s=>/^[A-Za-z_][A-Za-z_0-9]*$/.test(s);
const rawHash=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
const text=s=>'&['+units(s).join(',')+']';
export function lookupInput(path){
  return /^(?:apps\/(?:desktop|desktop-host|desktop-publisher|plugin-market-generator)|packages\/(?:api|attachment|boot|client|compaction|context|deliverables|document|fs|goal|host|llm|preset|session|session-query|skill|storage|util|workspace)\/[^/]+)\/src\/.*\.ts$/.test(path)&&!path.endsWith('.d.ts');
}
const peel=n=>{while(n&&(ts.isAsExpression(n)||ts.isParenthesizedExpression(n)||ts.isSatisfiesExpression(n)))n=n.expression;return n;};
function table(node,checker){
  const n=peel(node);
  if(!n)return;
  let kind,items;
  if(ts.isArrayLiteralExpression(n)){kind='Array';items=n.elements;}
  else if(ts.isNewExpression(n)&&ts.isIdentifier(n.expression)&&!checker.getSymbolAtLocation(n.expression)?.declarations?.length&&
      ['Map','Set'].includes(n.expression.text)&&n.arguments?.length===1){
    const list=peel(n.arguments[0]);if(!ts.isArrayLiteralExpression(list))return;
    kind=n.expression.text;items=list.elements;
  }else return;
  if(!items.length)return;
  const entries=new Map();
  for(const raw of items){
    const item=peel(raw);
    if(kind==='Map'){
      if(!ts.isArrayLiteralExpression(item)||item.elements.length!==2||!item.elements.every(ts.isStringLiteralLike))return;
      entries.set(item.elements[0].text,item.elements[1].text);
    }else{
      if(!ts.isStringLiteralLike(item))return;
      entries.set(item.text,null);
    }
  }
  return {kind,entries:[...entries]};
}
function moduleLookups(path,file){
  if(!file.statements.some(stmt=>ts.isVariableStatement(stmt)&&!stmt.modifiers?.length&&
      (stmt.declarationList.flags&ts.NodeFlags.Const)&&stmt.declarationList.declarations.some(d=>{
        const n=peel(d.initializer);
        return n&&(ts.isArrayLiteralExpression(n)||ts.isNewExpression(n));
      })))return [];
  const checker=preloadChecker(new Map([[path,file]])),known=new Map();
  for(const stmt of file.statements){
    if(!ts.isVariableStatement(stmt)||stmt.modifiers?.length||!(stmt.declarationList.flags&ts.NodeFlags.Const))continue;
    for(const d of stmt.declarationList.declarations){
      if(!ts.isIdentifier(d.name)||!id(d.name.text)||!d.initializer)continue;
      const sym=checker.getSymbolAtLocation(d.name);
      if(sym?.declarations?.length!==1)continue;
      const shape=table(d.initializer,checker);
      if(shape)known.set(sym,{name:d.name.text,range:[d.getStart(),d.end],...shape,reads:[]});
    }
  }
  if(!known.size)return [];
  let dynamic=false;
  function visit(node){
    if(ts.isTypeNode(node))return;
    if(ts.isWithStatement(node)||ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==='eval')dynamic=true;
    if(ts.isIdentifier(node)){
      const p=node.parent;
      let sym=checker.getSymbolAtLocation(node);
      if(ts.isShorthandPropertyAssignment(p)&&p.name===node)sym=checker.getShorthandAssignmentValueSymbol(p);
      if(ts.isExportSpecifier(p)&&(p.propertyName??p.name)===node)sym=checker.getExportSpecifierLocalTargetSymbol(p);
      const item=known.get(sym);
      if(item&&sym.declarations[0].name!==node){
        const call=p.parent;
        const ok=ts.isPropertyAccessExpression(p)&&p.expression===node&&!p.questionDotToken&&ts.isCallExpression(call)&&
          call.expression===p&&!call.questionDotToken&&call.arguments.length===1&&!ts.isSpreadElement(call.arguments[0])&&
          (item.kind==='Map'?['has','get'].includes(p.name.text):p.name.text===(item.kind==='Set'?'has':'includes'));
        if(!ok)known.delete(sym);
        else item.reads.push({method:p.name.text,range:[call.getStart(),call.end],argument:[call.arguments[0].getStart(),call.arguments[0].end]});
      }
    }
    ts.forEachChild(node,visit);
  }
  visit(file);
  return dynamic?[]:[...known.values()].filter(t=>t.reads.length);
}
// At an inline call the dense, fresh array is inaccessible to the argument.
// The generated function consumes the already evaluated JS argument. None
// denotes every non-string value, which SameValueZero never coerces to text.
function inlineLookups(file){
  const tables=[];
  let observesPrototype=false;
  function visit(node){
    if(ts.isTypeNode(node)||node.modifiers?.some(m=>m.kind===ts.SyntaxKind.DeclareKeyword))return;
    if(ts.isWithStatement(node)||ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==='eval')observesPrototype=true;
    if(ts.isPropertyAccessExpression(node)||ts.isElementAccessExpression(node)){
      const property=ts.isPropertyAccessExpression(node)?node.name.text:
        ts.isStringLiteralLike(node.argumentExpression)?node.argumentExpression.text:undefined;
      const receiver=peel(node.expression);
      if(property==='prototype'&&(ts.isIdentifier(receiver)&&receiver.text==='Array'||
          ts.isPropertyAccessExpression(receiver)&&receiver.name.text==='Array')||
          ['__proto__','getPrototypeOf'].includes(property))observesPrototype=true;
    }
    if(ts.isCallExpression(node)&&!node.questionDotToken&&node.arguments.length===1&&!ts.isSpreadElement(node.arguments[0])){
      const prop=node.expression;
      if(ts.isPropertyAccessExpression(prop)&&!prop.questionDotToken&&prop.name.text==='includes'){
        const arr=peel(prop.expression);
        if(ts.isArrayLiteralExpression(arr)&&arr.elements.every(e=>ts.isStringLiteralLike(peel(e)))){
          const pos=node.getStart(file),arg=node.arguments[0];
          tables.push({name:'@includes:'+pos,symbol:'includes_at_'+pos,kind:'Array',inline:true,
            range:[arr.getStart(file),arr.end],entries:[...new Set(arr.elements.map(e=>peel(e).text))].map(s=>[s,null]),
            reads:[{method:'includes',range:[pos,node.end],argument:[arg.getStart(file),arg.end]}]});
        }
      }
    }
    ts.forEachChild(node,visit);
  }
  visit(file);
  return observesPrototype?[]:tables;
}
export function nativeStringLookups(sources,tracked,{inline=true,comparisons=true}={}){
  const rows=[],files=new Map(),names=[];
  for(const [path,raw] of [...sources].sort(([a],[b])=>a<b?-1:a>b?1:0)){
    if(!lookupInput(path))continue;
    const bytes=Buffer.from(raw),gitBlob=rawHash(bytes);
    if(tracked.get(path)?.blob!==gitBlob)throw Error('Lookup source differs '+path);
    const file=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
    if(file.parseDiagnostics.length||!ts.isExternalModule(file))continue;
    const tables=moduleLookups(path,file);
    if(inline)tables.push(...inlineLookups(file));
    if(comparisons)tables.push(...nativeStringComparisons(file));
    if(!tables.length)continue;
    const module=wireModuleId(path),target='runtime/src/string_lookups/'+module+'.rs';
    const lines=['#![allow(non_upper_case_globals)]','use super::StringTable;'];
    for(const t of tables){
      const entries=t.entries.map(([key,value])=>'('+text(key)+', '+(value===null?'None':'Some('+text(value)+')')+')');
      if(t.inline||t.comparison){
        lines.push('pub fn '+t.symbol+'(key: Option<&[u16]>) -> bool {',
          '    const MEMBERS: StringTable = StringTable(&['+entries.join(', ')+']);',
          '    '+(t.comparison==='noneOf'?'!':'')+'MEMBERS.contains(key)','}');
        if(t.callable?.symbol)lines.push('#[allow(unused_imports)]',
          (t.callable.exported?'pub':'pub(crate)')+' use self::'+t.symbol+' as '+t.callable.symbol+';');
      }else lines.push('pub static T_'+t.name+': StringTable = StringTable(&[\n    '+entries.join(',\n    ')+',\n]);');
    }
    rows.push({path,module,target,gitBlob,tables});names.push('pub mod '+module+';');
    files.set(target,lines.join('\n')+'\n');
  }
  files.set('runtime/src/string_lookups/mod.rs','pub use crate::string_table::StringTable;\n'+names.join('\n')+'\n');
  const tables=rows.flatMap(r=>r.tables), inlineReads=tables.filter(t=>t.inline).length;
  const coverage={modules:rows.length,tables:tables.length,reads:tables.reduce((n,t)=>n+t.reads.length,0)};
  if(inlineReads)coverage.inlineReads=inlineReads;
  const comparisonsRead=tables.filter(t=>t.comparison).length;
  if(comparisonsRead)coverage.comparisonReads=comparisonsRead;
  return {rows,files,coverage};
}

// The embedded package reader and the TypeScript reader must apply the same
// extension lookup and byte limit to an icon. Refuse an unsupported policy.
export function iconTableContract(owner,raw){
  const file=ts.createSourceFile(owner.path,raw.toString(),ts.ScriptTarget.Latest,true);
  const media=owner.tables.find(t=>t.name==='ICON_MEDIA_TYPES'&&t.kind==='Map');
  const normalize=text=>ts.createPrinter({removeComments:true}).printNode(ts.EmitHint.Expression,text,file);
  if(media?.reads.length!==1||media.reads[0].method!=='get')throw Error('Missing package media type lookup');
  if(!media.entries.every(([,value])=>typeof value==='string'&&value.isWellFormed()))throw Error('Unsupported package media type text');
  const icon=file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text==='iconOf');
  const pathImport=file.statements.find(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text==='node:path');
  const imports=pathImport?.importClause?.namedBindings;
  if(!icon||!imports||!ts.isNamedImports(imports)||!imports.elements.some(e=>!e.isTypeOnly&&!e.propertyName&&e.name.text==='extname'))throw Error('Missing package extension binding');
  const checker=preloadChecker(new Map([[owner.path,file]]));
  const limit=file.statements.filter(ts.isVariableStatement).filter(s=>s.declarationList.flags&ts.NodeFlags.Const)
    .flatMap(s=>[...s.declarationList.declarations]).find(d=>d.name.getText()==='MAX_ICON_BYTES');
  const init=limit?.initializer;
  if(!init||!ts.isBinaryExpression(init)||init.operatorToken.kind!==ts.SyntaxKind.AsteriskToken||
      !ts.isNumericLiteral(init.left)||!ts.isNumericLiteral(init.right))throw Error('Unknown package icon limit');
  const size=Number(init.left.text)*Number(init.right.text);
  if(!Number.isSafeInteger(size)||size<0||size>0xffffffff)throw Error('Unsupported package icon limit');
  const checked=new Set();
  function visit(n){
    if(ts.isCallExpression(n)&&n.getStart()===media.reads[0].range[0]&&n.end===media.reads[0].range[1]){
      const arg=n.arguments[0];
      if(normalize(arg)==='extname(target).toLowerCase()'&&checker.getSymbolAtLocation(arg.expression.expression.expression)===
        checker.getSymbolAtLocation(imports.elements.find(e=>e.name.text==='extname').name))checked.add('extension');
    }
    if(ts.isIfStatement(n)&&ts.isBinaryExpression(n.expression)&&n.expression.operatorToken.kind===ts.SyntaxKind.GreaterThanToken&&
      ts.isThrowStatement(n.thenStatement)&&checker.getSymbolAtLocation(n.expression.right)===checker.getSymbolAtLocation(limit.name))checked.add(normalize(n.expression.left));
    ts.forEachChild(n,visit);
  }
  visit(icon);
  if(!['extension','bytes.length','stat.size'].every(key=>checked.has(key)))throw Error('Package icon checks differ');
  return [
    'use crate::native_path_ops::{extname, Flavor};',
    'use crate::wire::WireText;',
    'use crate::string_lookups::'+owner.module+'::T_'+media.name+';',
    'pub(super) const MAX_BYTES: usize = '+size+';',
    'pub(super) fn media_type(path: &str) -> Option<String> {',
    '    let extension = extname(Flavor::host(), &WireText(path.encode_utf16().collect()));',
    '    let lower: Vec<u16> = String::from_utf16_lossy(&extension.0).to_lowercase().encode_utf16().collect();',
    '    String::from_utf16(T_ICON_MEDIA_TYPES.get(Some(&lower))?).ok()',
    '}','',
  ].join('\n');
}

export function lookupProbe(rows){
  const tables=rows.flatMap(r=>r.tables.map(t=>({r,t})));
  const inline=tables.some(({t})=>t.inline||t.comparison);
  const arms=tables.map(({r,t})=>{
    const arm='        '+JSON.stringify(r.path+'#'+t.name)+' => ';
    if(!inline)return arm+'&'+r.module+'::T_'+t.name+',';
    if(t.inline||t.comparison)return arm+'('+r.module+'::'+t.symbol+'(key), None::<&[u16]>),';
    return arm+'{ let t = &'+r.module+'::T_'+t.name+'; (t.contains(key), t.get(key)) },';
  });
  return [
    'use ported_runtime::string_lookups::*;',
    'use serde::Deserialize;',
    '#[derive(Deserialize)]',
    'struct Query { owner: String, key: Option<Vec<u16>> }',
    'fn main() {',
    '    let queries: Vec<Query> = serde_json::from_reader(std::io::stdin().lock()).unwrap();',
    '    let values: Vec<_> = queries.into_iter().map(|q| {',
    ...(inline?['        let key = q.key.as_deref();','        match q.owner.as_str() {',...arms,
      '            _ => panic!("unknown string table"),','        }']:['        let table = match q.owner.as_str() {',...arms,
      '            _ => panic!("unknown string table"),','        };','        (table.contains(q.key.as_deref()), table.get(q.key.as_deref()))']),
    '    }).collect();',
    '    serde_json::to_writer(std::io::stdout().lock(), &values).unwrap();','}','',
  ].join('\n');
}
