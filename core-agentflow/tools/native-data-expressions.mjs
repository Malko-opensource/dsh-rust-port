import ts from 'typescript';
import {rustString} from './contracts.mjs';

const S=ts.SyntaxKind;
export const pending=Symbol('unproved data initialization');
export function need(value){if(!value)throw pending;return value;}
export function plain(n){
  while(n&&(ts.isAsExpression(n)||ts.isSatisfiesExpression(n)||ts.isParenthesizedExpression(n)||
    ts.isTypeAssertionExpression(n)||ts.isNonNullExpression(n)))n=n.expression;
  return n;
}
const units=text=>Array.from({length:text.length},(_,i)=>text.charCodeAt(i));
export function scalarCode(value){
  if(value===null)return 'D::Null';
  if(typeof value==='string')return value.isWellFormed()?'D::Text('+rustString(value)+')':'D::Units(&['+units(value).join(', ')+'])';
  if(typeof value==='boolean')return 'D::Bool('+value+')';
  need(typeof value==='number');
  const b=Buffer.alloc(8);b.writeDoubleBE(value);return 'D::Number(f64::from_bits(0x'+b.toString('hex')+'))';
}
export function atom(value){need(typeof value!=='string'||value.length<=1048576);return {kind:'scalar',value,code:scalarCode(value)};}
const primitive=v=>{need(v?.kind==='scalar');return v.value;};
function ordered(entries){
  const index=s=>/^(?:0|[1-9]\d*)$/.test(s)&&Number(s)<4294967295?Number(s):Infinity;
  return [...entries].sort(([a],[b])=>index(a)-index(b));
}
function fields(v){
  if(v.kind==='object')return ordered(v.fields);
  if(v.kind==='array')return v.items.map((x,i)=>[String(i),x]);
  if(v.kind==='scalar')return typeof v.value==='string'?units(v.value).map((x,i)=>[String(i),atom(String.fromCharCode(x))]):[];
  throw pending;
}
function get(v,k){
  if(v.kind==='object')return need(v.fields.get(k));
  const array=v.kind==='array',s=array?v.items:primitive(v);
  need(array||typeof s==='string');
  if(k==='length')return atom(s.length);
  need(/^(?:0|[1-9]\d*)$/.test(k)&&Number(k)<s.length);
  return array?s[Number(k)]:atom(s[Number(k)]);
}
const arithmetic=new Map([[S.PlusToken,(a,b)=>a+b],[S.MinusToken,(a,b)=>a-b],[S.AsteriskToken,(a,b)=>a*b],
  [S.AsteriskAsteriskToken,(a,b)=>a**b],[S.SlashToken,(a,b)=>a/b],[S.PercentToken,(a,b)=>a%b],
  [S.EqualsEqualsEqualsToken,(a,b)=>a===b],[S.ExclamationEqualsEqualsToken,(a,b)=>a!==b],
  [S.LessThanToken,(a,b)=>a<b],[S.LessThanEqualsToken,(a,b)=>a<=b],[S.GreaterThanToken,(a,b)=>a>b],[S.GreaterThanEqualsToken,(a,b)=>a>=b]]);
const methods=new Map([
  ['slice',[0,2]],['substring',[0,2]],['startsWith',[1,2]],['endsWith',[1,2]],['includes',[1,2]],
  ['indexOf',[1,2]],['trim',[0,0]],['trimStart',[0,0]],['trimEnd',[0,0]],['charAt',[0,1]],['charCodeAt',[0,1]],
  ['concat',[0,32]],['split',[0,2]],
]);

