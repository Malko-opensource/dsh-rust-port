import ts from 'typescript';
import {identifier,requireShape as need,text} from './native-host-types.mjs';

function literal(n,type){
  if(type.kind==='string'&&ts.isStringLiteralLike(n))return {code:text(n.text),value:n.text};
  if(type.kind==='boolean'&&(n.kind===ts.SyntaxKind.TrueKeyword||n.kind===ts.SyntaxKind.FalseKeyword))
    return {code:String(n.kind===ts.SyntaxKind.TrueKeyword),value:n.kind===ts.SyntaxKind.TrueKeyword};
  if(type.kind==='number'&&ts.isNumericLiteral(n)){const v=Number(n.text),b=Buffer.alloc(8);b.writeDoubleBE(v);return {code:'f64::from_bits(0x'+b.toString('hex')+')',numberBits:b.toString('hex')};}
  need(false);
}

// Dense array creation invokes its operands from left to right. The verified intrinsic filter
// preserves the remaining element references. The allocation belongs to the source module instance.
export function filteredHostBinding(decl,checker,resolveType,callOwner){
  need(ts.isIdentifier(decl.name)&&identifier(decl.name.text)&&decl.initializer&&decl.type);
  const type=resolveType(decl.type);need(['array','readonlyArray'].includes(type.kind));
  const call=decl.initializer;need(ts.isCallExpression(call)&&!call.questionDotToken&&!call.typeArguments&&call.arguments.length===1);
  const access=call.expression;need(ts.isPropertyAccessExpression(access)&&!access.questionDotToken&&access.name.text==='filter'&&ts.isArrayLiteralExpression(access.expression));
  const filter=checker.getResolvedSignature(call)?.declaration;
  need(filter&&ts.isInterfaceDeclaration(filter.parent)&&['Array','ReadonlyArray'].includes(filter.parent.name.text)&&
    /[\\/]typescript[\\/]lib[\\/]lib\.[\w.-]+\.d\.ts$/.test(filter.getSourceFile().fileName));
  const fn=call.arguments[0];need(ts.isArrowFunction(fn)&&!fn.modifiers?.length&&!fn.typeParameters&&fn.parameters.length===1);
  const p=fn.parameters[0],b=fn.body;need(ts.isIdentifier(p.name)&&!p.initializer&&!p.dotDotDotToken&&ts.isBinaryExpression(b)&&b.operatorToken.kind===ts.SyntaxKind.ExclamationEqualsEqualsToken);
  need(ts.isIdentifier(b.left)&&checker.getSymbolAtLocation(b.left)===checker.getSymbolAtLocation(p.name)&&ts.isIdentifier(b.right)&&checker.isUndefinedSymbol(checker.getSymbolAtLocation(b.right)));
  const uses=[],entries=[];
  for(const n of access.expression.elements){
    need(ts.isCallExpression(n)&&!n.questionDotToken&&!n.typeArguments&&ts.isIdentifier(n.expression));
    const owner=need(callOwner(n.expression));need(owner.kind==='function'&&owner.result?.kind==='optional'&&owner.result.inner.rust===type.inner.rust&&owner.args.length===n.arguments.length);
    const args=n.arguments.map((arg,i)=>literal(arg,owner.args[i].type));
    uses.push(owner);entries.push({origin:owner.path,name:owner.name,rust:owner.rust,arguments:args.map(({code,...v})=>v),call:owner.invoke(args.map(a=>a.code))});
  }
  need(entries.length);
  const rustName='k_'+decl.name.text,rust='crate::public_types::'+(type.kind==='array'?'NativeArray':'ReadonlyArray');
  const code='{ let mut slots=Vec::new(); '+entries.map(e=>'if let crate::public_types::MaybeUndefined::Value(item) = '+e.call+' { slots.push(crate::public_types::MaybeMissing::Present(item)); }').join(' ')+' '+rust+'::new(slots) }';
  return {name:decl.name.text,rustName,type,uses,entries:entries.map(({call,...r})=>r),code,range:[decl.getStart(),decl.end]};
}
