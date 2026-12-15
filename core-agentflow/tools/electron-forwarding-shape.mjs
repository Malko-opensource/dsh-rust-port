import ts from 'typescript';

export function binding(n,checker) { return checker.getSymbolAtLocation(n)?.declarations?.[0]; }
export function untyped(n) {
  while(n && (ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isTypeAssertionExpression(n)||
    ts.isSatisfiesExpression(n)||ts.isNonNullExpression(n))) n=n.expression;
  return n;
}
// A call must be the entire value returned by its own function. Keep async/await
// and its parameter declarations in place, including Promise resolution timing.
export function forwardingShape(call,checker) {
  let expr=call,awaited=false;
  while(expr.parent && (untyped(expr.parent)===untyped(expr)||ts.isAwaitExpression(expr.parent))){
    if(ts.isAwaitExpression(expr.parent)){if(awaited)return;awaited=true;}
    expr=expr.parent;
  }
  let fn=expr.parent;
  if(ts.isReturnStatement(fn)&&ts.isBlock(fn.parent)&&fn.parent.statements.length===1)fn=fn.parent.parent;
  if(!fn||!((ts.isArrowFunction(fn)&&untyped(fn.body)===untyped(expr))||
    ((ts.isArrowFunction(fn)||ts.isMethodDeclaration(fn)||ts.isFunctionExpression(fn)||ts.isFunctionDeclaration(fn))&&
      ts.isBlock(fn.body)&&fn.body.statements.length===1&&fn.body.statements[0]===expr.parent)))return;
  if(fn.asteriskToken||fn.parameters.some(p=>!ts.isIdentifier(p.name)||p.name.text==='this'||p.initializer||p.dotDotDotToken||p.decorators))return;
  const params=fn.parameters.map(p=>p.name.text);
  if(new Set(params).size!==params.length)return;
  const argumentIndices=[];
  for(const arg of call.arguments.slice(1)){
    const id=untyped(arg);
    if(!ts.isIdentifier(id))return;
    const i=fn.parameters.indexOf(binding(id,checker));
    if(i<0)return;
    argumentIndices.push(i);
  }
  const owner=fn.name??(ts.isPropertyAssignment(fn.parent)||ts.isVariableDeclaration(fn.parent)?fn.parent.name:undefined);
  return {name:owner&&(ts.isIdentifier(owner)||ts.isStringLiteralLike(owner))?owner.text:null,
    params,argumentIndices,async:!!fn.modifiers?.some(x=>x.kind===ts.SyntaxKind.AsyncKeyword),awaited};
}

export function preloadChecker(files,{strict=false}={}) {
  const options={noLib:true,noResolve:true,allowJs:true,target:ts.ScriptTarget.ESNext,strict};
  const host=ts.createCompilerHost(options);
  host.getSourceFile=p=>files.get(p);
  return ts.createProgram([...files.keys()],options,host).getTypeChecker();
}

// The caller supplies only a reviewed target callee and channel expression.
// Parameter indices come from the bound source AST, including repeats and permutations.
export function renderForwardedInvoke(row, callee, channel, parameterNames) {
  if(parameterNames.length!==row.params.length || row.argumentIndices.some(i=>
    !Number.isInteger(i)||i<0||i>=parameterNames.length))throw Error('Invalid preload argument projection');
  return callee+'('+[channel,...row.argumentIndices.map(i=>parameterNames[i])].join(', ')+')';
}
