import {createHash} from 'node:crypto';
import ts from 'typescript';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {units} from './language.mjs';
import {blob} from './native-host-types.mjs';
import {wireModuleId} from './wire-catalog.mjs';

const K=ts.SyntaxKind,pending=Symbol('outside pure path expression');
const need=x=>{if(!x)throw pending;return x;};
const methods=new Map([['isAbsolute',['is_absolute','boolean']],['basename',['basename','string']],['dirname',['dirname','string']],['extname',['extname','string']],['join',['join','string']]]);
const infoOf=s=>s==='node:path'?'host':s==='node:path/posix'?'posix':s==='node:path/win32'?'windows':undefined;
const scalar=t=>t==='string'?'crate::wire::WireText':'bool';
const hash=s=>createHash('sha256').update(s).digest('hex');
const sourceRange=(n,f)=>[n.getStart(f),n.end];
const str=s=>'crate::wire::WireText(vec!['+units(s).join(',')+'])';
const strip=n=>{while(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isSatisfiesExpression(n)||ts.isNonNullExpression(n)||ts.isTypeAssertionExpression(n))n=n.expression;return n;};
const simple=n=>ts.isIdentifier(n)||ts.isPropertyAccessExpression(n)&&!n.questionDotToken&&ts.isIdentifier(n.name)&&simple(n.expression);

