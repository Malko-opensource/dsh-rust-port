// Inputs for the pinned Host differential. Expectations always come from the original body.
const object={n:-0}, event={type:'event',data:object};
const intervals={activeIntervalMs:250,idleIntervalMs:5000};
const capture={kind:'file',file:object};
const share={shareId:'s',sessionIds:['a'],allowsFork:false,sessionMode:'read-only'};
const principal={kind:'shared',id:'s'};
const promoted={jobId:'j',timeoutMs:500,output:'ready'};
const branch={state:'open',mergeability:'unknown',checksRollup:'unknown'};
const demand={sessionId:'s',childSessionId:'s',tool:'read'};
const refs=[[''],['\ud800'],['name']];
const targeted={
  resolveDesktopQuitPrompt:[['unknown'],...[false,true].flatMap(activeTasks=>[false,true].map(scheduledTasks=>[{activeTasks,scheduledTasks}]))],
  addressId:[[{kind:'session',sessionId:'s'}],[{kind:'child',childSessionId:'c'}]],
  entryFor:[[event]],
  resolveTelemetryPatch:[[undefined,false],['',true],['1',true]],
  bundleCatalogEntry:[[{name:'a',enabled:false}],[{name:'a',description:'fallback',meta:{title:{en:'Title'},description:{en:'English'}},enabled:true}]],
  registryArguments:[[null],['https://example.invalid']],
  failureDetails:[[{command:'read',exitCode:null}],[{command:'read',exitCode:0}]],
  assembleContextFor:[[{session:object},undefined],[{session:object},{aborted:false}]],
  canonicalHeader:[[{config:object}],[{config:object,adapterDefaults:{reasoningEffort:true},tools:[object]}]],
  sameCapture:[[capture,capture],[capture,{kind:'file',file:{n:-0}}],[{kind:'absent'},{kind:'absent'}]],
  compareDisplay:[[{display:'\ud800'},{display:'\udfff'}],[{display:''},{display:''}]],
  isRemoteRef:[[null],['refs/remotes/'],['refs/remotes/branch']],
  restorable:[[{submodule:false,untracked:false,status:'modified'}],[{submodule:true,untracked:true,status:'deleted'}]],
  nextPollDelay:[[branch,intervals,false],[branch,intervals,true],[{...branch,state:'merged'},intervals,true],[{...branch,state:'closed'},intervals,false]],
  summarizeStderr:[[' \t\n',1],[' \ud800X ',1],['abc',NaN],['X',Infinity],['abc',-0]],
  allows:[[undefined,'a'],[[],'a'],[['a','b'],'b'],[['a','b'],'A']],
  createClientRealmBridge:[[object,object,{session:'sample'}]],
  viewerRequestFields:[[null],[undefined],[{}],[{op:'x',id:-0}]],
  forkToolDecision:[[undefined,demand],[{allowedTools:['read'],deniedCapabilities:[]},{...demand,sessionId:'other'}],
    [{allowedTools:['other'],deniedCapabilities:[]},demand]],
  forkToolDenial:[['example','fork-child-mismatch']],
  isRelayH2IdleTimeout:[[null],[{}],[{name:'InformationalError',code:'UND_ERR_INFO',message:'socket idle timeout'}]],
  publishedShareState:[[share],[{...share,expiresAt:0,viewerPlugins:[],viewerPluginAccess:{}}]],
  refreshedShareTitle:[['x',undefined],['x',''],['x','x'],['x','new']],
  shareViewerPrincipal:[['s',{providerId:'p',tenantId:'t',subjectId:'u'}],['s',{providerId:'p',tenantId:'t',subjectId:'u',displayName:''}]],
  waitsForInput:[[{pid:1},undefined],[{pid:1},{processGroupId:1,inputWaiting:false}],[{pid:2},{processGroupId:1,inputWaiting:false}]],
  outputLanguage:[['chat','en'],['ui','en'],['en','en']],
  renderSendRead:[[{delta:'a',truncated:true}],[{delta:'a\n',truncated:false}],[{delta:'',truncated:true}]],
  format:[[{root:'C:/',dir:'C:/',name:'a',ext:'.txt'}],[{}],[{dir:'d',base:'x'}]],
  presentInspectCall:[[{query:{platform:'p',provider:'s',method:'m'}}],[{}]],
  presentGlobCall:[[{pattern:'a'}],[{pattern:' ',path:''}]],
  presentGrepCall:[[{pattern:'x'}],[{pattern:'y',path:'.',include:'*.rs'}],[{pattern:'\ud800',include:''}]],
  statusLine:[[{status:'pending'}],[{status:'running',detail:''}]],
  catalogModelInfo:[['p',{id:'model'},undefined],['p',{id:'model',name:'m',description:'d',inputModalities:['image']},'new']],
  replayState:[['m',[]],['m',[object,object]]],
  textOnlyImageText:[[{attachmentId:'sha256:abcdef012345'}]],
  presentLspCall:[[{operation:'definition',file_path:'a.ts',line:1,character:0}]],
  childCatalogSubject:[[{childId:'x'}],[{childId:'x',sourcePath:'src'}]],
  renderPromoted:[[promoted],[{...promoted,output:'a\n'}],[{...promoted,output:''}]],
  renderPwshPromoted:[[promoted],[{...promoted,output:'a\n'}],[{...promoted,output:''}]],
  snapshotSubagentDescriptor:[[{mode:'agent',provider:'p',label:'name'}]],
  joinAgentPath:[[undefined,'n'],['',undefined],['','n'],['a','b']],
  agentAddress:[[undefined,'id'],['','id'],['a','id']],
  TeamId:refs,
  principalOf:[[undefined],[{peer:{principal}}],[{peer:{principal:{kind:'owner'}}}],[{peer:null}]],
  remoteErrorOf:[[null],[{}],[{isDSHRemoteError:true,code:'TEST'}],[{isDSHRemoteError:true,code:0}]],
  typertEndpoint:[[{namespace:'n',method:'m'}]],
  hasDeepSeekWebCredential:[[{sources:[]}],[{sources:['test']}]],
};
export function hostFunctionSamples(row,fn) {
  if(Object.hasOwn(targeted,fn.name))return targeted[fn.name];
  if(!fn.parameters.length)return [[]];
  const scalar={bool:[true,false,true],f64:[-0,NaN,Infinity],'&[u16]':['','\ud800','name']};
  for(const p of fn.parameters)if(!Object.hasOwn(scalar,p.rust))throw Error('Add Windows reference input for '+row.path+'#'+fn.name+' '+p.type);
  return [0,1,2].map(i=>fn.parameters.map(p=>scalar[p.rust][i]));
}
