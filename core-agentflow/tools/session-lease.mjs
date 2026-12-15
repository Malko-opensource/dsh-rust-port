import ts from 'typescript';

export const persistenceSources = (module) => ['jsonl','sqlite'].map(kind =>
  'packages/session/session-persistence-'+kind+'/src/'+module+'.ts');

export function sessionLease(sources) {
  const printer = ts.createPrinter({removeComments:true});
  function shared(module) {
    const trees = persistenceSources(module).map(path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true));
    if (printer.printFile(trees[0]) !== printer.printFile(trees[1])) throw Error('Session backends disagree on '+module);
    return trees[0];
  }
  const lease=shared('lease'), win=shared('win32');
  const clazz=lease.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='SessionWriteLease');
  const acquire=clazz?.members.find(n=>ts.isMethodDeclaration(n)&&n.name.getText(lease)==='acquire');
  const loop=acquire?.body.statements.find(ts.isForStatement);
  const variables=tree=>new Map(tree.statements.filter(ts.isVariableStatement)
    .flatMap(s=>s.declarationList.declarations.map(d=>[d.name.getText(tree),d.initializer])));
  const find=(node,predicate)=>{
    const matches=[];
    function visit(n){if(predicate(n))matches.push(n);ts.forEachChild(n,visit);}
    if(node)visit(node);
    if(matches.length!==1)throw Error('unsupported Session lease operation');
    return matches[0];
  };
  function call(node,name) {
    return find(node,n=>ts.isCallExpression(n)&&n.expression.getText(n.getSourceFile())===name);
  }
  const number=n=>{
    if(!n||!ts.isNumericLiteral(n)||!Number.isSafeInteger(Number(n.text))||Number(n.text)<0)throw Error('invalid lease integer');
    return Number(n.text);
  };
  const constant=variables(lease).get('LEASE_FILENAME');
  if(!constant||!ts.isStringLiteral(constant)||!/^[-._a-z0-9]+$/.test(constant.text)||
    !loop||!ts.isBinaryExpression(loop.condition)||loop.condition.left.getText(lease)!=='attempt'||
    loop.condition.operatorToken.kind!==ts.SyntaxKind.LessThanToken||loop.incrementor.getText(lease)!=='attempt += 1'||
    loop.initializer.getText(lease)!=='let attempt = 0')throw Error('unsupported lease retry');
  const limit=number(loop.condition.right);
  const opts=call(acquire,'mkdir').arguments[1];
  const mode=number(opts.properties.find(p=>p.name.text==='mode')?.initializer);
  if(opts.properties.find(p=>p.name.text==='recursive')?.initializer.kind!==ts.SyntaxKind.TrueKeyword||
    call(acquire,'open').arguments[1].text!=='w'||call(acquire,'tryLockExclusive').arguments[0].getText(lease)!=='handle.fd')
    throw Error('unsupported Session lock file');
  const fn=name=>win.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name.text===name);
  const claim=fn('acquireLockHandleWin32');
  const template=find(claim,n=>ts.isTemplateExpression(n));
  if(template.templateSpans.length!==1||template.templateSpans[0].literal.text!==''||
    !/^Local\\[a-z0-9-]+$/.test(template.head.text)||
    template.templateSpans[0].expression.getText(win)!=="createHash('sha256').update(resolve(path).toLowerCase()).digest('hex')")
    throw Error('unsupported Windows Session semaphore identity');
  const create=call(claim,'api.createSemaphoreW').arguments, wait=call(claim,'api.waitForSingleObject').arguments;
  const release=call(fn('releaseLockHandleWin32'),'api.releaseSemaphore').arguments;
  if(create[0]?.kind!==ts.SyntaxKind.NullKeyword||create[3]?.getText(win)!=='name'||wait[0]?.getText(win)!=='handle'||
    release[0]?.getText(win)!=='handle'||release[2]?.kind!==ts.SyntaxKind.NullKeyword)throw Error('unsupported Session semaphore binding');
  const native=variables(win);
  return [
    '// Generated from the identical Session lease contracts of the two storage providers.',
    'pub const LEASE_FILENAME: &str = '+JSON.stringify(constant.text)+';',
    '#[cfg(unix)] pub const RETRIES: usize = '+limit+';',
    '#[cfg(unix)] pub const DIRECTORY_MODE: u32 = '+mode+';',
    '#[cfg(windows)] pub const SEMAPHORE_PREFIX: &str = '+JSON.stringify(template.head.text)+';',
    ...[['INITIAL','i32',create[1]],['MAXIMUM','i32',create[2]],['WAIT_MS','u32',wait[1]],['RELEASE','i32',release[1]],
      ['ACQUIRED','u32',native.get('WAIT_OBJECT_0')],['TIMED_OUT','u32',native.get('WAIT_TIMEOUT')]]
      .map(([name,type,value])=>'#[cfg(windows)] pub const '+name+': '+type+' = '+number(value)+';'),'',
  ].join('\n');
}
