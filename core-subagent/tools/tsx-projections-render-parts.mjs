import ts from 'typescript';

const component=n=>ts.isJsxElement(n)||ts.isJsxSelfClosingElement(n);
const unwrap=n=>ts.isParenthesizedExpression(n)?unwrap(n.expression):n;
const opens=n=>ts.isJsxElement(n)?n.openingElement:n;
const primitive=ts.TypeFlags.StringLike|ts.TypeFlags.NumberLike|ts.TypeFlags.BooleanLike|ts.TypeFlags.BigIntLike|
  ts.TypeFlags.Null|ts.TypeFlags.Undefined;
const scalar=type=>(type.isUnion()?type.types:[type]).every(part=>Boolean(part.flags&primitive));

// Capture already evaluated scalar values in original JSX evaluation order. A
// call occurrence has a separate input even if its source text repeats. The
// containing render, branches, hooks, events and cleanup stay with their owner.
export function projectRenderParts(path,{tree,checker,translator},result,{project,options,resolveComponent}){
  if(result.whole||tree.parseDiagnostics.length||tree.pragmas.size&&[...tree.pragmas.keys()].some(k=>k.startsWith('jsx')))return [];
  const bindings=new Map(),names=new Set(),parts=[];
  const occupied=new Set(result.components.map(c=>c.name));
  for(const st of tree.statements){
    if(st.name)names.add(st.name.text);
    if(ts.isVariableStatement(st))for(const d of st.declarationList.declarations)names.add(d.name.getText(tree));
    if(!ts.isImportDeclaration(st)||st.attributes||st.importClause?.isTypeOnly)continue;
    const spec=st.moduleSpecifier.text,cl=st.importClause;
    const put=(id,name)=>{names.add(id.text);bindings.set(checker.getSymbolAtLocation(id),{id,name,spec});};
    if(cl?.name)put(cl.name,'default');
    if(cl?.namedBindings&&ts.isNamedImports(cl.namedBindings))for(const b of cl.namedBindings.elements)
      if(!b.isTypeOnly)put(b.name,(b.propertyName??b.name).text);
  }
  function data(n){
    n=unwrap(n);
    if(ts.isIdentifier(n))return !!checker.getSymbolAtLocation(n);
    if(ts.isPropertyAccessExpression(n)){
      const ds=checker.getSymbolAtLocation(n.name)?.declarations;
      return !!ds?.length&&ds.every(d=>ts.isPropertySignature(d)||ts.isPropertyDeclaration(d)||ts.isPropertyAssignment(d))&&data(n.expression);
    }
    return ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||
      [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(n.kind);
  }
  function sourceInput(n){
    if(!scalar(checker.getTypeAtLocation(n)))return false;
    if(data(n))return true;
    if(ts.isTemplateExpression(n))return n.templateSpans.every(s=>data(s.expression)&&scalar(checker.getTypeAtLocation(s.expression)));
    if(!ts.isCallExpression(n)||n.questionDotToken||!translator?.(checker.getResolvedSignature(n)))return false;
    return (ts.isIdentifier(n.expression)||ts.isPropertyAccessExpression(n.expression)&&data(n.expression.expression))&&
      n.arguments.length===1&&(ts.isStringLiteralLike(n.arguments[0])||ts.isTemplateExpression(n.arguments[0])&&sourceInput(n.arguments[0]));
  }
  function extract(root,owner){
    if(!ts.isIdentifier(opens(root).tagName)||!/^[a-z]/.test(opens(root).tagName.text))return;
    const used=new Set(),edits=[],inputs=[],start=root.getStart(tree);
    let elements=0,category;
    function field(expr){
      const n=unwrap(expr);
      if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||
          [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(n.kind))return true;
      if(ts.isPropertyAccessExpression(n)&&ts.isIdentifier(n.expression)){
        const css=bindings.get(checker.getSymbolAtLocation(n.expression));
        if(css?.name==='default'&&/^\.{1,2}\/.*\.module\.css$/.test(css.spec)){
          used.add(css);category??=n.name.text;return true;
        }
      }
      if(!sourceInput(n))return false;
      const prop='value'+inputs.length;
      if(names.has(prop))return false;
      inputs.push({prop,expression:expr.getText(tree),start:expr.getStart(tree),end:expr.end});
      edits.push([expr.getStart(tree)-start,expr.end-start,prop]);return true;
    }
    function visit(n){
      if(ts.isJsxText(n))return true;
      if(ts.isJsxExpression(n))return !n.expression||field(n.expression);
      if(!component(n))return false;
      const tag=opens(n).tagName;
      if(!ts.isIdentifier(tag))return false;
      if(!/^[a-z]/.test(tag.text)){
        const source=bindings.get(checker.getSymbolAtLocation(tag));
        if(!source||!resolveComponent(path,source.spec,source.name)?.passive)return false;
        used.add(source);
      }
      elements++;
      return opens(n).attributes.properties.every(a=>ts.isJsxAttribute(a)&&ts.isIdentifier(a.name)&&
        !/^(on[A-Z]|ref$|key$|children$|style$|dangerously)/.test(a.name.text)&&
        (!a.initializer||ts.isStringLiteral(a.initializer)||ts.isJsxExpression(a.initializer)&&a.initializer.expression&&field(a.initializer.expression)))&&
        [...n.children??[]].every(visit);
    }
    if(!visit(root)||elements<2)return;
    const stem=owner+(category?category[0].toUpperCase()+category.slice(1):opens(root).tagName.text.toUpperCase())+'Markup';
    let name=stem;
    if(names.has(name)||occupied.has(name))name=stem+start;
    if(names.has(name)||occupied.has(name))return;
    let jsx=root.getText(tree);
    for(const [from,to,text] of edits.reverse())jsx=jsx.slice(0,from)+text+jsx.slice(to);
    const declarations=[...used].map(b=>'import '+(b.name==='default'?b.id.text:'{'+b.name+(b.name===b.id.text?'':' as '+b.id.text)+'}')+' from '+JSON.stringify(b.spec)+';');
    const props=inputs.map(i=>i.prop);
    const signature=props.length?'{'+props.join(',')+'}:{'+props.map(p=>p+':string|number|bigint|boolean|null|undefined').join(';')+'}':'';
    declarations.push('export function '+name+'('+signature+'){return ('+jsx+');}');
    const lowered=project(path,Buffer.from(declarations.join('\n')),{...options,resolveComponent});
    const view=lowered.components.find(v=>v.name===name);
    if(!view||lowered.values.length)return;
    let code=lowered.output.get(view.target);
    if(props.length>1){
      // Svelte can schedule an attribute reader before an earlier sibling's
      // text reader. Take all input getters in source order once per frame;
      // the single unkeyed row updates its existing DOM and nested icons.
      const boundary=code.indexOf('</script>\n')+'</script>\n'.length;
      if(!code.startsWith('<script>')||boundary<'<script></script>\n'.length)throw Error('Missing generated JSX script boundary');
      const bindings=props.join(', ');
      code=code.slice(0,boundary)+'{#each [['+bindings+']] as ['+bindings+']}'+code.slice(boundary).trimEnd()+'{/each}\n';
    }
    occupied.add(name);
    return {name,target:view.target,owner,start,end:root.end,inputs,links:view.links,code};
  }
  function scan(n,owner){
    if(component(n)){
      const r=extract(n,owner);
      if(r){parts.push(r);return;}
      // SVG descendants require the surrounding namespace. The svg root is
      // already eligible above; never move its children into an HTML component.
      if(opens(n).tagName.getText(tree)==='svg')return;
    }
    ts.forEachChild(n,c=>scan(c,owner));
  }
  for(const st of tree.statements){
    const decls=ts.isFunctionDeclaration(st)?[st]:ts.isVariableStatement(st)?st.declarationList.declarations:[];
    for(const d of decls){
      if(!d.name||!ts.isIdentifier(d.name)||!/^[A-Z]/.test(d.name.text)||occupied.has(d.name.text))continue;
      let fn=ts.isFunctionDeclaration(d)?d:d.initializer;
      if(fn&&ts.isCallExpression(fn)&&fn.arguments.length===1)fn=fn.arguments[0];
      if(fn&&ts.isFunctionLike(fn)&&fn.body)scan(fn.body,d.name.text);
    }
  }
  return parts;
}