function bindings(tree,c){
  const known=new Map();
  for(const s of tree.statements){
    if(!ts.isImportDeclaration(s)||s.attributes||s.importClause?.isTypeOnly||s.importClause?.phaseModifier)continue;
    const flavor=infoOf(s.moduleSpecifier.text),b=s.importClause?.namedBindings;
    if(!flavor||!b||!ts.isNamedImports(b))continue;
    for(const e of b.elements){
      const orig=(e.propertyName??e.name).text;if(e.isTypeOnly||!methods.has(orig))continue;
      const sym=c.getSymbolAtLocation(e.name);
      if(sym?.declarations?.length===1)known.set(sym,{name:orig,alias:e.name.text,flavor,spec:s.moduleSpecifier.text,importRange:sourceRange(e,tree)});
    }
  }
  return known;
}
function expression(root,tree,c,known,claimedJoins){
  const capture=[],nodes=[],uses=[];
  function compile(raw,want){
    const n=strip(raw);
    let result;
    if(ts.isCallExpression(n)){
      need(!n.questionDotToken&&!n.typeArguments&&ts.isIdentifier(n.expression)&&!n.arguments.some(ts.isSpreadElement));
      const owner=need(known.get(c.getSymbolAtLocation(n.expression))),[native,type]=methods.get(owner.name);
      if(owner.name==='join')need(!claimedJoins.has(sourceRange(n,tree).join(':')));
      else need(n.arguments.length===1||owner.name==='basename'&&n.arguments.length===2);
      const args=n.arguments.map(a=>compile(a,'string'));
      const flavor=owner.flavor==='host'?'flavor':'crate::native_path_ops::Flavor::'+(owner.flavor==='posix'?'Posix':'Windows');
      const code=owner.name==='join'
        ? 'crate::wire::WireText('+flavor+'.join(&['+args.map(a=>'&('+a.code+').0').join(', ')+']))'
        : 'crate::native_path_ops::'+native+'('+[flavor,'&('+args[0].code+')',...(
            owner.name==='basename'?[args.length===2?'Some(&('+args[1].code+'))':'None']:[])].join(', ')+')';
      uses.push({...owner,range:sourceRange(n,tree)});result={type,code};
    }else if(ts.isStringLiteralLike(n)){result={type:'string',code:str(n.text)};}
    else if(ts.isPrefixUnaryExpression(n)&&n.operator===K.ExclamationToken){
      const a=compile(n.operand,'boolean');result={type:'boolean',code:'!('+a.code+')'};
    }else if(ts.isBinaryExpression(n)){
      const op=n.operatorToken.kind;
      if(op===K.BarBarToken||op===K.AmpersandAmpersandToken){
        const a=compile(n.left,'boolean'),b=compile(n.right,'boolean');
        result={type:'boolean',code:'('+a.code+') '+(op===K.BarBarToken?'||':'&&')+' ('+b.code+')'};
      }else{
        need(op===K.EqualsEqualsEqualsToken||op===K.ExclamationEqualsEqualsToken);
        const a=compile(n.left),b=compile(n.right,a.type);result={type:'boolean',code:'('+a.code+') '+(op===K.EqualsEqualsEqualsToken?'==':'!=')+' ('+b.code+')'};
      }
    }else{
      need(want!=='boolean'&&simple(n));
      const slot=capture.length;nodes.push(n);
      capture.push({kind:ts.isIdentifier(n)?'binding':'property',range:sourceRange(n,tree)});
      result={type:'string',code:'arg'+slot+'()?'};
    }
    need(!want||result.type===want);return result;
  }
  try{const result=compile(root);need(uses.length);return {...result,capture,nodes,uses};}
  catch(e){if(e!==pending)throw e;}
}
function completeDeclaration(node,out,c){
  let n=node;while(n.parent&&(ts.isParenthesizedExpression(n.parent)||ts.isAsExpression(n.parent)||ts.isNonNullExpression(n.parent)))n=n.parent;
  const ret=n.parent,block=ret?.parent,fn=block?.parent;
  if(!ret||!ts.isReturnStatement(ret)||!block||!ts.isBlock(block)||block.statements.length!==1||!fn||!ts.isFunctionDeclaration(fn)||
    !fn.name||!/^[A-Za-z_]\w*$/.test(fn.name.text)||!ts.isSourceFile(fn.parent)||fn.asteriskToken||fn.typeParameters||
    !fn.modifiers?.some(m=>m.kind===K.ExportKeyword)||fn.modifiers.some(m=>m.kind!==K.ExportKeyword))return;
  const params=new Map();for(const [i,p]of fn.parameters.entries()){
    if(!ts.isIdentifier(p.name)||p.name.text==='this'||p.modifiers||p.questionToken||p.initializer||p.dotDotDotToken||p.type?.kind!==K.StringKeyword)return;
    params.set(c.getSymbolAtLocation(p.name),i);
  }
  const args=out.nodes.map(n=>ts.isIdentifier(n)?params.get(c.getSymbolAtLocation(n)):undefined);
  if(args.some(i=>i===undefined))return;
  return {name:fn.name.text,parameters:fn.parameters.map(p=>p.name.text),slots:args,range:sourceRange(fn,fn.getSourceFile())};
}
function scan(path,bytes,exclusions,claimedJoins,joinExpressions){
  const f=ts.createSourceFile(path,bytes.toString('utf8'),ts.ScriptTarget.Latest,true);
  if(f.parseDiagnostics.length||!ts.isExternalModule(f))return;
  const c=preloadChecker(new Map([[path,f]])),known=bindings(f,c);
  if(!joinExpressions)for(const [symbol,owner] of known)if(owner.name==='join')known.delete(symbol);
  if(!known.size)return;
  const uses=[],ancestors=new Set(),covered=[];
  function find(n){
    if(ts.isCallExpression(n)&&ts.isIdentifier(n.expression)&&known.has(c.getSymbolAtLocation(n.expression))){
      for(let x=n;x&&!ancestors.has(x);x=x.parent)ancestors.add(x);
    }
    ts.forEachChild(n,find);
  }
  find(f);
  const shapes=new Map(),functions=[],sites=[],wholeFunctions=new Set();
  function visit(n){
    if(!ancestors.has(n))return;
    if(exclusions.some(([start,end])=>n.getStart(f)>=start&&n.end<=end)){covered.push(sourceRange(n,f));return;}
    if(ts.isExpression(n)&&!ts.isParenthesizedExpression(n)&&!exclusions.some(([a,b])=>a<n.end&&n.getStart(f)<b)){
      const out=expression(n,f,c,known,claimedJoins);
      if(out){
        const signature=JSON.stringify([out.type,out.capture.length,out.code]),id='expr_'+hash(signature).slice(0,18);
        if(shapes.has(id)&&shapes.get(id)!==signature)throw Error('Path expression hash collision');
        if(!shapes.has(id)){
          shapes.set(id,signature);functions.push({id,result:out.type,arity:out.capture.length,code:out.code});
        }
        const declaration=completeDeclaration(n,out,c);
        if(declaration){if(wholeFunctions.has(declaration.name))throw Error('Duplicate path function '+path);wholeFunctions.add(declaration.name);}
        const range=sourceRange(n,f);sites.push({id,range,operands:out.capture,...(declaration&&{declaration})});
        for(const call of out.uses)uses.push({...call,expressionStart:range[0]});return;
      }
    }
    ts.forEachChild(n,visit);
  }
  visit(f);
  return {functions,sites,calls:uses,covered};
}
function operations(rows){
  const code=['#![allow(non_snake_case, unused_variables, unused_parens)]'];
  for(const f of rows){
    const args=['flavor: crate::native_path_ops::Flavor',...Array.from({length:f.arity},(_,i)=>'arg'+i+': impl FnOnce() -> Result<crate::wire::WireText, E>')];
    code.push('pub fn '+f.id+'<E>('+args.join(', ')+') -> Result<'+scalar(f.result)+', E> {','    Ok('+f.code+')','}');
  }
  return code.join('\n')+'\n';
}
function emit(rows,sites){
  const code=['#![allow(non_snake_case, unused_variables)]',...rows.map(f=>'pub use super::operations::'+f.id+';')];
  for(const s of sites)if(s.declaration){
    const d=s.declaration,result=scalar(rows.find(r=>r.id===s.id).result);
    code.push('pub fn f_'+d.name+'('+d.parameters.map((_,i)=>'p'+i+': &crate::wire::WireText').join(', ')+') -> '+result+' {',
      '    match '+s.id+'::<std::convert::Infallible>('+['crate::native_path_ops::Flavor::host()',...d.slots.map(i=>'|| Ok(p'+i+'.clone())')].join(', ')+') { Ok(value) => value, Err(never) => match never {} }','}');
  }
  return code.join('\n')+'\n';
}
export function nativePathExpressions(sources,options={}){
  return pathExpressions(sources,options);
}
// A draft is tied to the source blob. Project and dependency ownership are
// added when the product batch runs the same expression compiler.
export function nativePathDrafts(sources,tracked){
  return pathExpressions(sources,{tracked});
}
function pathExpressions(sources,{eligible=sources,hostDeclarations=[],projects=[],occupiedRanges=new Map(),claimedJoins=new Map(),joinExpressions=true,tracked}={}){
  const projectMap=new Map(projects.map(r=>[r.path,r.gitBlob])),declarations=new Map(hostDeclarations.map(r=>[r.path,r]));
  const modules=new Map(),files=new Map(),unique=new Map(),tally={};
  const coverage={modules:0,sites:0,calls:0,rustExpressions:0,moduleExpressionLinks:0,uniqueExpressions:0,completeFunctions:0,fullyLiteral:0,bindingInputs:0,propertyInputs:0,methods:tally};
  for(const path of [...eligible.keys()].sort()){
    const bytes=sources.get(path),row=declarations.get(path);
    if(!bytes||!tracked&&!row)continue;
    const gitBlob=blob(bytes);
    if(tracked?tracked.get(path)?.blob!==gitBlob:projectMap.get(row.project)!==row.configBlob||gitBlob!==row.sourceBlob)throw Error('Unverified Host path consumer '+path);
    const proof=tracked?{}:{project:row.project,configBlob:row.configBlob,declarationHash:hash(row.declaration)};
    const out=scan(path,bytes,occupiedRanges.get(path)??[],claimedJoins.get(path)??new Set(),joinExpressions);if(!out?.sites.length)continue;
    const {functions,sites,calls}=out,module=wireModuleId(path),target='runtime/src/native_path_expressions/'+module+'.rs',rust=emit(functions,sites);
    for(const f of functions){
      const prior=unique.get(f.id);if(prior&&(prior.code!==f.code||prior.result!==f.result||prior.arity!==f.arity))throw Error('Conflicting canonical path expression');
      unique.set(f.id,f);
    }
    for(const d of calls)tally[d.name]=(tally[d.name]??0)+1;
    coverage.modules++;coverage.sites+=sites.length;coverage.calls+=calls.length;coverage.moduleExpressionLinks+=functions.length;
    for(const s of sites){coverage.completeFunctions+=Number(!!s.declaration);coverage.fullyLiteral+=Number(!s.operands.length);
      for(const o of s.operands)coverage[o.kind==='binding'?'bindingInputs':'propertyInputs']++;}
    modules.set(path,{module,target,gitBlob,...proof,functions:functions.map(({code,...f})=>f),sites,calls,
      whole:false,domain:'string operands supplied at their source reads under the original Host path flavor',rust});files.set(target,rust);
  }
  coverage.uniqueExpressions=coverage.rustExpressions=unique.size;
  files.set('runtime/src/native_path_expressions/operations.rs',operations([...unique.values()].sort((a,b)=>a.id<b.id?-1:a.id>b.id?1:0)));

  files.set('runtime/src/native_path_expressions/mod.rs','mod operations;\n'+[...modules.values()].map(r=>'pub mod '+r.module+';').join('\n')+'\n');
  return {modules,files,coverage};
}

