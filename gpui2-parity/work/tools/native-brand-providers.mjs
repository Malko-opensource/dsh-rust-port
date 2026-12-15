import ts from 'typescript';

const K=ts.SyntaxKind;
const mods=(n,...flags)=>(n.modifiers??[]).length===flags.length&&flags.every(flag=>n.modifiers.some(m=>m.kind===flag));
const ref=(n,name)=>n&&ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&n.typeName.text===name&&!n.typeArguments;
const cleanParameter=p=>p&&ts.isIdentifier(p.name)&&!p.dotDotDotToken&&!p.questionToken&&!p.initializer&&!p.modifiers;
const ident=n=>n&&ts.isIdentifier(n);

// Recognize a complete, inert module carrying compiler-only brands. The exact
// primitive representation and identity body, rather than the import spelling,
// authorize direct calls to the corresponding Rust primitive helper.
export function primitiveBrandProviders(file){
  if(file.isDeclarationFile||file.parseDiagnostics.length||!ts.isExternalModule(file)||!file.text.includes('unique'))return;
  const markers=new Set(),labels=new Map(),names=new Set(),functions=[];
  for(const s of file.statements){
    if(ts.isEmptyStatement(s))continue;
    let name=s.name?.text;
    if(ts.isVariableStatement(s)){
      const d=s.declarationList.declarations[0];
      if(!mods(s,K.DeclareKeyword)||!(s.declarationList.flags&ts.NodeFlags.Const)||s.declarationList.declarations.length!==1||
        !ident(d.name)||d.initializer||!d.type||!ts.isTypeOperatorNode(d.type)||d.type.operator!==K.UniqueKeyword||d.type.type.kind!==K.SymbolKeyword)return;
      name=d.name.text;markers.add(name);
    }else if(!(ts.isFunctionDeclaration(s)||ts.isTypeAliasDeclaration(s))||!name||!mods(s,K.ExportKeyword))return;
    if(names.has(name))return;names.add(name);
  }
  for(const s of file.statements)if(ts.isTypeAliasDeclaration(s)){
    const p=s.typeParameters?.[0],body=s.type,prim=body.types?.[0]?.kind,m=body.types?.[1]?.members?.[0];
    if(s.typeParameters?.length!==1||p.default||p.modifiers||p.constraint?.kind!==K.StringKeyword||
      !ts.isIntersectionTypeNode(body)||body.types.length!==2||![K.StringKeyword,K.NumberKeyword].includes(prim)||
      !ts.isTypeLiteralNode(body.types[1])||body.types[1].members.length!==1||!m||!ts.isPropertySignature(m)||
      !mods(m,K.ReadonlyKeyword)||m.questionToken||!ts.isComputedPropertyName(m.name)||!ident(m.name.expression)||
      !markers.has(m.name.expression.text)||!ref(m.type,p.name.text))return;
    labels.set(s.name.text,{kind:prim===K.StringKeyword?'string':'number',marker:m.name.expression.text});
  }
  for(const s of file.statements)if(ts.isFunctionDeclaration(s)){
    const t=s.typeParameters?.[0],p=s.parameters[0],c=t?.constraint,b=s.body?.statements[0];
    const label=ts.isTypeReferenceNode(c??{})&&ident(c.typeName)&&labels.get(c.typeName.text);
    if(s.asteriskToken||s.typeParameters?.length!==1||t.default||t.modifiers||!label||c.typeArguments?.length!==1||c.typeArguments[0].kind!==K.StringKeyword||
      !ref(s.type,t.name.text)||s.parameters.length!==1||!cleanParameter(p)||p.name.text===t.name.text||
      !p.type||!ts.isUnionTypeNode(p.type)||p.type.types.length!==2||!p.type.types.some(x=>ref(x,t.name.text))||
      !p.type.types.some(x=>x.kind===(label.kind==='string'?K.StringKeyword:K.NumberKeyword))||
      s.body?.statements.length!==1||!b||!ts.isReturnStatement(b)||!b.expression||!ts.isAsExpression(b.expression)||
      !ref(b.expression.type,t.name.text)||!ident(b.expression.expression)||b.expression.expression.text!==p.name.text)return;
    functions.push({name:s.name.text,primitive:label.kind,marker:label.marker,range:[s.getStart(file),s.end],rust:'crate::brand::brand_'+label.kind});
  }
  return functions.length?functions:undefined;
}
