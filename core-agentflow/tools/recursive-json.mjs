import ts from 'typescript';

// Only fold a recursive alias when its leaves are precisely the six JSON shapes.
// The element and dictionary value must both refer back to this very alias.
export function recursiveJsonAlias(owner,declarations,shadowed) {
  if (!ts.isTypeAliasDeclaration(owner) || owner.typeParameters) return false;
  const name=owner.name.text, shapes=new Set();
  function unwrap(node) {
    while (node && (ts.isParenthesizedTypeNode(node) ||
      ts.isTypeOperatorNode(node) && node.operator===ts.SyntaxKind.ReadonlyKeyword)) node=node.type;
    return node;
  }
  const self=node=>{
    node=unwrap(node);
    return node && ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName) && !node.typeArguments && node.typeName.text===name;
  };
  function dictionary(members) {
    if (members.length!==1 || !ts.isIndexSignatureDeclaration(members[0])) return false;
    const field=members[0], params=field.parameters;
    return params.length===1 && params[0].type?.kind===ts.SyntaxKind.StringKeyword && self(field.type);
  }
  function inspect(node,seen) {
    node=unwrap(node);
    if (!node) return false;
    if (ts.isUnionTypeNode(node)) return node.types.every(arm=>inspect(arm,seen));
    if (ts.isLiteralTypeNode(node) && node.literal.kind===ts.SyntaxKind.NullKeyword) { shapes.add('null'); return true; }
    for (const [kind,label] of [[ts.SyntaxKind.BooleanKeyword,'boolean'],[ts.SyntaxKind.NumberKeyword,'number'],[ts.SyntaxKind.StringKeyword,'string']]) {
      if (node.kind===kind) { shapes.add(label); return true; }
    }
    if (ts.isArrayTypeNode(node) && self(node.elementType)) { shapes.add('array'); return true; }
    if (ts.isTypeLiteralNode(node) && dictionary(node.members)) { shapes.add('object'); return true; }
    if (!ts.isTypeReferenceNode(node) || !ts.isIdentifier(node.typeName)) return false;
    const ref=node.typeName.text, args=node.typeArguments;
    if (args && !shadowed.has(ref)) {
      if (['Array','ReadonlyArray'].includes(ref) && args.length===1 && self(args[0])) { shapes.add('array'); return true; }
      if (ref==='Record' && args.length===2 && args[0].kind===ts.SyntaxKind.StringKeyword && self(args[1])) { shapes.add('object'); return true; }
    }
    const target=declarations.get(ref);
    if (!target || args || target.typeParameters || seen.has(target)) return false;
    if (ts.isInterfaceDeclaration(target)) {
      if (target.heritageClauses?.length || !dictionary(target.members)) return false;
      shapes.add('object'); return true;
    }
    return inspect(target.type,new Set([...seen,target]));
  }
  return inspect(owner.type,new Set([owner])) && shapes.size===6;
}