// Published source intervals and whole named functions already lowered by
// another native owner are excluded before maximal expression selection.
export function nativePathOccupiedRanges(sources,manifest){
  const ranges=new Map(),names=new Map(),registries=['scalarModules','linkedFunctions','hostFunctionModules','nativeHostEntries','nativeValueModules',
    'recordFunctions','publicConsumerModules','predicateModules','predicateConsumerModules','importModules','compilerMembers','coreModules','branded'];
  for(const k of registries)for(const r of manifest[k]??[]){
    if(!sources.has(r.path))continue;const bucket=ranges.get(r.path)??[],known=names.get(r.path)??new Set();
    if(blob(sources.get(r.path))!==r.gitBlob)throw Error('Changed prior native path owner '+r.path);
    for(const f of [...r.functions??[],...r.bodies??[]]){
      const interval=f.sourceRange??f.range??[f.start,f.end];
      if(Array.isArray(interval)&&interval.length===2&&interval.every(Number.isInteger))bucket.push(interval);
      else if(typeof f.name==='string')known.add(f.name);
    }
    ranges.set(r.path,bucket);names.set(r.path,known);
  }
  for(const [path,known]of names)if(known.size){
    const f=ts.createSourceFile(path,sources.get(path).toString('utf8'),ts.ScriptTarget.Latest,true);
    for(const stmt of f.statements){
      if(ts.isFunctionDeclaration(stmt)&&stmt.name&&known.has(stmt.name.text))ranges.get(path).push(sourceRange(stmt,f));
      if(ts.isVariableStatement(stmt))for(const d of stmt.declarationList.declarations)if(ts.isIdentifier(d.name)&&known.has(d.name.text)&&d.initializer)
        ranges.get(path).push(sourceRange(d,f));
    }
  }
  return ranges;
}

// A previously generated join still accepts its argument expressions from the
// caller. Keep those expressions eligible for their own native rules.
export function nativePathClaimedJoins(sources,manifest){
  const inputs=new Map((manifest.nativePathInputs??[]).map(row=>[row.path,row.gitBlob]));
  const claimed=new Map();
  for(const row of manifest.nativePathRows??[]){
    if(!sources.has(row.path))continue;
    if(blob(sources.get(row.path))!==inputs.get(row.path))throw Error('Changed prior node:path join owner '+row.path);
    claimed.set(row.path,new Set(row.sites.map(site=>site.range.join(':'))));
  }
  return claimed;
}
