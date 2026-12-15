import ts from 'typescript';

const exported=node=>node.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);

// Follow the emitted JS bindings from public entry points and actual top-level
// calls. A dead private component, an unused table of callbacks or a shadowed
// spelling must not keep an unrelated helper in the first-pass output.
export function privateCallRoots(tree,{functions,symbol,checker}){
  const eligible=new Map([...functions].filter(([,r])=>!r.public&&!/^(?:[A-Z]|use[A-Z0-9])/.test(r.name)));
  const roots=new Set();
  if(!eligible.size)return roots;
  const declarations=new Map(),queue=new Set();
  function define(declaration,body,isExport){
    if(!body)return;
    if(declaration&&ts.isIdentifier(declaration))declarations.set(symbol(declaration),body);
    if(isExport)queue.add(body);
  }
  function index(n){
    if(ts.isVariableDeclaration(n))define(n.name,n.initializer,false);
    if(ts.isFunctionDeclaration(n)||ts.isClassDeclaration(n))define(n.name,n,false);
    ts.forEachChild(n,index);
  }
  index(tree);
  function eager(node){
    // A function literal is constructed here, but its body waits for a call.
    if(ts.isFunctionLike(node))return;
    if(ts.isCallExpression(node)||ts.isNewExpression(node)||ts.isTaggedTemplateExpression(node)){
      queue.add(node);return;
    }
    ts.forEachChild(node,eager);
  }
  for(const s of tree.statements){
    if(ts.isFunctionDeclaration(s)||ts.isClassDeclaration(s)){
      define(s.name,s,exported(s));
    }else if(ts.isVariableStatement(s)){
      for(const d of s.declarationList.declarations){
        define(d.name,d.initializer,exported(s));
        if(d.initializer)eager(d.initializer);
      }
    }else if(ts.isExportAssignment(s))queue.add(s.expression);
    else if(!ts.isImportDeclaration(s)&&!ts.isExportDeclaration(s))eager(s);
  }
  for(const s of tree.statements)if(ts.isExportDeclaration(s)&&!s.moduleSpecifier&&s.exportClause&&ts.isNamedExports(s.exportClause)){
    for(const spec of s.exportClause.elements){
      const body=declarations.get(checker.getExportSpecifierLocalTargetSymbol(spec));
      if(body)queue.add(body);
    }
  }
  function walk(node,root){
    if(node!==root){
      if(ts.isFunctionDeclaration(node)||ts.isClassDeclaration(node))return;
      if(ts.isVariableDeclaration(node)){
        if(node.initializer)eager(node.initializer);
        return;
      }
    }
    if(ts.isIdentifier(node)){
      const p=node.parent,id=symbol(node),body=declarations.get(id);
      if(body&&(node!==p.name||ts.isShorthandPropertyAssignment(p))){
        if(eligible.has(id)){
          // A private projection has no source public export. Keep it only for
          // a call or callback reference in a reachable original JS body.
          if(ts.isCallExpression(p)&&(p.expression===node||p.arguments.includes(node))||
             ts.isPropertyAssignment(p)&&p.initializer===node||ts.isShorthandPropertyAssignment(p))roots.add(id);
        }else if(!functions.has(id))queue.add(body);
      }
    }
    ts.forEachChild(node,child=>walk(child,root));
  }
  for(const body of queue)walk(body,body);
  return roots;
}
