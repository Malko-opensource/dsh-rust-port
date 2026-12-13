import ts from 'typescript';
import {posix} from 'node:path';

// The component generator is visiting this exact original JSX occurrence.
// Its render expressions become ordered props at the same branch in the host.
// The graph separately verifies their original scalar types and the subtree.
export function mountedPartCall(n,{name,classKey,imports,path,target}){
  if(!ts.isJsxElement(n))return;
  const css=new Set(n.getSourceFile().statements.filter(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text.endsWith('.module.css'))
    .map(s=>s.importClause?.name?.text));
  const cls=n.openingElement.attributes.properties.find(a=>ts.isJsxAttribute(a)&&a.name.text==='className')?.initializer?.expression;
  if(!cls||!ts.isPropertyAccessExpression(cls)||!css.has(cls.expression.getText())||cls.name.text!==classKey)return;
  const captures=[];
  function visit(child){
    if(ts.isJsxExpression(child)&&child.expression){
      const e=child.expression;
      if(ts.isStringLiteralLike(e)||ts.isNumericLiteral(e)||[ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(e.kind))return;
      if(ts.isPropertyAccessExpression(e)&&ts.isIdentifier(e.expression)&&css.has(e.expression.text))return;
      captures.push(e.getText());return;
    }
    ts.forEachChild(child,visit);
  }
  visit(n);
  const facade='app/src/projected-ui/'+path.slice(0,-4)+'/mounted.js';
  const route=posix.relative(posix.dirname(target),facade);
  imports.add('import {'+name+'} from '+JSON.stringify(route.startsWith('.')?route:'./'+route)+';');
  return '<'+name+captures.map((e,i)=>' value'+i+'={'+e+'}').join('')+'/>';
}
