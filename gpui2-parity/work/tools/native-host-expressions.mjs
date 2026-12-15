import ts from 'typescript';
import {base,identifier,requireShape as need,text} from './native-host-types.mjs';

const K=ts.SyntaxKind;
const q=(type,code)=>({type,code});
const unwrap=n=>{while(n&&(ts.isParenthesizedExpression(n)||ts.isSatisfiesExpression(n)))n=n.expression;return n;};
const valueNumber=n=>{const b=Buffer.alloc(8);b.writeDoubleBE(n);return 'f64::from_bits(0x'+b.toString('hex')+')';};
function tryLiteral(n){
  if(ts.isStringLiteralLike(n))return q(base.string,text(n.text));
  if(ts.isNumericLiteral(n))return q(base.number,valueNumber(Number(n.text)));
  if(ts.isPrefixUnaryExpression(n)&&n.operator===K.MinusToken&&ts.isNumericLiteral(n.operand))return q(base.number,valueNumber(-Number(n.operand.text)));
  if(n.kind===K.TrueKeyword||n.kind===K.FalseKeyword)return q(base.boolean,String(n.kind===K.TrueKeyword));
  if(n.kind===K.NullKeyword)return q(base.null,'crate::public_types::Null');
}
const nullish=t=>t.kind==='undefined'||t.kind==='null'||t.kind==='void';
function coerce(v,target){
  if(!target||target.rust===v.type.rust)return v;
  const t=v.type;
  if(target.native===t.rust||t.native===target.rust||t.native&&target.native===t.native)return q(target,v.code);
  if(target.kind==='optional'){
    if(t.kind==='undefined')return q(target,'{ let _ = '+v.code+'; crate::public_types::MaybeUndefined::Undefined }');
    if(t.kind!=='optional')return q(target,'crate::public_types::MaybeUndefined::Value('+coerce(v,target.inner).code+')');
  }
  if(target.kind==='nullable'){
    if(t.kind==='null')return q(target,'{ let _ = '+v.code+'; None }');
    if(t.kind!=='nullable')return q(target,'Some('+coerce(v,target.inner).code+')');
  }
  if(target.kind==='void'&&t.kind==='undefined')return q(target,'{ let _ = '+v.code+'; }');
  need(false);
}
function stringCode(v){
  switch(v.type.kind){
    case 'string':return v.code;
    case 'enum':return 'crate::wire::WireText(('+v.code+').as_str().encode_utf16().collect())';
    case 'brand':need(v.type.primitive==='string');return '('+v.code+').into_inner()';
    case 'number':return 'crate::wire::WireText(crate::scalar_ops::number_text('+v.code+').encode_utf16().collect())';
    case 'boolean':return 'crate::wire::WireText(('+v.code+').to_string().encode_utf16().collect())';
    case 'null':return '{ let _ = '+v.code+'; '+text('null')+' }';
    case 'undefined':return '{ let _ = '+v.code+'; '+text('undefined')+' }';
    default:need(false);
  }
}
function compare(left,right,op){
  const strict=op==='=='||op==='!=';
  function atoms(a,b){
    const l=a.type,r=b.type;
    if(l.kind==='optional'||l.kind==='nullable'){
      need(strict);const optional=l.kind==='optional',branch=optional?'crate::public_types::MaybeUndefined::Value':'Some';
      const empty=optional?'crate::public_types::MaybeUndefined::Undefined':'None';
      const nil=optional?base.undefined:base.null;
      return 'match '+a.code+' { '+branch+'(value) => '+atoms(q(l.inner,'value'),b)+', '+empty+' => '+atoms(q(nil,'()'),b)+' }';
    }
    if(r.kind==='optional'||r.kind==='nullable'){need(strict);return atoms(b,a);}
    if(nullish(l)||nullish(r)){need(strict);return String((l.kind===r.kind)===(op==='=='));}
    if(['string','enum','brand'].includes(l.kind)&&['string','enum','brand'].includes(r.kind))
      return '('+stringCode(a)+').0 '+op+' ('+stringCode(b)+').0';
    if(l.kind==='number'&&r.kind==='number'||strict&&l.kind==='boolean'&&r.kind==='boolean')return '('+a.code+') '+op+' ('+b.code+')';
    need(strict&&['number','string','boolean','enum'].includes(l.kind)&&['number','string','boolean','enum'].includes(r.kind));return String(op==='!=');
  }
  return q(base.boolean,'{ let first = '+left.code+'; let second = '+right.code+'; '+atoms(q(left.type,'first'),q(right.type,'second'))+' }');
}
function truth(v){
  switch(v.type.kind){
    case 'boolean':return v.code;
    case 'number':return 'crate::scalar_ops::truth('+v.code+')';
    case 'string':return '!('+v.code+').0.is_empty()';
    default:need(false);
  }
}
const operators=new Map([[K.EqualsEqualsEqualsToken,'=='],[K.ExclamationEqualsEqualsToken,'!='],[K.LessThanToken,'<'],[K.GreaterThanToken,'>'],
  [K.LessThanEqualsToken,'<='],[K.GreaterThanEqualsToken,'>=']]);
