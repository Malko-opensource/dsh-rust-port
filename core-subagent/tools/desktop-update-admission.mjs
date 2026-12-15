import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const admissionSource='apps/desktop-host/src/update-tasks.ts';
export const admissionTarget='runtime/src/update_admission_contract.rs';

export function updateAdmissionContract(bytes){
  const tree=ts.createSourceFile(admissionSource,bytes.toString(),ts.ScriptTarget.Latest,true);
  const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='installDesktopUpdateTaskControl');
  const activity=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='hasDesktopActiveTasks');
  const flow=owner?.body?.getText().replace(/\s+/gu,' ');
  const text=activity?.body?.getText().replace(/\s+/gu,' ');
  if(tree.parseDiagnostics.length||!flow||!text)throw Error('Missing desktop update task control');
  const sequence=[
    "ctx.effect(() => () => { stopped = true })",
    "ctx.on('connection/request', async (_request, response, next)",
    'if (locked) { response.writeHead(503) response.end() return }',
    'pendingRequests.add(finished.promise)', 'try { await next() }',
    'finally { pendingRequests.delete(finished.promise); finished.resolve() }',
    "if (action === 'unlock') { locked = false; lockGeneration++ }",
    "const agents = ctx.get('agents')", "const jobs = ctx.get('jobs')",
    "if (action === 'lock') { locked = true const generation = ++lockGeneration",
    'await Promise.all(pendingRequests)', 'if (generation !== lockGeneration)',
    'return hasDesktopActiveTasks(agents.list(), jobs)',
  ];
  let after=0;
  for(const stage of sequence){
    const at=flow.indexOf(stage,after);
    if(at<0)throw Error('Unmapped desktop update admission stage '+stage);
    after=at+stage.length;
  }
  if(!text.includes("agent.status === 'running' || agent.inbox.nextTurn.length > 0 || agent.inbox.nextStep.length > 0")||
    !text.includes("[undefined, ...liveAgents].some(agent => jobs.list(agent?.id) .some(job => job.status === 'running' || job.status === 'stopping'))"))
    throw Error('Unmapped desktop update active-task semantics');
  const messages=[...new Set([...flow.matchAll(/throw new Error\('([^']+)'\)/gu)].map(match=>match[1]))];
  if(messages.length!==3)throw Error('Unmapped desktop update admission errors');
  return ['// Generated from the pinned desktop Host update admission.',
    ...['STOPPING','UNAVAILABLE','SUPERSEDED'].map((name,i)=>'pub(super) const '+name+': &str = '+rustString(messages[i])+';'),''].join('\n');
}
