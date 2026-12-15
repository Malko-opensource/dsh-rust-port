import ts from 'typescript';
import {pluginConfig} from './plugin-config.mjs';

const base='packages/client/ui-sidebar-documentpreview/src/';
export const documentHostSource=base+'index.ts';
export const documentDefaultsSource=base+'defaults.ts';
const parse=(path,sources)=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
function requireShape(ok){if(!ok)throw Error('Unmapped document preview configuration');}

function isNumericExpression(node){
  if(ts.isNumericLiteral(node))return true;
  if(ts.isParenthesizedExpression(node))return isNumericExpression(node.expression);
  return ts.isBinaryExpression(node) &&
    [ts.SyntaxKind.PlusToken,ts.SyntaxKind.MinusToken,ts.SyntaxKind.AsteriskToken,ts.SyntaxKind.SlashToken].includes(node.operatorToken.kind) &&
    isNumericExpression(node.left) && isNumericExpression(node.right);
}

// The browser uses the frozen objects directly. For Rust substitute only literal
// numeric fields in the schema and let the shared compiler evaluate the bounds.
export function documentConfig(sources){
  const tree=parse(documentHostSource,sources), defaults=parse(documentDefaultsSource,sources);
  const declarations=tree.statements.flatMap(st=>st.declarationList?.declarations??[]);
  const expr=declarations.find(d=>d.name.text==='Config')?.initializer;
  const imported=tree.statements.find(st=>ts.isImportDeclaration(st)&&st.moduleSpecifier.text==='./defaults.ts')?.importClause?.namedBindings;
  requireShape(!tree.parseDiagnostics.length && !defaults.parseDiagnostics.length && expr && imported && ts.isNamedImports(imported));
  const fields=new Map(), names=[];
  const exports=new Set(imported.elements.map(item=>(item.propertyName??item.name).text));
  requireShape(defaults.statements.every(st=>ts.isImportDeclaration(st) && st.importClause?.isTypeOnly ||
    ts.isVariableStatement(st) && st.declarationList.declarations.every(d=>exports.has(d.name.text))));
  for(const item of imported.elements){
    const name=(item.propertyName??item.name).text;
    const statement=defaults.statements.find(st=>st.declarationList?.declarations.some(d=>d.name.text===name));
    requireShape(statement?.declarationList.declarations.length===1 && (statement.declarationList.flags & ts.NodeFlags.Const)!==0 &&
      statement.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword));
    const init=statement.declarationList.declarations[0].initializer;
    requireShape(init && ts.isCallExpression(init) && init.expression.getText(defaults)==='Object.freeze' &&
      init.arguments.length===1 && ts.isObjectLiteralExpression(init.arguments[0]));
    for(const prop of init.arguments[0].properties){
      requireShape(ts.isPropertyAssignment(prop) && ts.isIdentifier(prop.name) && isNumericExpression(prop.initializer));
      fields.set(item.name.text+'.'+prop.name.text,prop.initializer.getText(defaults));
    }
    names.push([item.name.text,name]);
  }
  const edits=[];
  function visit(n){
    if(ts.isPropertyAccessExpression(n) && ts.isIdentifier(n.expression) && names.some(([local])=>local===n.expression.text)){
      const value=fields.get(n.getText(tree));
      requireShape(value!==undefined);
      edits.push([n.getStart(tree),n.end,'('+value+')']);
    }else ts.forEachChild(n,visit);
  }
  visit(expr);
  let text=tree.text;
  for(const [start,end,value] of edits.reverse())text=text.slice(0,start)+value+text.slice(end);
  const [schema]=pluginConfig(documentHostSource,text,undefined,true)??[];
  requireShape(schema?.owner==='Config' && schema.schema.fields.office?.volatile && schema.schema.fields.excel?.volatile);
  return {...schema,importedValues:{source:documentDefaultsSource,names}};
}