export function nativeHostBody(node,signature,{checker,types,callOwner,valueOwner}){
  const bindings=new Map(),uses=[],features=new Set();let serial=0;
  for(const [i,p]of node.parameters.entries())bindings.set(checker.getSymbolAtLocation(p.name),q(signature.args[i].type,'arg'+i+'.clone()'));
  function expression(raw,scope,dest){
    const n=unwrap(raw);let v;
    if(ts.isStringLiteralLike(n)&&dest?.kind==='enum'&&dest.variants.has(n.text))
      return q(dest,dest.rust+'::ALL['+dest.variants.get(n.text)+']');
    if(ts.isStringLiteralLike(n)&&dest?.kind==='optional')return coerce(expression(n,scope,dest.inner),dest);
    if((v=tryLiteral(n)))return coerce(v,dest);
    if(ts.isIdentifier(n)){
      const symbol=checker.getSymbolAtLocation(n);
      if(n.text==='undefined'&&symbol&&checker.isUndefinedSymbol(symbol))return coerce(q(base.undefined,'crate::public_types::Undefined'),dest);
      const local=scope.get(symbol);if(local)return coerce(local,dest);
      const owner=need(valueOwner(n));uses.push(owner);features.add('live-constant');
      return coerce(q(owner.type,owner.code),dest);
    }
    if(ts.isAsExpression(n)||ts.isTypeAssertionExpression(n)){
      need(dest);const x=expression(n.expression,scope);
      if(dest.kind==='brand'&&x.type.kind===dest.primitive){features.add('nominal-cast');return q(dest,dest.rust+'::new('+x.code+')');}
      return coerce(x,dest);
    }
    if(ts.isCallExpression(n)){
      need(!n.questionDotToken&&!n.arguments.some(ts.isSpreadElement)&&ts.isIdentifier(n.expression));
      const owner=need(callOwner(n.expression));
      if(owner.brandIdentity){
        need(n.typeArguments?.length===1&&n.arguments.length===1);
        const t=types.resolve(n.typeArguments[0],checker),imported=checker.getSymbolAtLocation(n.expression);
        need(imported&&(imported.flags&ts.SymbolFlags.Alias));
        const original=checker.getAliasedSymbol(imported).declarations?.[0],constraint=original?.typeParameters?.[0]?.constraint;
        need(constraint&&t.kind==='brand'&&t.primitive===owner.primitive&&checker.isTypeAssignableTo(
          checker.getTypeFromTypeNode(n.typeArguments[0]),checker.getTypeFromTypeNode(constraint)));
        const x=expression(n.arguments[0],scope);
        need(x.type.kind===t.primitive||x.type.kind==='brand'&&x.type.rust===t.rust);
        uses.push(owner);features.add('primitive-identity');
        return coerce(q(t,'{ let id: '+t.rust+' = '+owner.rust+'('+x.code+'); id }'),dest);
      }
      need(!n.typeArguments&&owner.args.length===n.arguments.length);
      const args=n.arguments.map((a,i)=>expression(a,scope,owner.args[i].type).code);
      uses.push(owner);features.add('call');return coerce(q(owner.result,owner.invoke(args)),dest);
    }
    if(ts.isPropertyAccessExpression(n)){
      need(!n.questionDotToken);const object=expression(n.expression,scope),name=n.name.text;
      if(name==='length'&&object.type.kind==='string')return coerce(q(base.number,'('+object.code+').0.len() as f64'),dest);
      if(name==='length'&&['array','readonlyArray'].includes(object.type.kind)){features.add('array-length');return coerce(q(base.number,'('+object.code+').'+(object.type.kind==='array'?'slot_length()':'slots().len()')+' as f64'),dest);}
      const f=types.field(object.type,name);features.add('field');return coerce(q(f.type,'('+object.code+').'+f.id+'()'),dest);
    }
    if(ts.isArrayLiteralExpression(n)){
      need(dest&&['array','readonlyArray'].includes(dest.kind));features.add('array');
      const args=n.elements.map(item=>ts.isOmittedExpression(item)?'crate::public_types::MaybeMissing::Missing':
        'crate::public_types::MaybeMissing::Present('+expression(item,scope,dest.inner).code+')');
      return q(dest,(dest.kind==='array'?'crate::public_types::NativeArray':'crate::public_types::ReadonlyArray')+'::new(vec!['+args.join(', ')+'])');
    }
    if(ts.isConditionalExpression(n)){const a=expression(n.whenTrue,scope,dest),b=expression(n.whenFalse,scope,dest??a.type);
      features.add('conditional');return q(a.type,'if '+truth(expression(n.condition,scope))+' { '+a.code+' } else { '+b.code+' }');}
    if(ts.isPrefixUnaryExpression(n)&&n.operator===K.ExclamationToken)return coerce(q(base.boolean,'!('+truth(expression(n.operand,scope))+')'),dest);
    if(ts.isBinaryExpression(n)){
      const op=n.operatorToken.kind,a=expression(n.left,scope),b=expression(n.right,scope);
      if(operators.has(op))return coerce(compare(a,b,operators.get(op)),dest);
      if(op===K.AmpersandAmpersandToken||op===K.BarBarToken){need(a.type.kind==='boolean'&&b.type.kind==='boolean');return coerce(q(base.boolean,'('+a.code+') '+(op===K.BarBarToken?'||':'&&')+' ('+b.code+')'),dest);}
      if(op===K.PlusToken&&(a.type.kind==='string'||b.type.kind==='string'))return coerce(q(base.string,'{ let mut s='+stringCode(a)+'; s.0.extend(('+stringCode(b)+').0); s }'),dest);
      const char=({[K.PlusToken]:'+', [K.MinusToken]:'-', [K.AsteriskToken]:'*', [K.SlashToken]:'/', [K.PercentToken]:'%'})[op];
      need(char&&a.type.kind==='number'&&b.type.kind==='number');return coerce(q(base.number,'('+a.code+') '+char+' ('+b.code+')'),dest);
    }
    if(ts.isTemplateExpression(n)){
      const parts=[text(n.head.text)];
      for(const span of n.templateSpans)parts.push(stringCode(expression(span.expression,scope)),text(span.literal.text));
      return coerce(q(base.string,'crate::wire::WireText(['+parts.join(', ')+'].into_iter().flat_map(|s|s.0).collect())'),dest);
    }
    need(false);
  }
  function statements(nodes,scope){
    const out=[];let terminal=false;
    for(const s of nodes){
      need(!terminal);
      if(ts.isVariableStatement(s)){
        need((s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
        for(const d of s.declarationList.declarations){need(ts.isIdentifier(d.name)&&d.initializer);
          const v=expression(d.initializer,scope),id='v'+serial++;out.push('let '+id+' = '+v.code+';');
          scope.set(checker.getSymbolAtLocation(d.name),q(v.type,id+'.clone()'));}continue;
      }
      if(ts.isReturnStatement(s)){
        const value=s.expression?expression(s.expression,scope,signature.result):coerce(q(base.undefined,'crate::public_types::Undefined'),signature.result);
        out.push('return '+value.code+';');terminal=true;continue;
      }
      if(ts.isIfStatement(s)){
        const branch=n=>statements(ts.isBlock(n)?n.statements:[n],new Map(scope));
        const yes=branch(s.thenStatement),no=s.elseStatement&&branch(s.elseStatement);
        out.push('if '+truth(expression(s.expression,scope))+' { '+yes.out.join(' ')+' }'+(no?' else { '+no.out.join(' ')+' }':''));
        terminal=!!(yes.terminal&&no?.terminal);continue;
      }
      if(ts.isSwitchStatement(s)){
        const on=expression(s.expression,scope),id='switch'+serial++,label=q(on.type,id+'.clone()');
        const def=s.caseBlock.clauses.findIndex(ts.isDefaultClause);need(def===-1||def===s.caseBlock.clauses.length-1);
        let tests=[];out.push('let '+id+' = '+on.code+';');features.add('switch');
        for(const c of s.caseBlock.clauses){
          if(ts.isCaseClause(c)){const literal=unwrap(c.expression);need(tryLiteral(literal)||ts.isIdentifier(literal)&&literal.text==='undefined');
            tests.push(compare(label,expression(literal,scope),'==').code);}
          if(!c.statements.length)continue;
          const body=statements(c.statements,new Map(scope));need(body.terminal);
          if(ts.isDefaultClause(c)){out.push(...body.out);terminal=true;}
          else out.push('if '+tests.map(v=>'('+v+')').join(' || ')+' { '+body.out.join(' ')+' }');
          tests=[];
        }
        need(!tests.length);continue;
      }
      need(false);
    }
    return {out,terminal};
  }
  const body=statements(node.body.statements,bindings);
  if(!body.terminal)body.out.push('return '+coerce(q(base.undefined,'crate::public_types::Undefined'),signature.result).code+';');
  return {lines:body.out,uses,features:[...features].sort()};
}
