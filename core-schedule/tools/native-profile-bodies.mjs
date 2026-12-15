import ts from 'typescript';
import {binding,untyped} from './electron-forwarding-shape.mjs';
import {identifier} from './native-import-owners.mjs';
import {units} from './language.mjs';

const K=ts.SyntaxKind,miss=Symbol('unsupported source operation');
const need=x=>{if(!x)throw miss;return x;};
const param=p=>p&&ts.isIdentifier(p.name)&&!p.dotDotDotToken&&!p.questionToken&&!p.initializer&&!p.modifiers;
const unitsCode=s=>'&['+units(s).join(',')+']';
const prop=(n,id)=>ts.isPropertyAccessExpression(n)&&n.name.text===id&&!n.questionDotToken;
const raw=n=>{while(n&&ts.isParenthesizedExpression(n))n=n.expression;return n;};
const op=(n,k)=>ts.isBinaryExpression(n)&&n.operatorToken.kind===k;
const symbol=(c,n)=>c.getSymbolAtLocation(n);
const same=(c,n,s)=>ts.isIdentifier(n)&&symbol(c,n)===s;
function method(c,n,owner,name){return prop(n,name)&&ts.isIdentifier(n.expression)&&n.expression.text===owner&&!binding(n.expression,c);}
function base(f){
  const n=f.node,p=n.parameters[0];need(ts.isFunctionDeclaration(n)&&identifier(n.name?.text)&&n.body?.statements.length&&n.parameters.length===1&&param(p)&&
    !n.asteriskToken&&!n.typeParameters&&!n.modifiers?.some(m=>m.kind!==K.ExportKeyword));return {n,p,name:n.name.text,vis:f.exported?'pub':'pub(crate)'};
}
function propertyGuard(f,file,c,typeOwner){
  const {n,p,name,vis}=base(f),input=symbol(c,p.name);need(input&&p.type?.kind===K.UnknownKeyword&&n.type&&ts.isTypePredicateNode(n.type)&&
    !n.type.assertsModifier&&ts.isIdentifier(n.type.parameterName)&&n.type.parameterName.text===p.name.text&&n.type.type&&ts.isTypeReferenceNode(n.type.type)&&
    ts.isIdentifier(n.type.type.typeName)&&!n.type.type.typeArguments);
  const owner=need(typeOwner(n.type.type.typeName)),ss=n.body.statements;
  const guard=ss[0],ret=ss.at(-1);need(ts.isIfStatement(guard)&&!guard.elseStatement&&ts.isReturnStatement(guard.thenStatement)&&
    guard.thenStatement.expression?.kind===K.FalseKeyword&&ts.isReturnStatement(ret)&&ret.expression);
  const cond=raw(guard.expression);need(op(cond,K.BarBarToken));const left=raw(cond.left),right=raw(cond.right);
  need(op(left,K.EqualsEqualsEqualsToken)&&same(c,raw(left.left),input)&&raw(left.right).kind===K.NullKeyword&&op(right,K.AmpersandAmpersandToken));
  const typeNot=(n,kind)=>op(n,K.ExclamationEqualsEqualsToken)&&ts.isTypeOfExpression(n.left)&&same(c,raw(n.left.expression),input)&&ts.isStringLiteral(n.right)&&n.right.text===kind;
  need(typeNot(raw(right.left),'object')&&typeNot(raw(right.right),'function'));
  const names=new Map([[input,'value']]),reads=[],lines=['    let Some(get) = value.getter() else { return Ok(false); };'];
  function value(node){
    const x=raw(node);if(ts.isIdentifier(x))return need(names.get(symbol(c,x)));
    need(ts.isCallExpression(x)&&!x.questionDotToken&&!x.typeArguments&&x.arguments.length===2&&method(c,x.expression,'Reflect','get')&&same(c,raw(x.arguments[0]),input));
    const k=raw(x.arguments[1]);let kind,word;
    if(ts.isStringLiteralLike(k)){kind='Text';word=k.text;}
    else{need(ts.isCallExpression(k)&&!k.typeArguments&&!k.questionDotToken&&k.arguments.length===1&&method(c,k.expression,'Symbol','for')&&ts.isStringLiteralLike(k.arguments[0]));kind='RegisteredSymbol';word=k.arguments[0].text;}
    reads.push([kind,word]);return 'get(crate::native_property_values::PropertyKey::'+kind+'('+unitsCode(word)+'))?';
  }
  function bool(node){
    const x=raw(node);need(ts.isBinaryExpression(x));const k=x.operatorToken.kind;
    if(k===K.AmpersandAmpersandToken||k===K.BarBarToken)return '('+bool(x.left)+(k===K.AmpersandAmpersandToken?' && ':' || ')+bool(x.right)+')';
    need(k===K.EqualsEqualsEqualsToken||k===K.ExclamationEqualsEqualsToken);const inverse=k===K.ExclamationEqualsEqualsToken?'!':'';
    if(ts.isTypeOfExpression(raw(x.left))){need(ts.isStringLiteralLike(x.right)&&['object','function','symbol','string','number','boolean','bigint','undefined'].includes(x.right.text));return '('+value(raw(x.left).expression)+').js_typeof() '+(inverse?'!=':'==')+' '+JSON.stringify(x.right.text);}
    const a=value(x.left);
    if(x.right.kind===K.NullKeyword)return inverse+'('+a+').is_null()';
    need([K.TrueKeyword,K.FalseKeyword].includes(x.right.kind));return inverse+'('+a+').is_boolean('+String(x.right.kind===K.TrueKeyword)+')';
  }
  for(const st of ss.slice(1,-1)){
    need(ts.isVariableStatement(st)&&!st.modifiers&&(st.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&st.declarationList.declarations.length===1);
    const d=st.declarationList.declarations[0];need(ts.isIdentifier(d.name)&&d.initializer&&(!d.type||d.type.kind===K.UnknownKeyword));
    const ix='field'+names.size,expr=value(d.initializer);lines.push('    let '+ix+' = '+expr+';');names.set(symbol(c,d.name),ix);
  }
  lines.push('    Ok('+bool(ret.expression)+')');need(reads.length);
  const e='crate::native_callback_exception::CallbackException',v='crate::native_property_values::PropertyValue',g='crate::native_property_values::Guarded';
  return {name,exported:!!f.exported,operation:'reflect-type-predicate',range:[n.getStart(file),n.end],reads,targetType:owner,full:true,
    domain:'Host values with their actual property observations and standard Reflect and Symbol intrinsics',
    rust:vis+' fn f_'+name+'(value: &'+v+') -> Result<bool, '+e+'> {\n'+lines.join('\n')+'\n}\n'+vis+" fn narrowed_"+name+"(value: &"+v+") -> Result<Option<"+g+"<'_, "+owner.rust+">>, "+e+"> {\n    "+g+'::check(value, f_'+name+')\n}'};
}
export function profileBody(f,file,checker,typeOwner){
  try{return propertyGuard(f,file,checker,typeOwner);}catch(e){if(e!==miss)throw e;}
  try{return depthFirst(f,file,checker);}catch(e){if(e!==miss)throw e;}
}
function depthFirst(f,file,c){
  const {n,p,name,vis}=base(f),s=n.body.statements[0];
  need(n.body.statements.length===1&&ts.isReturnStatement(s)&&s.expression&&p.type&&n.type&&ts.isArrayTypeNode(p.type)&&ts.isArrayTypeNode(n.type)&&
    ts.isTypeReferenceNode(p.type.elementType)&&p.type.elementType.getText()===n.type.elementType.getText());
  const a=raw(s.expression);need(ts.isCallExpression(a)&&!a.typeArguments&&!a.questionDotToken&&a.arguments.length===1&&
    prop(a.expression,'flatMap')&&same(c,a.expression.expression,symbol(c,p.name)));
  const fn=raw(a.arguments[0]);need(ts.isArrowFunction(fn)&&!fn.modifiers&&!fn.typeParameters&&fn.parameters.length===1&&param(fn.parameters[0]));
  const row=symbol(c,fn.parameters[0].name),body=raw(fn.body);need(ts.isArrayLiteralExpression(body)&&body.elements.length===2&&same(c,body.elements[0],row)&&ts.isSpreadElement(body.elements[1]));
  const choose=raw(body.elements[1].expression);need(ts.isConditionalExpression(choose)&&ts.isArrayLiteralExpression(choose.whenFalse)&&!choose.whenFalse.elements.length);
  const test=raw(choose.condition);need(op(test,K.AmpersandAmpersandToken));const flag=raw(test.left),arr=raw(test.right),recurse=raw(choose.whenTrue);
  const member=x=>ts.isPropertyAccessExpression(x)&&!x.questionDotToken&&same(c,x.expression,row)&&identifier(x.name.text);
  need(member(flag)&&ts.isCallExpression(arr)&&!arr.questionDotToken&&!arr.typeArguments&&arr.arguments.length===1&&method(c,arr.expression,'Array','isArray')&&member(arr.arguments[0]));
  need(ts.isCallExpression(recurse)&&!recurse.questionDotToken&&!recurse.typeArguments&&same(c,recurse.expression,symbol(c,n.name))&&recurse.arguments.length===1);
  const child=untyped(recurse.arguments[0]);need(member(child)&&child.name.text===arr.arguments[0].name.text);
  const flagKey=flag.name.text,children=child.name.text;
  const inherited=new Set(Object.getOwnPropertyNames(Object.prototype));need(!inherited.has(flagKey)&&!inherited.has(children));
  return {name,exported:!!f.exported,operation:'recursive-flat-map',range:[n.getStart(file),n.end],flag:flagKey,children,full:false,
    domain:'ordinary dense acyclic data arrays of records with standard intrinsics, within the source stack limit',
    rust:vis+' fn f_'+name+'(rows: &crate::data_values::Value) -> Result<crate::data_values::Value, crate::native_property_values::RowInputError> {\n'+
      '    crate::native_property_values::flatten_rows(rows, '+unitsCode(flagKey)+', '+unitsCode(children)+')\n}'};
}
