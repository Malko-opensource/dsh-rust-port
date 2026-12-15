import ts from 'typescript';
import {popupTree} from './popup-hooks.mjs';
import {lowerMarkdownView} from './markdown-views.mjs';

// Link local render declarations by compiler symbol, including helpers called
// from handlers. Keep each original early return inside its render function.
// The shared Svelte node renderer reconciles siblings and retains stateful
// children when two branches return the same native tag in the same position.
export function renderFamily(path,source,{entry,owners,globals,tags,attributes,methods,constructors,values}) {
  const tree=popupTree(path,source),opts={noResolve:true,noLib:true,jsx:ts.JsxEmit.Preserve};
  const host=ts.createCompilerHost(opts);
  host.getSourceFile=name=>name===path?tree:undefined;
  const checker=ts.createProgram([path],opts,host).getTypeChecker();
  const bindings=new Map(),imports=new Map(),functions=new Map(),selected=new Set();
  const fail=n=>{throw Error('Unproven Svelte render family binding: '+n.getText(tree).slice(0,80));};
  for(const st of tree.statements){
    if(ts.isImportDeclaration(st)){
      const c=st.importClause;
      for(const local of [c?.name,...c?.namedBindings?.elements??[]].filter(Boolean)){
        const id=ts.isIdentifier(local)?local:local.name;
        bindings.set(checker.getSymbolAtLocation(id),{st,local,name:ts.isIdentifier(local)?'default':(local.propertyName??id).text});
      }
    }else if(ts.isFunctionDeclaration(st)&&st.name)functions.set(checker.getSymbolAtLocation(st.name),st);
  }
  function walk(fn){
    if(selected.has(fn))return;
    selected.add(fn);
    if(!fn.body||fn.asteriskToken||fn.modifiers?.some(m=>m.kind===ts.SyntaxKind.AsyncKeyword))fail(fn);
    function scan(n){
      if(ts.isJsxAttribute(n)){
        if(!attributes.has(n.name.getText(tree)))fail(n);
        if(n.initializer)scan(n.initializer);
        return;
      }
      if(ts.isBinaryExpression(n)&&n.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&n.operatorToken.kind<=ts.SyntaxKind.LastAssignment||
         (ts.isPrefixUnaryExpression(n)||ts.isPostfixUnaryExpression(n))&&[ts.SyntaxKind.PlusPlusToken,ts.SyntaxKind.MinusMinusToken].includes(n.operator)||
         ts.isElementAccessExpression(n)||ts.isNewExpression(n)&&(!ts.isIdentifier(n.expression)||!constructors.has(n.expression.text)))fail(n);
      if(ts.isCallExpression(n)){
        const callee=n.expression;
        if(!ts.isIdentifier(callee)&&!(ts.isPropertyAccessExpression(callee)&&methods.has(callee.name.text)))fail(n);
      }
      if(ts.isJsxSpreadAttribute(n)||ts.isAwaitExpression(n)||ts.isDeleteExpression(n)||ts.isYieldExpression(n)||
         ts.isTaggedTemplateExpression(n)||ts.isWithStatement(n))fail(n);
      if(ts.isIdentifier(n)){
        const p=n.parent;
        if((ts.isPropertyAccessExpression(p)&&n===p.name)||(ts.isPropertyAssignment(p)&&n===p.name))return;
        if((ts.isJsxOpeningElement(p)||ts.isJsxSelfClosingElement(p)||ts.isJsxClosingElement(p))&&n===p.tagName&&/^[a-z]/.test(n.text)){
          if(!tags.has(n.text))fail(n);return;
        }
        const sym=ts.isShorthandPropertyAssignment(p)?checker.getShorthandAssignmentValueSymbol(p):checker.getSymbolAtLocation(n);
        if(functions.has(sym)){walk(functions.get(sym));return;}
        const b=bindings.get(sym);
        if(b){
          if(!owners.get(b.st.moduleSpecifier.text)?.has(b.name))fail(n);
          if(!imports.has(b.st))imports.set(b.st,new Set());imports.get(b.st).add(b.local);
          return;
        }
        if(sym?.declarations?.some(d=>d.pos>=fn.pos&&d.end<=fn.end))return;
        if(!sym?.declarations?.length&&globals.has(n.text)){
          const allowed=globals.get(n.text);
          if(allowed&&!(ts.isPropertyAccessExpression(p)&&p.expression===n&&allowed.includes(p.name.text)))fail(n);
          return;
        }
        fail(n);
      }
      if(ts.isCallExpression(n)&&n.expression.kind===ts.SyntaxKind.ImportKeyword)fail(n);
      ts.forEachChild(n,scan);
    }
    scan(fn.body);
  }
  const root=[...functions.values()].find(d=>d.name.text===entry);
  if(!root)throw Error('Missing render family entry '+entry);
  walk(root);
  function mutation(n){
    if(ts.isBinaryExpression(n)&&n.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&n.operatorToken.kind<=ts.SyntaxKind.LastAssignment&&
      ts.isIdentifier(n.left)&&selected.has(functions.get(checker.getSymbolAtLocation(n.left))))fail(n);
    ts.forEachChild(n,mutation);
  }
  mutation(tree);
  const pieces=[];
  for(const st of tree.statements){
    if(selected.has(st))pieces.push((st===root?'export ':'')+st.getText(tree).replace(/^export\s+/u,''));
    if(imports.has(st)){
      const used=[...imports.get(st)],local=used.find(ts.isIdentifier),named=used.filter(ts.isImportSpecifier);
      const clause=[local?.text,named.length?'{'+named.map(e=>e.getText(tree)).join(',')+'}':null].filter(Boolean).join(',');
      pieces.push('import '+clause+' from '+st.moduleSpecifier.getText(tree)+';');
    }
  }
  return {names:[...selected].map(d=>d.name.text),code:lowerMarkdownView(path,pieces.join('\n'),spec=>{throw Error('Unresolved renderer package '+spec);},{values})};
}
