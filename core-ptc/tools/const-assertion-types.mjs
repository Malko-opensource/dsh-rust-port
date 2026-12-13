import ts from 'typescript';

const compilerOptions={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,declaration:true,
  emitDeclarationOnly:true,lib:['lib.es5.d.ts'],types:[],strict:true,noUncheckedIndexedAccess:true,
  exactOptionalPropertyTypes:true,removeComments:true};
const compilerHost=ts.createCompilerHost(compilerOptions);
const libraries=new Map();
function constLiteral(n){
  while(ts.isParenthesizedExpression(n)||ts.isSatisfiesExpression(n))n=n.expression;
  if(!ts.isAsExpression(n)||!ts.isTypeReferenceNode(n.type)||n.type.typeName.getText()!=='const')return;
  return n.expression;
}
function contained(n,earlier){
  if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||ts.isBigIntLiteral(n)||
     [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(n.kind))return true;
  if(ts.isParenthesizedExpression(n))return contained(n.expression,earlier);
  if(ts.isPrefixUnaryExpression(n))return n.operator===ts.SyntaxKind.MinusToken&&(ts.isNumericLiteral(n.operand)||ts.isBigIntLiteral(n.operand));
  if(ts.isIdentifier(n))return earlier.has(n.text);
  if(ts.isSpreadElement(n)||ts.isSpreadAssignment(n))return ts.isIdentifier(n.expression)&&earlier.has(n.expression.text);
  if(ts.isArrayLiteralExpression(n))return n.elements.every(e=>contained(e,earlier));
  if(ts.isObjectLiteralExpression(n))return n.properties.every(p=>{
    if(ts.isSpreadAssignment(p))return contained(p,earlier);
    if(ts.isShorthandPropertyAssignment(p))return !p.objectAssignmentInitializer&&earlier.has(p.name.text);
    return ts.isPropertyAssignment(p)&&(ts.isIdentifier(p.name)||ts.isStringLiteral(p.name)||ts.isNumericLiteral(p.name))&&p.name.text!=='__proto__'&&contained(p.initializer,earlier);
  });
  return false;
}

// Preserve literal and tuple types through object spreads using the same TS
// compiler as the original. Only closed const assertions can enter the fragment.
// A satisfies clause cannot widen these primitive, object or tuple literals.
export function constAssertionTypes(tree,diagnostics){
  const positions=new Set(diagnostics.filter(d=>d.code===9010).map(d=>d.start));
  if(!positions.size)return new Map();
  const names=new Set(),requested=new Set(),lines=[];
  for(const s of tree.statements){
    if(!ts.isVariableStatement(s)||!(s.declarationList.flags&ts.NodeFlags.Const))continue;
    for(const d of s.declarationList.declarations){
      if(!ts.isIdentifier(d.name)||d.type||!d.initializer||d.exclamationToken)continue;
      const literal=constLiteral(d.initializer);
      if(!literal||!contained(literal,names))continue;
      lines.push('export const '+d.name.text+' = '+literal.getText(tree)+' as const;');
      names.add(d.name.text);
      if(positions.has(d.name.getStart(tree)))requested.add(d.name.text);
    }
  }
  if(!requested.size)return new Map();
  const path='/__port_const_assertions.ts',source=ts.createSourceFile(path,lines.join('\n'),compilerOptions.target,true);
  const host={...compilerHost,getSourceFile(file,...args){
    if(file===path)return source;
    if(!libraries.has(file))libraries.set(file,compilerHost.getSourceFile(file,...args));
    return libraries.get(file);
  }};
  const program=ts.createProgram([path],compilerOptions,host);
  if(program.getSyntacticDiagnostics(source).length||program.getSemanticDiagnostics(source).length)return new Map();
  let declaration;
  const emitted=program.emit(source,(_,bytes)=>{declaration=bytes;},undefined,true);
  const result=new Map();
  if(!declaration||emitted.emitSkipped||emitted.diagnostics.length)return result;
  const inferred=ts.createSourceFile(path+'.d.ts',declaration,compilerOptions.target,true);
  for(const s of inferred.statements)if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations){
    if(requested.has(d.name.text)&&d.type)result.set(d.name.text,d.type.getText(inferred));
  }
  return result;
}
