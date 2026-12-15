import ts from 'typescript';
import {binding,preloadChecker,untyped} from './electron-forwarding-shape.mjs';

const S=ts.SyntaxKind,unsupported=Symbol('unsupported own-key guard');
const need=v=>{if(!v)throw unsupported;return v;};
const id=n=>n&&ts.isIdentifier(n)&&/^[A-Za-z_]\w*$/.test(n.text);
const call=(v,n)=>v&&ts.isCallExpression(v)&&!v.questionDotToken&&!v.typeArguments&&v.arguments.length===n;
const member=(v,key)=>v&&ts.isPropertyAccessExpression(v)&&!v.questionDotToken&&!(v.flags&ts.NodeFlags.OptionalChain)&&v.name.text===key;
const units=s=>'&['+Array.from({length:s.length},(_,i)=>s.charCodeAt(i)+'u16').join(', ')+']';
const clean=p=>id(p.name)&&!p.modifiers&&!p.questionToken&&!p.dotDotDotToken;
function local(s) {
  need(ts.isVariableStatement(s)&&!s.modifiers&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&s.declarationList.declarations.length===1);
  const d=s.declarationList.declarations[0];need(id(d.name)&&d.initializer&&!d.type&&!d.exclamationToken);return d;
}

// Trace the actual names compared by the find predicates and produce the checks
// in source order. A required-key miss and an extra key can coexist.
export function recordKeyGuards(file,resolve){
  try{
    need(!file.parseDiagnostics.length&&ts.isExternalModule(file));
    const checker=preloadChecker(new Map([[file.fileName,file]])),imports=new Map(),used=new Set(),names=new Set(),rows=[];
    const same=(n,owner)=>id(n)&&binding(n,checker)===owner;
    const builtin=(n,name)=>id(n)&&n.text===name&&!binding(n,checker);
    const typeRef=(n,name,arity)=>n&&ts.isTypeReferenceNode(n)&&builtin(n.typeName,name)&&n.typeArguments?.length===arity;
    const recordType=(n,value)=>typeRef(n,'Record',2)&&n.typeArguments[0].kind===S.StringKeyword&&value(n.typeArguments[1]);
    const jsonType=n=>n&&ts.isTypeReferenceNode(n)&&!n.typeArguments&&imports.get(binding(n.typeName,checker))?.kind==='type';
    const keysType=n=>n&&ts.isTypeOperatorNode(n)&&n.operator===S.ReadonlyKeyword&&ts.isArrayTypeNode(n.type)&&n.type.elementType.kind===S.StringKeyword;
    const globalMethod=(n,owner,key,arity)=>call(n,arity)&&member(n.expression,key)&&builtin(n.expression.expression,owner);
    for(const s of file.statements){
      if(ts.isFunctionDeclaration(s))continue;
      need(ts.isImportDeclaration(s)&&!s.attributes&&(!s.importClause?.phaseModifier||s.importClause.phaseModifier===S.TypeKeyword));
      const c=s.importClause;need(c&&!c.name&&c.namedBindings&&ts.isNamedImports(c.namedBindings));
      for(const e of c.namedBindings.elements){
        const owner=resolve(s.moduleSpecifier.text,(e.propertyName??e.name).text);
        need(owner&&((c.isTypeOnly||e.isTypeOnly)?owner.kind==='type':owner.kind!=='type'));
        imports.set(e,owner);
      }
    }
    function owner(n,kind){
      const d=binding(n,checker),v=imports.get(d);
      need(v?.kind===kind&&/^crate::[A-Za-z_0-9:]+$/.test(v.rust));used.add(d);return v.rust;
    }
    function error(branch,label,key){
      need(ts.isIfStatement(branch)&&!branch.elseStatement);
      const fail=branch.thenStatement;
      need(ts.isThrowStatement(fail)&&ts.isNewExpression(fail.expression)&&fail.expression.arguments?.length===1);
      const ctor=owner(fail.expression.expression,'error'),msg=fail.expression.arguments[0];
      need(ts.isTemplateExpression(msg)&&msg.templateSpans.length===(key?2:1)&&same(msg.templateSpans[0].expression,label));
      const strings=[msg.head.text,...msg.templateSpans.map(m=>m.literal.text)];
      if(key){const quoted=msg.templateSpans[1].expression;need(globalMethod(quoted,'JSON','stringify',1)&&same(quoted.arguments[0],key));}
      const body=['let mut message = Vec::new();'];
      const add=t=>{if(t)body.push('message.extend_from_slice('+units(t)+');');};
      add(strings[0]);body.push('message.extend_from_slice(&label.0);');add(strings[1]);
      if(key){body.push('message.extend(crate::js_text::to_json(key).expect("UTF-16 key").get().encode_utf16());');add(strings[2]);}
      body.push('return Err('+ctor+'(Some(&WireText(message)), None));');return body;
    }
    const err='crate::error_classes::NativeError';
    for(const fn of file.statements.filter(ts.isFunctionDeclaration)){
      need(id(fn.name)&&!names.has(fn.name.text)&&fn.body&&!fn.asteriskToken&&!fn.typeParameters&&fn.modifiers?.length===1&&fn.modifiers[0].kind===S.ExportKeyword&&fn.parameters.every(clean)&&new Set(fn.parameters.map(p=>p.name.text)).size===fn.parameters.length);
      const name=fn.name.text,rust='f_'+name,body=fn.body.statements;names.add(name);
      if(fn.parameters.length===2){
        const [value,label]=fn.parameters;need(value.type?.kind===S.UnknownKeyword&&label.type?.kind===S.StringKeyword&&!value.initializer&&!label.initializer&&body.length===2);
        const [branch,result]=body;need(ts.isIfStatement(branch)&&ts.isPrefixUnaryExpression(branch.expression)&&branch.expression.operator===S.ExclamationToken);
        const check=branch.expression.operand;need(call(check,1)&&same(check.arguments[0],value)&&ts.isReturnStatement(result)&&same(untyped(result.expression),value));
        need(recordType(fn.type,jsonType)&&ts.isAsExpression(result.expression)&&recordType(result.expression.type,jsonType));
        const pred=owner(check.expression,'predicate');
        rows.push({name,rust,kind:'record',code:['#[allow(non_snake_case)]','pub fn '+rust+"<'a>(value: Option<JsonRef<'a>>, label: &WireText) -> Result<ReleasedRecord<'a>, "+err+'> {',
          '    if let Some(record) = value.filter(|v| '+pred+'(*v)) { return Ok(ReleasedRecord(record)); }',
          ...error(branch,label).map(s=>'    '+s),'}'].join('\n')});continue;
      }
      need(fn.parameters.length===4&&fn.type?.kind===S.VoidKeyword&&body.length===5);
      const [record,required,optional,label]=fn.parameters;
      need(typeRef(record.type,'Readonly',1)&&recordType(record.type.typeArguments[0],n=>n.kind===S.UnknownKeyword)&&keysType(required.type)&&keysType(optional.type));
      need(!record.initializer&&!required.initializer&&!label.initializer&&label.type?.kind===S.StringKeyword&&
        optional.initializer&&ts.isArrayLiteralExpression(optional.initializer)&&!optional.initializer.elements.length);
      const allowed=local(body[0]),init=allowed.initializer;
      need(ts.isNewExpression(init)&&builtin(init.expression,'Set')&&!init.typeArguments&&init.arguments?.length===1);
      const args=init.arguments[0];need(ts.isArrayLiteralExpression(args)&&args.elements.length===2&&args.elements.every(ts.isSpreadElement)&&
        same(args.elements[0].expression,required)&&same(args.elements[1].expression,optional));
      const lines=['#[allow(non_snake_case)]','pub fn '+rust+'(record: ReleasedRecord<\'_>, required: &[&[u16]], optional: Option<&[&[u16]]>, label: &WireText) -> Result<(), '+err+'> {',
        '    let allowed: std::collections::HashSet<&[u16]> = required.iter().chain(optional.unwrap_or_default()).copied().collect();'];
      const variants=new Set();
      for(const i of [1,3]){
        const d=local(body[i]),find=d.initializer;need(call(find,1)&&member(find.expression,'find'));
        const arr=find.expression.expression,cb=find.arguments[0];
        need(ts.isArrowFunction(cb)&&!cb.modifiers&&!cb.typeParameters&&cb.parameters.length===1&&clean(cb.parameters[0])&&!cb.parameters[0].initializer&&
          ts.isPrefixUnaryExpression(cb.body)&&cb.body.operator===S.ExclamationToken);
        const match=cb.body.operand,branch=body[i+1];let variant;
        if(globalMethod(arr,'Object','keys',1)&&same(arr.arguments[0],record)){
          need(call(match,1)&&member(match.expression,'has')&&same(match.expression.expression,allowed)&&same(match.arguments[0],cb.parameters[0]));
          variant='extra';lines.push('    if let Some(key) = record.0.keys().expect("validated record").into_iter().map(|key| key.0.as_slice()).find(|key| !allowed.contains(key)) {');
        }else{
          need(same(arr,required)&&globalMethod(match,'Object','hasOwn',2)&&same(match.arguments[0],record)&&same(match.arguments[1],cb.parameters[0]));
          variant='missing';lines.push('    if let Some(key) = required.iter().copied().find(|key| record.0.field(key).is_none()) {');
        }
        need(!variants.has(variant));variants.add(variant);
        need(ts.isIfStatement(branch)&&ts.isBinaryExpression(branch.expression)&&branch.expression.operatorToken.kind===S.ExclamationEqualsEqualsToken&&
          same(branch.expression.left,d)&&builtin(branch.expression.right,'undefined'));
        lines.push(...error(branch,label,d).map(s=>'        '+s),'    }');
      }
      lines.push('    Ok(())','}');rows.push({name,rust,kind:'keys',code:lines.join('\n')});
    }
    need(rows.length===2&&new Set(rows.map(r=>r.kind)).size===2&&[...imports].every(([d,v])=>v.kind==='type'||used.has(d)));return rows;
  }catch(e){if(e!==unsupported)throw e;}
}
