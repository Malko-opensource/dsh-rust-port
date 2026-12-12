import ts from 'typescript';
import {proof} from './public-type-graph.mjs';

// Distribute an intersection over at most one literal union. A named base has
// to keep its own original declaration and will be stored as a live view.
export function recordProducts(t){
  const plain=n=>ts.isParenthesizedTypeNode(n)?plain(n.type):n;
  const factors=t.types.map(plain),split=factors.filter(ts.isUnionTypeNode);
  proof(split.length<=1);
  const arms=split.length?split[0].types.map(plain):[undefined];
  return arms.map(arm=>{
    const properties=[],names=new Set();
    let base;
    for(const f of factors){
      const part=f===split[0]?arm:f;
      if(ts.isTypeReferenceNode(part)){
        proof(!base&&!part.typeArguments);base=part;continue;
      }
      proof(ts.isTypeLiteralNode(part)&&part.members.length);
      for(const m of part.members){
        proof(ts.isPropertySignature(m)&&m.type&&(ts.isIdentifier(m.name)||ts.isStringLiteral(m.name))&&!names.has(m.name.text));
        properties.push(m);names.add(m.name.text);
      }
    }
    proof(properties.length);return {shape:ts.factory.createTypeLiteralNode(properties),base,names};
  });
}
