import ts from 'typescript';
import {createHash} from 'node:crypto';
import {addPublicRecordFlow} from './public-record-dataflow.mjs';
import {units} from './language.mjs';
import {pinnedModule} from './remote-errors.mjs';
import {publicTypeGraph,plain,isPublic,proof,unrepresented} from './public-type-graph.mjs';
import {literalFactory, arrayBuilder, flowFactory, factorySupport} from './public-record-consumers-factory.mjs';

const K=ts.SyntaxKind;
const ref=n=>n&&ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName);
const string=n=>n&&ts.isStringLiteralLike(n);
const arr=s=>'&['+units(s).join(',')+']';
const txt=s=>'crate::wire::WireText('+arr(s).slice(1)+'.to_vec())';
const fixRust=s=>s.replaceAll('super::','crate::public_types::');
const symbol=(d)=>d.path+'\0'+d.name;
const bareReturn=n=>ts.isReturnStatement(n)?n:ts.isBlock(n)&&n.statements.length===1&&ts.isReturnStatement(n.statements[0])?n.statements[0]:null;
function uniqueName(f,file){
  return plain(f.name?.text)&&file.statements.filter(s=>s.name?.text===f.name.text||
    ts.isVariableStatement(s)&&s.declarationList.declarations.some(d=>d.name?.text===f.name.text)).length===1;
}
function checked(ctx,path,t){
  const d=ctx.g.safe(ctx.g.qualified(path,t.typeName));for(const p of ctx.g.traceQualified(path,t.typeName))ctx.deps.add(p);return d;
}
function domain(ctx,path,t,seen=new Set()){
  proof(t&&!seen.has(t));seen=new Set(seen).add(t);
  if(ts.isParenthesizedTypeNode(t))return domain(ctx,path,t.type,seen);
  if(ts.isLiteralTypeNode(t)&&string(t.literal))return [t.literal.text];
  if(ts.isUnionTypeNode(t))return [...new Set(t.types.flatMap(v=>domain(ctx,path,v,seen)))];
  proof(ts.isTypeReferenceNode(t)&&!t.typeArguments);const d=checked(ctx,path,t),row=ctx.names.get(symbol(d));
  if(row?.domain)return row.domain;
  proof(ts.isTypeAliasDeclaration(d.node)&&!d.node.typeParameters);return domain(ctx,d.path,d.node.type,seen);
}
function recordArg(ctx,path,t,seen=new Set()){
  proof(t&&!seen.has(t));seen=new Set(seen).add(t);
  if(ts.isParenthesizedTypeNode(t))return recordArg(ctx,path,t.type,seen);
  if(ref(t)&&t.typeName.text==='NonNullable'&&!ctx.g.file(path).locals.has('NonNullable')){
    proof(t.typeArguments?.length===1);const value=recordArg(ctx,path,t.typeArguments[0],seen);
    return {...value,optional:false};
  }
  if(ts.isIndexedAccessTypeNode(t)){
    const base=recordArg(ctx,path,t.objectType,seen);proof(!base.optional&&ts.isLiteralTypeNode(t.indexType)&&string(t.indexType.literal));
    const f=proof(base.row?.fields?.find(v=>v.name===t.indexType.literal.text));
    const match=f.optional&&/^super::MaybeMissing<(.+)>$/.exec(f.rust);
    const row=proof(ctx.byRust.get(match?match[1]:f.rust));return {row,optional:f.optional};
  }
  proof(ts.isTypeReferenceNode(t)&&!t.typeArguments);
  const d=checked(ctx,path,t),row=ctx.names.get(symbol(d));if(row?.fields)return {row,optional:false};
  proof(ts.isTypeAliasDeclaration(d.node)&&!d.node.typeParameters);return recordArg(ctx,d.path,d.node.type,seen);
}
function resultType(ctx,t){
  const values=domain(ctx,ctx.path,t);let row;
  if(ts.isTypeReferenceNode(t))row=ctx.names.get(symbol(checked(ctx,ctx.path,t)));
  if(row?.domain&&row.stringAccess&&values.every(s=>row.domain.includes(s)))return {values,rust:row.rust,row};
  return {values,rust:'crate::wire::WireText'};
}
function outputLiteral(target,s){
  proof(target.values.includes(s));
  if(!target.row)return txt(s);
  const t=target.rust;
  if(target.row.stringAccess==='as_str')return t+'::ALL.iter().copied().find(|v|v.as_str().encode_utf16().eq(('+arr(s)+').iter().copied())).expect("proven literal")';
  proof(target.row.stringAccess==='units');return t+'::from_units('+arr(s)+').expect("proven literal")';
}
function propertyContext(ctx,f){
  proof(f.parameters.length);
  const arg=f.parameters[0],r=recordArg(ctx,ctx.path,arg.type);proof(!r.optional&&r.row?.fields);
  function field(x){
    proof(ts.isPropertyAccessExpression(x)&&!x.questionDotToken&&ts.isIdentifier(x.expression)&&x.expression.text===arg.name.text);
    const v=proof(r.row.fields.find(a=>a.name===x.name.text));return {...v,code:'arg.'+v.id+'()'};
  }
  function compare(v,s){
    proof(!v.optional&&v.domain?.length&&v.stringAccess);return v.stringAccess==='units'?v.code+'.units()=='+arr(s):v.code+'.as_str().encode_utf16().eq(('+arr(s)+').iter().copied())';
  }
  function cond(x){
    if(ts.isParenthesizedExpression(x))return cond(x.expression);
    if(ts.isPropertyAccessExpression(x)){const v=field(x);proof(!v.optional&&v.rust==='bool');return v.code;}
    proof(ts.isBinaryExpression(x)&&[K.EqualsEqualsEqualsToken,K.ExclamationEqualsEqualsToken].includes(x.operatorToken.kind));
    const l=string(x.left)||ts.isIdentifier(x.left)?x.left:x.right,prop=l===x.left?x.right:x.left;let c;
    if(ts.isIdentifier(l)&&l.text==='undefined'&&!ctx.g.file(ctx.path).locals.has('undefined')&&!f.parameters.some(p=>p.name.text==='undefined')&&!f.body.statements.some(s=>ts.isVariableStatement(s)&&s.declarationList.declarations.some(d=>d.name.text==='undefined'))){
      const v=field(prop);proof(v.optional);
      c='matches!('+v.code+', crate::public_types::MaybeMissing::Missing'+
        (v.rust.startsWith('super::MaybeMissing<super::MaybeUndefined<')?' | crate::public_types::MaybeMissing::Present(crate::public_types::MaybeUndefined::Undefined)':'')+')';
    }else {proof(string(l));c=compare(field(prop),l.text);}
    return x.operatorToken.kind===K.EqualsEqualsEqualsToken?'('+c+')':'!('+c+')';
  }
  return {r,field,compare,cond};
}
function decision(ctx,f){
  proof(f.parameters.length===1);
  const {r,field,compare,cond}=propertyContext(ctx,f);
  const target=resultType(ctx,f.type),lines=[],observed=[];
  function value(n){
    if(ts.isParenthesizedExpression(n))return value(n.expression);
    if(string(n)){observed.push(n.text);return outputLiteral(target,n.text);}
    proof(ts.isConditionalExpression(n));return 'if '+cond(n.condition)+' { '+value(n.whenTrue)+' } else { '+value(n.whenFalse)+' }';
  }
  const body=f.body.statements;proof(body.length);
  for(const s of body.slice(0,-1)){
    proof(ts.isIfStatement(s)&&!s.elseStatement);const x=proof(bareReturn(s.thenStatement)?.expression);
    lines.push('if '+cond(s.expression)+' { return '+value(x)+'; }');
  }
  const last=body.at(-1);
  if(ts.isReturnStatement(last)&&last.expression)lines.push(value(last.expression));
  else{
    proof(ts.isSwitchStatement(last));const v=field(last.expression),all=new Set(v.domain),used=new Set();proof(all.size);
    lines.push('let discriminant = '+v.code+';');let pending=[];
    for(const c of last.caseBlock.clauses){
      if(ts.isDefaultClause(c)){
        proof(c===last.caseBlock.clauses.at(-1)&&pending.length===0&&[...all].every(n=>used.has(n)));
        // The native enum cannot reach the default branch, including its imported callee.
        continue;
      }
      proof(ts.isCaseClause(c)&&string(c.expression)&&!used.has(c.expression.text));used.add(c.expression.text);
      pending.push(c.expression.text);
      if(!c.statements.length)continue;
      proof(c.statements.length===1&&bareReturn(c.statements[0])?.expression);
      const guards=pending.map(n=>compare({...v,code:'discriminant'},n));pending=[];
      lines.push('if '+guards.map(x=>'('+x+')').join(' || ')+' { return '+value(bareReturn(c.statements[0]).expression)+'; }');
    }
    proof(!pending.length&&[...all].every(n=>used.has(n)));lines.push('unreachable!("exhaustive native domain")');
  }
  return {kind:'record-branch',params:[r.row.rust],result:target.rust,
    body:'(arg:&'+r.row.rust+')->'+target.rust+' {\n    '+lines.join('\n    ')+'\n}',literals:[...new Set(observed)]};
}
function guard(ctx,f){
  proof(f.parameters.length===1&&f.parameters[0].type?.kind===K.UnknownKeyword&&f.body.statements.length===2);
  const name=f.parameters[0].name.text,[condition,ret]=f.body.statements,target=resultType(ctx,f.type);
  proof(target.row&&ts.isIfStatement(condition)&&!condition.elseStatement&&ts.isReturnStatement(ret)&&ts.isIdentifier(ret.expression)&&ret.expression.text===name);
  const accepts=[];
  function collect(e){
    if(ts.isParenthesizedExpression(e))return collect(e.expression);
    proof(ts.isBinaryExpression(e));
    if(e.operatorToken.kind===K.AmpersandAmpersandToken){collect(e.left);collect(e.right);return;}
    proof(e.operatorToken.kind===K.ExclamationEqualsEqualsToken);
    const a=string(e.right)?e.left:e.right,b=a===e.left?e.right:e.left;proof(ts.isIdentifier(a)&&a.text===name&&string(b));accepts.push(b.text);
  }
  collect(condition.expression);const block=condition.thenStatement,statement=ts.isBlock(block)?block.statements.length===1&&block.statements[0]:block;
  proof(statement&&ts.isThrowStatement(statement));const e=statement.expression;
  proof(ts.isNewExpression(e)&&ts.isIdentifier(e.expression)&&['Error','TypeError','RangeError'].includes(e.expression.text)&&e.expression.text!==name&&
    !ctx.g.file(ctx.path).locals.has(e.expression.text)&&!e.typeArguments&&e.arguments?.length===1&&string(e.arguments[0]));
  const success=[...new Set(accepts)].map(s=>'if value==Some('+arr(s)+') {return Ok('+outputLiteral(target,s)+');}');
  return {kind:'literal-validator',params:['unknown (string units or non-string)'],result:target.rust,literals:accepts,
    body:'(value:Option<&[u16]>)->Result<'+target.rust+', super::Rejection>{\n    '+success.join('\n    ')+'\n    Err(super::Rejection{name:"'+e.expression.text+'",message:'+txt(e.arguments[0].text)+'})\n}'};
}
function projection(ctx,f){
  proof(f.parameters.length===1&&f.body.statements.length===1);
  const ret=proof(bareReturn(f.body.statements[0])?.expression),p=f.parameters[0],arg=recordArg(ctx,ctx.path,p.type);
  proof(!arg.optional&&arg.row.fields);
  function returned(t){
    if(ts.isParenthesizedTypeNode(t))return returned(t.type);
    if(ts.isUnionTypeNode(t)){
      const raw=t.types.filter(v=>v.kind!==K.UndefinedKeyword);proof(raw.length===1&&t.types.length===2);
      return 'crate::public_types::MaybeUndefined<'+returned(raw[0])+'>';
    }
    const primitive=({[K.StringKeyword]:'crate::wire::WireText',[K.NumberKeyword]:'f64',[K.BooleanKeyword]:'bool'})[t.kind];
    if(primitive)return primitive;
    proof(ts.isTypeReferenceNode(t)&&!t.typeArguments);
    const r=ctx.names.get(symbol(checked(ctx,ctx.path,t)));return proof(r?.rust);
  }
  let out=arg.row.rust,code='arg.clone()';
  if(ts.isPropertyAccessExpression(ret)){
    const v=propertyContext(ctx,f).field(ret);out=fixRust(v.rust);code=v.code;
    if(v.optional){
      const m=proof(/^crate::public_types::MaybeMissing<(.+)>$/.exec(out));
      const inner=m[1],undef='crate::public_types::MaybeUndefined';
      out=inner.startsWith(undef+'<')?inner:undef+'<'+inner+'>';
      code='match '+code+' {crate::public_types::MaybeMissing::Missing => '+undef+'::Undefined, crate::public_types::MaybeMissing::Present(v) => '+(out===inner?'v':undef+'::Value(v)')+'}';
    }
  }else proof(ts.isIdentifier(ret)&&ret.text===p.name.text);
  proof(returned(f.type)===out);
  return {kind:'record-projection',params:[arg.row.rust],result:out,body:'(arg:&'+arg.row.rust+')->'+out+' { '+code+' }'};
}
function ordinaryFunction(f,file){
  return ts.isFunctionDeclaration(f)&&f.body&&f.type&&uniqueName(f,file)&&!f.asteriskToken&&!f.typeParameters&&
    !f.modifiers?.some(m=>m.kind!==K.ExportKeyword)&&
    f.parameters.every(p=>ts.isIdentifier(p.name)&&p.name.text!=='this'&&!p.initializer&&!p.modifiers&&!p.questionToken&&!p.dotDotDotToken&&p.type)&&
    new Set(f.parameters.map(p=>p.name.text)).size===f.parameters.length;
}
function writes(n,names){
  function visit(x){
    if(ts.isCallExpression(x)&&ts.isIdentifier(x.expression)&&x.expression.text==='eval')return true;
    if(ts.isBinaryExpression(x)&&x.operatorToken.kind>=K.FirstAssignment&&x.operatorToken.kind<=K.LastAssignment||
       ts.isPostfixUnaryExpression(x)||ts.isPrefixUnaryExpression(x)&&[K.PlusPlusToken,K.MinusMinusToken].includes(x.operator)){
      const lhs=x.left??x.operand;function affected(p){return ts.isIdentifier(p)?names.has(p.text):ts.forEachChild(p,affected);}
      if(affected(lhs))return true;
    }
    return ts.forEachChild(x,visit);
  }
  return visit(n);
}
export function publicRecordConsumers(sources,compositions,{eligible=sources,packages=new Map(),occupied=new Map()}={}){
  for(const [path,expected]of compositions.sourceDigests){
    const raw=sources.get(path);
    if(raw===undefined)throw Error('Missing composed record input: '+path);
    const bytes=Buffer.from(raw),actual=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
    if(actual!==expected)throw Error('Stale composed record input: '+path);
  }
  const g=publicTypeGraph(sources,packages),names=new Map(),byRust=new Map(),modules=new Map();
  for(const [path,m]of compositions.modules)for(const t of m.types){
    if(t.parameters?.length)continue; // Open types need concrete arguments at a call.
    if(t.fields)byRust.set(t.rust,t);
    if(t.instanceOf)continue;
    try{const d=g.safe(g.exported(path,t.name)??g.at(path,t.name));if(!names.get(symbol(d))?.fields)names.set(symbol(d),t);}catch(e){if(e!==unrepresented)throw e;}
  }
  const coverage={inputFiles:eligible.size,linkedFiles:0,generated:0,filesEmitted:0,whole:0,duplicates:0,kinds:{}};
  for(const path of eligible.keys()){
    if(!sources.has(path)||!sources.get(path).includes('import'))continue;
    const file=g.file(path).tree;if(file.isDeclarationFile||file.parseDiagnostics.length||!ts.isExternalModule(file))continue;
    const linked=new Set();
    for(const s of file.statements)if(ts.isImportDeclaration(s)&&s.importClause?.namedBindings&&ts.isNamedImports(s.importClause.namedBindings)){
      const dest=pinnedModule(sources,packages,s.moduleSpecifier.text,path);if(!dest)continue;
      for(const n of s.importClause.namedBindings.elements){
        try{const d=g.exported(dest,(n.propertyName??n.name).text);if(d&&names.has(symbol(d)))for(const p of g.traceQualified(path,n.name))linked.add(p);}
        catch(e){if(e!==unrepresented)throw e;}
      }
    }
    linked.delete(path);if(!linked.size)continue;coverage.linkedFiles++;
    const functions=[],codes=[],allDependencies=new Set(),done=new Set(),localFactories=new Map(),localDecisions=new Map();
    for(const emitters of [[decision,guard,projection,literalFactory],[arrayBuilder,flowFactory]])for(const f of file.statements){
      if(done.has(f)||!ordinaryFunction(f,file))continue;
      const name=f.name.text;
      if(writes(file,new Set([name])))continue;
      for(const emit of emitters){
        const deps=new Set(),ctx={path,file,g,names,byRust,deps,checked,domain,propertyContext,localFactories,localDecisions};
        try{
          const v=emit(ctx,f);done.add(f);
          if(occupied.get(path)?.has(name)){coverage.duplicates++;break;}
          for(const p of linked)deps.add(p);deps.delete(path);for(const p of deps)allDependencies.add(p);
          const symbol='F_'+name,{body,...info}=v;
          if(emit===literalFactory)localFactories.set(name,{f,symbol});
          if(emit===decision)localDecisions.set(name,{f,symbol,info});
          const row={name,symbol,exported:isPublic(f),line:file.getLineAndCharacterOfPosition(f.getStart()).line+1,
            start:f.getStart(),end:f.end,scope:v.kind==='literal-validator'?'unmodified built-in error constructor, all input values':'after original initialization; concrete native data properties and unmodified array intrinsics',dependencies:[...deps].sort(),...info};functions.push(row);
          codes.push('pub fn '+symbol+body);coverage.kinds[v.kind]=(coverage.kinds[v.kind]??0)+1;coverage.generated++;break;
        }catch(e){if(e!==unrepresented)throw e;}
      }
    }
    if(!functions.length)continue;
    // Coverage ends at the after-initialization native callable boundary.
    // In particular, an Error rejection projects its built-in class and
    // message, not a JavaScript Error instance with its stack and prototype.
    const whole=false;
    modules.set(path,{whole,rust:'#![allow(non_snake_case,unused_parens)]\n'+codes.join('\n\n')+'\n',functions,dependencies:[...allDependencies].sort()});
    coverage.filesEmitted++;if(whole)coverage.whole++;
  }
  addPublicRecordFlow(sources,compositions,{eligible,occupied,g,modules,coverage,writes});
  return {modules,coverage,support:factorySupport+'\n#[derive(Debug)] pub enum FlowFailure<E>{Native(Rejection),Callback(E)}\n#[derive(Debug)] pub struct Rejection { pub name:&\'static str, pub message:crate::wire::WireText }\n'};
}
