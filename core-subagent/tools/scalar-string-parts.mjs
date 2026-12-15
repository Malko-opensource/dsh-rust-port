import ts from 'typescript';

export const partsType='string-parts';
const S=ts.SyntaxKind;
const ordinary=n=>n&&!n.questionDotToken&&!(n.flags&ts.NodeFlags.OptionalChain);
const named=n=>ts.isIdentifier(n)&&/^[A-Za-z_][a-zA-Z_0-9]*$/.test(n.text);

// Only fresh String#split arrays and their pure map/filter results enter this
// representation. It never stands for an externally supplied Array or species.
export function stringPartsExpression(n,env,{lower,typed,truth,own,expr,need}){
  function parts(node){
    if(ts.isParenthesizedExpression(node))return parts(node.expression);
    if(ts.isIdentifier(node)){
      const v=env.get(node.text);return v?.type===partsType?v:undefined;
    }
    if(!ts.isCallExpression(node)||!ordinary(node)||!ts.isPropertyAccessExpression(node.expression)||!ordinary(node.expression))return;
    const {expression:base,name}=node.expression,args=node.arguments;
    if(name.text==='split'&&args.length<=2){
      const input=typed(lower(base,env),'string');
      if(!args.length)return expr(partsType,'vec![('+input+').to_vec()]');
      const delimiter=typed(lower(args[0],env),'string');
      if(args.length===1)return expr(partsType,'crate::scalar_ops::split_units('+input+', '+delimiter+')');
      const limit=typed(lower(args[1],env),'number');
      return expr(partsType,'crate::scalar_ops::split_units_limited('+input+', '+delimiter+', '+limit+')');
    }
    if(!['map','filter'].includes(name.text)||args.length!==1)return;
    const source=parts(base);if(!source)return;
    const {param,result}=callback(args[0]);
    if(name.text==='map'){
      need(result.type==='string');
      return expr(partsType,'('+source.code+').iter().map(|'+param+'| '+own(result)+').collect::<Vec<Vec<u16>>>()');
    }
    return expr(partsType,'('+source.code+').iter().filter(|'+param+'| '+truth(result)+').cloned().collect::<Vec<Vec<u16>>>()');
  }
  function callback(fn){
    need(ts.isArrowFunction(fn)&&!fn.typeParameters&&!fn.modifiers&&fn.parameters.length===1&&!ts.isBlock(fn.body));
    const p=fn.parameters[0];need(named(p.name)&&!p.initializer&&!p.dotDotDotToken&&!p.modifiers&&!p.questionToken);
    const param='piece_'+p.name.text,inside=new Map(env);
    inside.set(p.name.text,{...expr('string',param+'.as_slice()',true),stable:true});
    return {param,result:lower(fn.body,inside)};
  }
  if(ts.isCallExpression(n)&&ordinary(n)&&ts.isPropertyAccessExpression(n.expression)&&ordinary(n.expression)){
    const {expression:base,name}=n.expression,args=n.arguments;
    if(['split','map','filter'].includes(name.text))return parts(n);
    if(!['some','every','join'].includes(name.text))return;
    const src=parts(base);if(!src)return;
    if(name.text==='join'){
      need(args.length<=1);
      return expr('string','crate::scalar_ops::join_units(&('+src.code+'), '+(args.length?typed(lower(args[0],env),'string'):'&[44u16]')+')');
    }
    need(args.length===1);
    const {param,result}=callback(args[0]);
    return expr('boolean','('+src.code+').iter().'+(name.text==='some'?'any':'all')+'(|'+param+'| '+truth(result)+')');
  }
  if(ts.isPropertyAccessExpression(n)&&ordinary(n)&&n.name.text==='length'){
    const src=parts(n.expression);if(src)return expr('number','(('+src.code+').len() as f64)');
  }
  if(ts.isBinaryExpression(n)&&[S.EqualsEqualsEqualsToken,S.ExclamationEqualsEqualsToken].includes(n.operatorToken.kind)){
    let a=n.left,b=n.right;if(ts.isStringLiteralLike(a))[a,b]=[b,a];
    if(!ts.isStringLiteralLike(b)||!ts.isElementAccessExpression(a)||!ordinary(a)||!ts.isNumericLiteral(a.argumentExpression))return;
    const i=Number(a.argumentExpression.text),src=parts(a.expression);
    if(!src||!Number.isSafeInteger(i)||i<0||i>0xffff_fffe)return;
    const comparison='('+src.code+').get('+i+').is_some_and(|piece| piece.as_slice() == '+typed(lower(b,env),'string')+')';
    return expr('boolean',n.operatorToken.kind===S.EqualsEqualsEqualsToken?comparison:'(!'+comparison+')');
  }
}