// Evaluate a closed data expression without executing source or calling a property
// on a source-supplied object. Every fresh array/object has its own prior Rust
// declaration, so copying a property or spreading an object copies its reference.
export function dataExpressions(names,materialize) {
  const ops=new Set(),reads=new Set(),inputs=new Set();
  let budget=120000;
  function allocation(kind,parts){
    need((budget-=parts.length+1)>=0);
    const v=kind==='array'?{kind,items:parts}:{kind,fields:new Map(parts)};
    const code=kind==='array'?'D::Array(&['+parts.map(p=>p.code).join(', ')+'])':
      'D::Object(&['+parts.map(([k,x])=>{need(k.isWellFormed());return '('+rustString(k)+', '+x.code+')';}).join(', ')+'])';
    return {...v,code:materialize(code)};
  }
  function run(node,env) {
    need(budget-->0);const n=plain(node);need(n);
    if(ts.isStringLiteralLike(n))return atom(n.text);
    if(ts.isNumericLiteral(n))return atom(Number(n.text));
    if(n.kind===S.TrueKeyword||n.kind===S.FalseKeyword)return atom(n.kind===S.TrueKeyword);
    if(n.kind===S.NullKeyword)return atom(null);
    if(ts.isIdentifier(n)){reads.add(n.text);const value=need(env.get(n.text));if(value.declarator)inputs.add(value.declarator);return value;}
    if(ts.isPrefixUnaryExpression(n)){
      const a=primitive(run(n.operand,env));ops.add('unary');
      if(n.operator===S.ExclamationToken)return atom(!a);
      if(n.operator===S.MinusToken)return atom(-a);
      if(n.operator===S.PlusToken)return atom(+a);
      if(n.operator===S.TildeToken)return atom(~a);
      throw pending;
    }
    if(ts.isBinaryExpression(n)&&arithmetic.has(n.operatorToken.kind)){
      const a=primitive(run(n.left,env)),b=primitive(run(n.right,env));ops.add('binary');
      return atom(arithmetic.get(n.operatorToken.kind)(a,b));
    }
    if(ts.isTemplateExpression(n)){
      let s=n.head.text;for(const part of n.templateSpans){s+=String(primitive(run(part.expression,env)))+part.literal.text;need(s.length<=1048576);}
      ops.add('template');return atom(s);
    }
    if(ts.isArrayLiteralExpression(n)){
      const items=[];
      for(const e of n.elements){
        if(ts.isSpreadElement(e)){
          const v=run(e.expression,env);ops.add('array-spread');
          if(v.kind==='array')for(const x of v.items)items.push(x);
          else {const s=primitive(v);need(typeof s==='string');for(const ch of s)items.push(atom(ch));}
        }else items.push(run(e,env));
      }
      return allocation('array',items);
    }
    if(ts.isObjectLiteralExpression(n)){
      const parts=[];
      for(const p of n.properties){
        if(ts.isSpreadAssignment(p)){ops.add('object-spread');for(const pair of fields(run(p.expression,env)))parts.push(pair);continue;}
        need(ts.isShorthandPropertyAssignment(p)||ts.isPropertyAssignment(p));
        need(!p.objectAssignmentInitializer);
        let k;
        if(ts.isComputedPropertyName(p.name)){k=String(primitive(run(p.name.expression,env)));ops.add('computed-key');}
        else {need(ts.isIdentifier(p.name)||ts.isStringLiteralLike(p.name)||ts.isNumericLiteral(p.name));k=ts.isNumericLiteral(p.name)?String(Number(p.name.text)):p.name.text;
          need(k!=='__proto__'||ts.isShorthandPropertyAssignment(p));}
        parts.push([k,run(p.initializer??p.name,env)]);
      }
      return allocation('object',parts);
    }
    if(ts.isPropertyAccessExpression(n)||ts.isElementAccessExpression(n)){
      const v=run(n.expression,env);ops.add('property-read');
      const k=ts.isPropertyAccessExpression(n)?n.name.text:String(primitive(run(n.argumentExpression,env)));
      return get(v,k);
    }
    if(ts.isCallExpression(n)&&!n.questionDotToken) {
      const f=plain(n.expression);need(ts.isPropertyAccessExpression(f)&&!f.questionDotToken);
      const method=f.name.text,receiver=plain(f.expression), args=n.arguments;
      if(ts.isIdentifier(receiver)&&receiver.text==='Object'&&!names.has('Object')&&!env.has('Object')){
        need(['values','keys','entries'].includes(method)&&args.length===1);
        const obj=run(args[0],env);need(obj.kind==='array'||obj.kind==='object');ops.add('Object.'+method);
        return allocation('array',fields(obj).map(([k,v])=>method==='keys'?atom(k):method==='values'?v:allocation('array',[atom(k),v])));
      }
      const value=run(receiver,env);
      if(value.kind==='array'){
        if(['map','flatMap','filter'].includes(method)){
          const fn=args[0];need(args.length===1&&ts.isArrowFunction(fn)&&!fn.modifiers&&!fn.typeParameters&&
            !ts.isBlock(fn.body)&&fn.parameters.length>=1&&fn.parameters.length<=2&&
            fn.parameters.every(p=>ts.isIdentifier(p.name)&&!p.initializer&&!p.dotDotDotToken&&!p.modifiers));
          const vars=fn.parameters.map(p=>p.name.text);need(new Set(vars).size===vars.length);
          const items=[];ops.add('array.'+method);
          for(const [i,v] of value.items.entries()){
            const scope=new Map(env).set(vars[0],v);if(vars.length>1)scope.set(vars[1],atom(i));
            const mapped=run(fn.body,scope);
            if(method==='filter'){if(mapped.kind!=='scalar'||mapped.value)items.push(v);}
            else if(method==='flatMap'&&mapped.kind==='array')for(const x of mapped.items)items.push(x);
            else items.push(mapped);
          }
          return allocation('array',items);
        }
        const nums=args.map(x=>primitive(run(x,env)));
        if(method==='slice'&&nums.length<=2){ops.add('array.slice');return allocation('array',value.items.slice(...nums));}
        if(method==='join'&&nums.length<=1){
          const xs=value.items.map(primitive),sep=nums.length?String(nums[0]):',';
          need(xs.reduce((size,x)=>size+(x===null?0:String(x).length),0)+Math.max(0,xs.length-1)*sep.length<=1048576);
          ops.add('array.join');return atom(xs.join(...nums));
        }
        throw pending;
      }
      const s=primitive(value),arity=methods.get(method);need(typeof s==='string'&&arity&&args.length>=arity[0]&&args.length<=arity[1]);
      const values=args.map(n=>primitive(run(n,env)));
      const result=String.prototype[method].apply(s,values);ops.add('string.'+method);
      return Array.isArray(result)?allocation('array',result.map(atom)):atom(result);
    }
    throw pending;
  }
  return {run,ops,reads,inputs};
}
