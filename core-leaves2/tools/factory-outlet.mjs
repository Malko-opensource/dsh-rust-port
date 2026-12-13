import ts from 'typescript';
import {clientValueSource} from './client-values.mjs';

const path='packages/client/ui-renderer/src/client/scoped-slots.tsx';
export function factoryOutlet(sources) {
  const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  function requirePart(value,description){if(!value)throw Error('Unknown factory renderer '+description);return value;}
  const text=n=>n.getText(tree);
  const name=n=>ts.isVariableStatement(n)?n.declarationList.declarations[0]?.name.getText(tree):n.name?.getText(tree);
  const decl=(nodes,key)=>requirePart(nodes.find(n=>name(n)===key),key);
  const body=key=>decl(tree.statements,key).body.statements;
  const range=(nodes,start,end)=>nodes.slice(start,end).map(text).join('\n');
  const outlet=body('FactoryOutlet'),local=body('useFactorySlotRuntime');
  const parentCheck=outlet.findIndex(n=>ts.isIfStatement(n)&&text(n.expression).includes('ancestors.has'));
  requirePart(parentCheck>=0&&ts.isForOfStatement(outlet[parentCheck+1]),'factory ancestry and slots');
  const bindLocal=local.at(-1).expression.arguments[0].body.statements;
  const inner=bindLocal.at(-1).expression.body.statements;
  const localChecks=inner.findIndex(ts.isIfStatement),localContent=inner.indexOf(decl(inner,'content'));
  requirePart(localChecks>0&&localContent>localChecks,'local inputs');
  const strict=body('FactoryOccurrence').find(n=>ts.isIfStatement(n)&&text(n.expression).includes("scope === 'session'"));
  const epoch=body('useMaybeIncarnation');
  const occurrence=body('FactoryOccurrenceBody');
  const providedIndex=occurrence.indexOf(decl(occurrence,'provided'));
  requirePart(providedIndex>0&&ts.isExpressionStatement(occurrence[providedIndex-1])&&ts.isExpressionStatement(occurrence[providedIndex+1]),'prop collisions');
  const errorBoundary=decl(tree.statements,'FactoryErrorBoundary');
  const onError=decl(errorBoundary.members,'componentDidCatch');
  return clientValueSource([
    "import {SlotAssemblyError} from './ported/packages/client/ui-renderer/src/client/errors.ts';",
    "import {StaleAuthorizationError,SlotOwnershipError} from './client-modules/packages/client/ui-slots/src/client/index.js';",
    "import {factoryChildKit,boundRenderFactorySlot} from './slot-dispatch.js';",
    "import {standardProps,assertNoPropOverlap} from './slot-bindings.js';",
    ...['nextSessionGenerationKey','sessionGenerationKeys','sessionGenerationKeyOf','FIRST_INCARNATION'].map(k=>text(decl(tree.statements,k))),
    'export '+text(decl(tree.statements,'EMPTY_FACTORY_SELECTION')),
    'export function trackIncarnation(){let state=FIRST_INCARNATION; const setState=next=>{state=next;};return binding=>{',
    ...epoch.filter(n=>name(n)!=='[state, setState]').map(text),'};}',
    'export function factoryPlan(host,name,ancestors,selected,binding,maybeEpoch,version){',
    text(decl(outlet,'definition')),'if(definition===undefined)return;',
    range(outlet,parentCheck,parentCheck+2),text(decl(outlet,'scopeIdentity')),text(decl(outlet,'Anchor')),
    'return {definition,Anchor,key:[name,version,scopeIdentity].join(":")};}',
    'export function occurrenceBinding(definition,binding){if(definition.scope==="root")return undefined; if(definition.scope==="session"){',
    text(strict.thenStatement.statements[0]),'} return binding;}',
    'export function factoryProps(definition,kit,injected,inputProps,useFactorySlotRuntime){',range(occurrence,providedIndex-1,providedIndex+2),
    'return {...provided,...inputProps};}',
    'export function chooseFactoryLocal(occurrence,name,fallback){',
    range(local,1,local.length-1),text(decl(bindLocal,'localSlotKey')),
    'return {localSlotKey,Anchor,host,definition,name,usesFallback,Selected,declared};}',
    'export function localFactoryProps(choice,current,localScopeBinding,localMaybeEpoch,localProps){',
    'const {host,definition,name,declared,usesFallback}=choice;',range(inner,localChecks,localContent),
    'return {localOwner,localScopeIdentity,props:{...provided,...localProps}};}',
    'export function reportFactoryFailure(name,onEntryError,error){',
    ...decl(errorBoundary.members,'getDerivedStateFromError').body.statements.filter(s=>!ts.isReturnStatement(s)).map(text),
    ';(function(error)'+text(onError.body)+').call({props:{name,onEntryError}},error);}',
  ].join('\n'));
}
