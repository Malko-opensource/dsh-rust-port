import assert from 'node:assert/strict';
import test from 'node:test';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtemp,mkdir,readFile,rm,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import YAML from 'yaml';
import {welcomeOracleModule} from './desktop-welcome-runtime-oracle.mjs';

const failed='desktop welcome: Web RPC failed', homeOrigin='https://platform.deepseek.com';
const nativeRows=()=>[
  ['typert','typert-registry'],['access','api-remote-access'],['gateway','api-gateway'],
  ['editor','config-editor'],['settings','settings'],['controller','api-settings-controller'],
  ['credentials','credentials-local'],['authorization','authorization'],['account','deepseek-account'],
  ['auth','deepseek-auth'],['llm','llm'],['llm-deepseek','llm-deepseek-api-key'],['pi','llm-pi-ai'],
  ['locale','client-locale'],['ui-theme','client-ui-theme'],
].map(([id,n])=>({id,name:'@deepseek-ai/dsh-'+n}));
const view=status=>({status,attempt:null,links:{usageUrl:homeOrigin+'/usage',topUpUrl:homeOrigin+'/top_up'}});
const respond=fn=>async(_,{body})=>{
  const m=JSON.parse(body);
  try{return Response.json({type:'server-response',rpcId:m.rpcId,result:{ok:true,value:await fn(m.method,m.payload.args)}});}
  catch{return Response.json({type:'server-response',rpcId:m.rpcId,result:{ok:false,error:{code:'gateway/internal',message:'private source error',details:{}}}});}
};
async function result(f){
  try{return {ok:await f()};}catch(e){return {error:e.message};}
}
const settings=(extra=[])=>({namespaces:[{ns:'locale',value:{}},{ns:'llm-deepseek',value:{apiKeyEnv:'OFFICIAL'}},...extra]});
const provider=(settingsNs,settingsPath=[])=>({settingsNs,settingsPath});
const baseProjection={settings:settings(),providers:[],replies:[{OFFICIAL:{configured:false,writable:true}}],account:false};
function projections(){
  const many=Array.from({length:133},(_,i)=>'REF_'+i);
  const rows=many.map(name=>({ns:name,value:{nested:{apiKeyEnv:name}}}));
  const refs=['OFFICIAL',...many];
  return [
    {},{account:true},{account:null},{settings:null},{settings:{namespaces:{}}},
    {settings:{namespaces:[]}},{providers:{}},{providers:[null]},{providers:[provider('n',[1])]},
    {settings:{namespaces:[{ns:'llm-deepseek',value:{}}]}},
    {settings:{namespaces:[{ns:'locale',value:{preference:null}}]},providers:[],replies:[]},
    {settings:{namespaces:[{ns:'locale',value:{preference:'ja'}},{ns:'ui-theme',value:{preference:123}}]},replies:[]},
    {replies:[null]},{replies:[{}]},{replies:[{OFFICIAL:null}]},
    {settings:settings([{ns:'other',value:{n:{apiKeyEnv:'OTHER'}}}]),providers:[provider('other',['n']),provider('other',['n'])],
      replies:[{OFFICIAL:{configured:false,writable:true},OTHER:{configured:true,writable:false}}]},
    {settings:settings([{ns:'unused',value:{apiKeyEnv:'NOT_IN_DIRECTORY'}}]),providers:[provider('missing',['route'])]},
    {settings:settings(rows),providers:rows.map(row=>provider(row.ns,['nested'])),
      replies:[0,64,128].map(start=>Object.fromEntries(refs.slice(start,start+64).map(ref=>[ref,{configured:ref==='REF_132',writable:true}])) )},
    {settings:{namespaces:[{ns:'locale',value:{}},{ns:'llm-deepseek',value:{apiKeyEnv:'__proto__'}}]},
      replies:[Object.fromEntries([['__proto__',{configured:true,writable:true}]])]},
    {replies:[Object.fromEntries([['__proto__',{OFFICIAL:{configured:true,writable:true}}]])]},
    {replies:[Object.fromEntries([['__proto__',{OFFICIAL:{configured:true,writable:true}}],['OFFICIAL',null]])]},
  ].map(x=>({...baseProjection,...x}));
}
async function projected(api,p){
  const batches=[];
  const welcome=api.connectDesktopWelcome(homeOrigin,'fixture',respond((method,args)=>{
    if(method==='settings/describe')return p.settings;
    if(method==='llm/listConfigurableProviders')return p.providers;
    if(method==='credentials/describe'){const i=batches.length;batches.push(args.refs);if(!Object.hasOwn(p.replies,i))throw Error();return p.replies[i];}
    if(method==='account/getState' && p.account!==null)return view(p.account?'credential-stored':'signed-out');
    throw Error();
  }));
  const value=await result(()=>welcome.read());
  return {result:value,decision:value.ok?api.needsWelcome(value.ok):null,batches};
}
const grant=(issuer=homeOrigin,token='fixture-token')=>({kind:'grant',payload:{version:1,token,issuer}});
const document=(refs={},records={})=>YAML.stringify({version:1,refs,records,foreign:{keep:'preserved'}});
const accountKey='deepseek-account-platform/default';
const save=value=>({op:'save',value});
const read={op:'read'},account={op:'account'};
async function pinnedDesktopRows(){
  const rows=new Map();
  for(const [bundle,sha] of [['base','49751e670d199c93fd7b6ebe2d8865843742bafc'],['web-app','09f0bf962088c8d1892bfc2b05672ff7f82964be']]){
    const bytes=await readFile(new URL('../upstream/adapters/packages/bundle/'+bundle+'/cordis.patch.yml',import.meta.url));
    assert.equal(createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'),sha);
    const raw=YAML.parseDocument(bytes.toString(),{customTags:[{tag:'tag:yaml.org,2002:js',resolve:s=>({__jsExpr:s})}]});
    assert.deepEqual(raw.errors,[]);
    for(const patch of raw.toJS()){
      if(patch.insert){for(const entry of patch.insert)rows.set(entry.id,entry);}
      else{assert.ok(rows.has(patch.id));Object.assign(rows.get(patch.id),patch);}
    }
  }
  return [...rows.values()];
}
async function natives(dir){
  const cases=[
    {pinned:true,actions:[read,account,save('pinned-default-key'),read]},
    {actions:[read,account,save('fixture-key'),read,save('bad key'),save(''),read]},
    {environment:[['process',[['DEEPSEEK_API_KEY','env-reference']]]]},
    {environment:[['process',[['DEEPSEEK_API_KEY','']]],['project-env',[['deepseek_api_key','']]],['user-env',[['DEEPSEEK_API_KEY','hidden-by-project']]]]},
    {environment:[['user-env',[['DEEPSEEK_API_KEY','user-key']]]]},
    {text:document({DEEPSEEK_API_KEY:'file-key'}, {[accountKey]:grant()})},
    {text:document({PRESERVE:'other-secret-fact'}, {[accountKey]:grant('https://previous.example'), 'scope/id':{kind:'api-key',env:{OTHER:'test'}}}),actions:[account,read,save('after-migration')]},
    {text:document({}, {[accountKey]:grant('https://previous.example')})},
    {text:document({}, {[accountKey]:grant(' \t'+homeOrigin+'\r\n')})},
    {text:document({}, {[accountKey]:{kind:'api-key',key:'unused'}})},
    {text:document({}, {[accountKey]:grant(homeOrigin,'')})},
    {text:'version: 1\nrefs:\n  REPEAT: one\n  REPEAT: two\n'},
    {text:'# old\nDEEPSEEK_API_KEY: previously-stored\n'},
    {text:'version: 1\nrefs: null\n',actions:[read,save('fixture-key')]},
    {text:'version: 1\n# retained\nrefs: { KEEP: preserved }\nforeign: 90071992547409931234\n',actions:[save('123'),read]},
    {text:document({DEEPSEEK_API_KEY:'start'}),actions:[read,{op:'replace',text:'version: 1\nrefs: [invalid]\n'},read,save('refuse-to-overwrite')]},
    {text:document({DEEPSEEK_API_KEY:'start'}),actions:[{op:'replace',text:document({OTHER:'external'})},read,save('latest'),read]},
    {text:document({DEEPSEEK_API_KEY:'start'}),watch:false,actions:[{op:'replace',text:document({OTHER:'external'})},read,save('latest'),read]},
    {ref:'ALT_REF',environment:[['process',[['DEEPSEEK_API_KEY','unrequested']]]],actions:[read,save('alternative-key'),read]},
    {pi:true,environment:[['process',[['PI_ONLY','key']]]]},
    {missingOfficial:true,actions:[read,save('cannot-save')]},
  ];
  return Promise.all(cases.map(async (c,i)=>{
    const home=join(dir,String(i));await mkdir(home);
    if(c.text!==undefined)await writeFile(join(home,'.credentials.yaml'),c.text,{mode:0o600});
    let rows=c.pinned?await pinnedDesktopRows():nativeRows();
    if(c.watch===false)rows.find(r=>r.id==='credentials').config={watch:false};
    if(c.ref)rows.find(r=>r.id==='llm-deepseek').config={apiKeyEnv:c.ref};
    if(c.pi)rows.find(r=>r.id==='pi').config={providers:{openai:{apiKeyEnv:'PI_ONLY'}}};
    if(c.missingOfficial)rows=rows.filter(r=>r.id!=='llm-deepseek');
    return {...c,home,rows,environment:c.environment??[],actions:c.actions??[read,account]};
  }));
}
async function nativeOriginal(api,f){
  let text=f.text,cache,doc;
  const credentials=new api.Credentials();
  const refresh=()=>{doc=api.parseCredentialsDocument(text??'','fixture');cache=text;credentials.values=doc.refs;credentials.records=doc.records;};
  const environment=new Map(f.environment);
  credentials.ctx={launch:{getFrom:(ref,sources)=>{
    for(const source of sources){const entry=environment.get(source)?.find(([name])=>name.toUpperCase()===ref.toUpperCase());
      if(entry)return {source,value:entry[1]};}
  }}};
  credentials.deleteRecord=(key)=>{text=api.renderRecord(text,key,undefined);refresh();};
  const owner=new api.Account();owner.origin=homeOrigin;owner.ctx={credentials};
  try{
    if(text!==undefined){const next=api.renderFlatLayoutMigration(text);if(next!==undefined)text=next;}
    refresh();await owner[api.Service.init]();
  }catch{return {out:{error:failed},text};}
  const officialRef=f.ref??'DEEPSEEK_API_KEY';
  const namespace=[{ns:'locale',value:{}},{ns:'ui-theme',value:{preference:'system'}},
    ...(f.missingOfficial?[]:[{ns:'llm-deepseek',value:{apiKeyEnv:officialRef}}]),
    ...(f.pi?[{ns:'pi',value:{providers:{openai:{apiKeyEnv:'PI_ONLY'}}}}]:[])];
  const providers=[...(f.missingOfficial?[]:[provider('llm-deepseek')]),...(f.pi?[provider('pi',['providers','openai'])]:[])];
  const welcome=api.connectDesktopWelcome(homeOrigin,'fixture',respond(async(method,args)=>{
    if(method==='settings/describe')return {namespaces:namespace};
    if(method==='llm/listConfigurableProviders')return providers;
    if(method==='account/getState')return owner.getState();
    if(method==='credentials/describe')return Object.fromEntries(await Promise.all(args.refs.map(async ref=>[ref,await credentials.describe(ref)])));
    if(method==='credentials/set'){
      refresh();text=api.renderRef(text,args.ref,args.value);refresh();return;
    }
    throw Error();
  }));
  const actions=[];
  for(const a of f.actions){
    if(a.op==='replace'){text=a.text;actions.push(null);continue;}
    if(f.watch!==false && text!==cache){try{refresh();}catch{/* Source watcher retains last good facts. */}}
    if(a.op==='read')actions.push(await result(()=>welcome.read()));
    if(a.op==='account')actions.push(await result(()=>welcome.account.state()));
    if(a.op==='save')actions.push({ok:(await welcome.save(a.value)).ok});
  }
  return {out:{actions},text};
}
function digest(text){
  let value;
  try {
    const parsed=YAML.parseDocument(text??'',{intAsBigInt:true});
    if(parsed.errors.length)throw Error();
    const key=(k,v)=>typeof v==='bigint'?{integer:String(v)}:v && typeof v==='object'&&!Array.isArray(v)
      ? Object.fromEntries(Object.entries(v).sort(([a],[b])=>a.localeCompare(b))):v;
    value=JSON.stringify(parsed.toJS(),key);
  }catch{value=text??'';}
  return createHash('sha256').update(value??'').digest('hex');
}
test('Windows native welcome reads and writes agree with the pinned desktop, account, and credential owners', {
  skip:process.platform!=='win32',timeout:240000,
},async()=>{
  const dir=await mkdtemp(join(tmpdir(),'desktop-welcome-parity-'));
  try {
    const api=await import('data:text/javascript;base64,'+Buffer.from(welcomeOracleModule()).toString('base64'));
    const p=projections(), n=await natives(dir);
    const expected=await Promise.all(p.map(f=>projected(api,f)));
    const original=await Promise.all(n.map(f=>nativeOriginal(api,f)));
    const run=spawnSync('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','desktop_welcome_parity'],{
      cwd:fileURLToPath(new URL('../',import.meta.url)),input:JSON.stringify({projections:p,native:n}),encoding:'utf8',timeout:180000,
    });
    assert.equal(run.status,0,run.error?.message??run.stderr);
    const observed=JSON.parse(run.stdout);
    assert.deepEqual(observed.projections,expected);
    assert.deepEqual(observed.native,original.map(o=>o.out));
    for(const [i,f] of n.entries()){
      const text=await readFile(join(f.home,'.credentials.yaml'),'utf8').catch(e=>{if(e.code!=='ENOENT')throw e;});
      assert.equal(digest(text),digest(original[i].text),'private document '+i);
      if(f.text?.includes('# retained'))assert.ok(text.includes('# retained'));
    }
    for(const secret of ['fixture-token','env-reference','unrequested','alternative-key'])assert.ok(!run.stdout.includes(secret));
  }finally{await rm(dir,{recursive:true,force:true});}
});

