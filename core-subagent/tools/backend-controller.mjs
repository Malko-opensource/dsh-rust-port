import ts from 'typescript';

export const backendControllerSources = ['apps/desktop/src/backend-controller.ts','apps/desktop/tests/backend-controller.spec.ts'];
export const backendControllerTarget = 'runtime/src/desktop_backend/contract.rs';

function expect(value,name) {
  if (!value) throw Error('Unrecognized desktop backend contract: ' + name);
  return value;
}
function nodes(root, predicate) {
  const matches=[];
  const visit=n=>{if(predicate(n))matches.push(n);ts.forEachChild(n,visit);};
  visit(root);
  return matches;
}
function ordered(node,fragments) {
  const text=node.getText().replace(/\s+/g,' ');
  let previous=0;
  for (const fragment of fragments) {
    const index=text.indexOf(fragment,previous);
    expect(index>=0,fragment);
    previous=index+fragment.length;
  }
}

export function backendControllerContract(sources) {
  const [source,tests]=backendControllerSources.map(path=>{
    const tree=ts.createSourceFile(path,expect(sources.get(path),path).toString(),ts.ScriptTarget.Latest,true);
    expect(tree.parseDiagnostics.length===0,path);
    return tree;
  });
  const cls=expect(source.statements.find(n=>ts.isClassDeclaration(n)&&n.name.text==='DesktopBackendController'),'controller');
  const member=name=>expect(cls.members.find(n=>n.name?.getText()===name),name);
  const phase=source.statements.find(n=>ts.isTypeAliasDeclaration(n)&&n.name.text==='DesktopBackendState');
  const phases=expect(phase && ts.isUnionTypeNode(phase.type),'phases') && phase.type.types.map(n=>{
    const property=n.members.find(p=>p.name.text==='phase');
    return expect(ts.isLiteralTypeNode(property.type) && ts.isStringLiteral(property.type.literal),'phase literal') && property.type.literal.text;
  });
  expect(phases.length===3,'phase count');
  const constructorMessages=(memberName,type)=>nodes(member(memberName),n=>ts.isNewExpression(n)&&n.expression.getText()===type)
    .map(n=>n.arguments.at(-1)).map(n=>expect(ts.isStringLiteral(n),'error message') && n.text);
  const [closed,stopping]=constructorMessages('start','Error');
  const [startCleanup]=constructorMessages('start','AggregateError');
  const [failedCleanup]=constructorMessages('failed','AggregateError');
  const listener=nodes(member('update'),n=>ts.isCallExpression(n)&&n.expression.getText()==='console.error')[0];
  expect([closed,stopping,startCleanup,failedCleanup].every(Boolean) && listener && ts.isStringLiteral(listener.arguments[0]),'diagnostics');
  ordered(member('host'),['!this.closed','!this.attempt?.cancelled',"this.current.phase === 'ready'",'this.attempt?.host']);
  ordered(member('start'),['if (this.closed)','if (this.stopping !== undefined)','if (this.pending !== undefined) return this.pending',
    "if (this.current.phase === 'ready')",'previous?.cleanup','this.attempt = attempt',"this.update({ phase: 'starting' })",
    'await previous?.cleanup','delete attempt.cleanup','if (attempt.cancelled) return','await prepare()','if (attempt.cancelled) return',
    'this.createHost((error) => { this.failed(attempt, error) })','attempt.host = host','await host.start()',
    'if (attempt.failure !== undefined) throw attempt.failure',"if (!attempt.cancelled) this.update({ phase: 'ready' })",
    'const cancelled = attempt.cancelled','attempt.cancelled = true','await this.cleanup(attempt)','if (cleanupError !== error)',
    'new AggregateError([error, cleanupError]','if (!cancelled) this.update(errorState(failure))','throw failure',
    'if (this.pending === pending) this.pending = undefined','this.pending = pending']);
  ordered(member('stop'),['if (this.stopping !== undefined) return this.stopping','attempt.cancelled = true',
    "if (!this.closed) this.update({ phase: 'starting' })",'const pending = this.pending','Promise.allSettled([',
    'this.cleanup(attempt)','pending,','const cleanup = results[0]',"if (cleanup.status === 'rejected') throw cleanup.reason",
    'if (this.attempt === attempt) this.attempt = undefined','if (this.stopping === stopping) this.stopping = undefined']);
  ordered(member('close'),['this.closed = true','return this.stop()']);
  ordered(member('cleanup'),['if (attempt.cleanup === undefined)','Promise.resolve().then(async () => { await attempt.host?.stop() })','return attempt.cleanup']);
  ordered(member('failed'),['if (this.attempt !== attempt || attempt.cancelled) return','attempt.failure = error',
    "if (this.current.phase !== 'ready') return",'attempt.cancelled = true','this.cleanup(attempt)','this.update(errorState(error))',
    'cleanup.catch','if (this.attempt === attempt)','new AggregateError([error, cleanupError]']);
  ordered(member('update'),['if (this.closed) return','this.current = state','try { this.publish(state) } catch','console.error']);
  const cases=nodes(tests,n=>ts.isCallExpression(n)&&n.expression.getText()==='it').map(n=>n.arguments[0].text);
  expect(cases.length && cases.every(x=>typeof x==='string'),'upstream regression names');
  const constants=Object.entries({STARTING_PHASE:phases[0],READY_PHASE:phases[1],ERROR_PHASE:phases[2],
    CLOSED:closed,STOPPING:stopping,STARTUP_AND_CLEANUP:startCleanup,FAILED_AND_COULD_NOT_STOP:failedCleanup,
    LISTENER_FAILED:listener.arguments[0].text}).map(([key,value])=>'pub(super) const '+key+': &str = '+JSON.stringify(value)+';');
  return ['// Generated from the pinned desktop backend controller and its regression cases.',
    ...constants,'#[cfg(test)]','#[rustfmt::skip]','pub(super) const SOURCE_CASES: &[&str] = &[',
    ...cases.map(x=>'    '+JSON.stringify(x)+','),'];',''].join('\n');
}
