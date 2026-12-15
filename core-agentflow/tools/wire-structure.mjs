import ts from 'typescript';

// These operations need the actual named fields. A dictionary, union, class
// or open interface cannot be treated as an enumerated record.
export function recordStructures(declarations, imports, shadowed, importedFields, augmented, finiteDomain, ambiguous=new Set()) {
  const targets=new WeakMap();
  function foreign(ref) {
    const fields=importedFields(ref.path,ref.name);
    return fields?.map(({member,target})=>{
      // Each module has its own lexical scope. Keep the defining Rust type for
      // imported properties, including nested records and private local aliases.
      const local=ts.factory.createPropertySignature(member.modifiers,member.name,member.questionToken,member.type);
      targets.set(local,target);
      return local;
    });
  }
  function unique(members) {
    const names=new Set();
    for(const m of members){
      if(!(ts.isPropertySignature(m)||ts.isMethodSignature(m)) || !m.name ||
        !(ts.isIdentifier(m.name)||ts.isStringLiteral(m.name)) || !m.name.text.isWellFormed() || names.has(m.name.text))return;
      names.add(m.name.text);
    }
    return members;
  }
  function local(decl,seen) {
    if(!decl || decl.typeParameters || seen.has(decl) || augmented(decl.name.text))return;
    const next=new Set([...seen,decl]);
    if(ts.isTypeAliasDeclaration(decl))return members(decl.type,next);
    const base=[];
    for(const clause of decl.heritageClauses??[])for(const ref of clause.types){
      const parent=members(ref,next);
      if(!parent)return;
      base.push(...parent);
    }
    return unique([...base,...decl.members]);
  }
  function keys(type,seen) {
    if(ts.isParenthesizedTypeNode(type))return keys(type.type,seen);
    if(ts.isLiteralTypeNode(type) && ts.isStringLiteral(type.literal))return new Set([type.literal.text]);
    if(ts.isUnionTypeNode(type)){
      const arms=type.types.map(t=>keys(t,seen));
      if(arms.every(Boolean))return new Set(arms.flatMap(arm=>[...arm]));
    }
    if(ts.isTypeOperatorNode(type) && type.operator===ts.SyntaxKind.KeyOfKeyword){
      const fields=members(type.type,seen);
      return fields && new Set(fields.map(m=>m.name.text));
    }
    if(ts.isTypeReferenceNode(type) && ts.isIdentifier(type.typeName) && !type.typeArguments){
      const id=type.typeName.text,decl=declarations.get(id),ref=imports.get(id);
      if(decl && ts.isTypeAliasDeclaration(decl) && !decl.typeParameters && !seen.has(decl)){
        const result=keys(decl.type,new Set([...seen,decl]));
        if(result)return result;
      }
      const values=ref?finiteDomain(ref.path,ref.name)?.values:finiteDomain(null,id)?.values;
      if(values)return new Set(values);
    }
  }
  // Only enumerate a closed record specialization. Resolve arguments at the use
  // site, and substitute names solely in type-reference positions in the template.
  // Nested binders (mapped/infer/function types), open interfaces and recursive
  // templates need a different representation and must not leak a free parameter.
  const templateSafety=new Map();
  function templateSafe(decl) {
    if(templateSafety.has(decl))return templateSafety.get(decl);
    const visited=new Set();
    function reaches(candidate){
      if(visited.has(candidate))return false;
      visited.add(candidate);
      const params=new Set(candidate.typeParameters?.map(p=>p.name.text));
      function reference(n){
        const name=ts.isTypeReferenceNode(n)?n.typeName:ts.isExpressionWithTypeArguments(n)?n.expression:undefined;
        if(name&&ts.isIdentifier(name)&&!params.has(name.text)){
          const ref=declarations.get(name.text);
          if(ref===decl||ref&&reaches(ref))return true;
        }
        return ts.forEachChild(n,reference);
      }
      return ts.isTypeAliasDeclaration(candidate)?reference(candidate.type):
        [...(candidate.heritageClauses??[]),...candidate.members].some(reference);
    }
    const safe=!reaches(decl);templateSafety.set(decl,safe);return safe;
  }
  function fieldType(n){
    if(ts.isParenthesizedTypeNode(n)||ts.isArrayTypeNode(n))return fieldType(n.type??n.elementType);
    if(ts.isTypeOperatorNode(n))return n.operator===ts.SyntaxKind.ReadonlyKeyword&&fieldType(n.type);
    if(ts.isTypeReferenceNode(n))return ts.isIdentifier(n.typeName)&&(!n.typeArguments||n.typeArguments.every(fieldType));
    if(ts.isUnionTypeNode(n)||ts.isIntersectionTypeNode(n))return n.types.every(fieldType);
    if(ts.isTypeLiteralNode(n))return n.members.every(field);
    if(ts.isTupleTypeNode(n))return n.elements.every(e=>!ts.isNamedTupleMember(e)&&!ts.isRestTypeNode(e)&&fieldType(e));
    return ts.isLiteralTypeNode(n)||[ts.SyntaxKind.StringKeyword,ts.SyntaxKind.NumberKeyword,ts.SyntaxKind.BooleanKeyword,
      ts.SyntaxKind.NeverKeyword,ts.SyntaxKind.UndefinedKeyword].includes(n.kind);
  }
  function field(m){return ts.isPropertySignature(m)&&m.type&&
    (ts.isIdentifier(m.name)||ts.isStringLiteral(m.name))&&fieldType(m.type);}
  function atoms(n,seen=new Set()){
    if(ts.isParenthesizedTypeNode(n))return atoms(n.type,seen);
    if(ts.isUnionTypeNode(n)){const arms=n.types.map(t=>atoms(t,seen));return arms.every(Boolean)?arms.flat():undefined;}
    if(ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&!n.typeArguments){
      const name=n.typeName.text,decl=declarations.get(name);
      if(!decl||ambiguous.has(name)||augmented(name)||seen.has(decl)||decl.typeParameters)return;
      if(ts.isInterfaceDeclaration(decl))return ['ref:'+name];
      return atoms(decl.type,new Set([...seen,decl]));
    }
    if([ts.SyntaxKind.StringKeyword,ts.SyntaxKind.NumberKeyword,ts.SyntaxKind.BooleanKeyword].includes(n.kind))return ['primitive:'+n.kind];
    if(ts.isLiteralTypeNode(n)){
      const value=n.literal;
      if(ts.isStringLiteral(value))return ['literal-string:'+value.text];
      const negative=ts.isPrefixUnaryExpression(value)&&value.operator===ts.SyntaxKind.MinusToken;
      const number=negative?value.operand:value;
      if(ts.isNumericLiteral(number)&&Number.isSafeInteger(Number(number.text)))return ['literal-number:'+(Number(number.text)*(negative?-1:1))];
      if([ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(value.kind))return ['literal:'+value.kind];
    }
  }
  function specialize(decl,args){
    const name=decl.name.text,params=decl.typeParameters;
    if(!params||args.length!==params.length||augmented(name)||ambiguous.has(name)||!args.every(fieldType)||
       !templateSafe(decl)||params.some(p=>p.default||p.modifiers?.length))return;
    function openArg(n){
      return ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&
        (ambiguous.has(n.typeName.text)&&declarations.has(n.typeName.text)||augmented(n.typeName.text))||ts.forEachChild(n,openArg);
    }
    if(args.some(openArg))return;
    const env=new Map(params.map((p,i)=>[p.name.text,args[i]]));
    if(env.size!==params.length)return;
    for(const [i,param] of params.entries())if(param.constraint){
      // Nominally identical local types or subsets of a named finite union.
      // General TS structural subtyping requires the original checker.
      function captures(n){return ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&env.has(n.typeName.text)||ts.forEachChild(n,captures);}
      if(captures(param.constraint))return;
      const allowed=atoms(param.constraint),actual=atoms(args[i]);
      if(!allowed||!actual||actual.some(v=>!allowed.includes(v)))return;
    }
    const fields=ts.isInterfaceDeclaration(decl)?!decl.heritageClauses&&decl.members:
      ts.isTypeLiteralNode(decl.type)?decl.type.members:undefined;
    const used=new Set();
    function openTemplate(n){
      if(ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)){
        const name=n.typeName.text;
        if(env.has(name)){
          if(n.typeArguments)return true;
          used.add(name);
        }else if(declarations.has(name)&&(ambiguous.has(name)||augmented(name)||!declarations.get(name)))return true;
      }
      return ts.forEachChild(n,openTemplate);
    }
    if(!fields||!fields.every(field)||fields.some(openTemplate)||used.size!==env.size)return;
    const result=ts.transform(ts.factory.createTypeLiteralNode(fields),[context=>node=>{
      function substitute(n){
        if(ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&env.has(n.typeName.text)){
          return env.get(n.typeName.text);
        }
        return ts.visitEachChild(n,substitute,context);
      }
      return ts.visitNode(node,substitute);
    }]);
    try{return unique([...result.transformed[0].members]);}finally{result.dispose();}
  }
  function members(node,seen=new Set()) {
    if(ts.isParenthesizedTypeNode(node))return members(node.type,seen);
    if(ts.isTypeLiteralNode(node))return unique([...node.members]);
    if(ts.isIntersectionTypeNode(node)){
      const arms=node.types.map(n=>members(n,seen));
      return arms.every(Boolean)?unique(arms.flat()):undefined;
    }
    const id=ts.isTypeReferenceNode(node)?node.typeName:ts.isExpressionWithTypeArguments(node)?node.expression:undefined;
    if(!id || !ts.isIdentifier(id))return;
    const name=id.text,args=node.typeArguments;
    if(!args){
      if(declarations.has(name))return local(declarations.get(name),seen);
      const ref=imports.get(name);
      return ref && foreign(ref);
    }
    const decl=declarations.get(name);
    if(decl?.typeParameters)return specialize(decl,args);
    if(shadowed.has(name))return;
    if(name==='Readonly' && args.length===1)return members(args[0],seen);
    if(name==='Record' && args.length===2){
      const names=keys(args[0],seen);
      return names && [...names].map(key=>ts.factory.createPropertySignature(undefined,ts.factory.createStringLiteral(key),undefined,args[1]));
    }
    if((name==='Pick'||name==='Omit') && args.length===2){
      const selected=keys(args[1],seen),fields=members(args[0],seen);
      if(!selected||!fields)return;
      if(name==='Pick' && [...selected].some(key=>!fields.some(m=>m.name.text===key)))return;
      return fields.filter(m=>selected.has(m.name.text)===(name==='Pick'));
    }
    if((name==='Partial'||name==='Required') && args.length===1){
      const fields=members(args[0],seen);
      if(!fields)return;
      const optional=name==='Partial';
      const result=[];
      for(const m of fields){
        if(!ts.isPropertySignature(m) || !m.type)return;
        if(Boolean(m.questionToken)===optional){result.push(m);continue;}
        if(!optional && (m.type.kind===ts.SyntaxKind.UndefinedKeyword ||
          ts.isUnionTypeNode(m.type) && m.type.types.some(n=>n.kind===ts.SyntaxKind.UndefinedKeyword)))return;
        const copy=ts.factory.updatePropertySignature(m,m.modifiers,m.name,optional?ts.factory.createToken(ts.SyntaxKind.QuestionToken):undefined,m.type);
        if(targets.has(m))targets.set(copy,targets.get(m));
        result.push(copy);
      }
      return result;
    }
  }
  return {members,unique,interfaceMembers:decl=>local(decl,new Set()),target:member=>targets.get(member)};
}
