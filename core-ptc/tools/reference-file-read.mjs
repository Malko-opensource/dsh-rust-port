import assert from 'node:assert/strict';
import {pinnedCommonJs} from './reference-ts.mjs';
import {readRoot,languageSource,toolSchemaSource} from './read-tool.mjs';

export function originalRead(manifest) {
  const fs='packages/fs/fs/src/types.ts';
  const load=pinnedCommonJs(manifest,new Map([['@deepseek-ai/dsh-fs',fs],
    ['@deepseek-ai/cosmokit','vendor/cosmokit/src/index.ts'],['@deepseek-ai/dsh-tools',toolSchemaSource],['@deepseek-ai/dsh-llm','packages/util/error/src/index.ts'],
    ['@deepseek-ai/dsh-util-values','packages/util/values/src/index.ts'],['@deepseek-ai/dsh-util-code-language',languageSource]]));
  return {Context:load('vendor/cordis/src/index.ts').Context,policy:load('packages/fs/fs-observation-policy/src/index.ts'),tool:load(readRoot+'read.ts'),render:load(readRoot+'read-render.ts'),language:load(languageSource),
    FsError:load(fs).FsError,ToolArgsError:load(toolSchemaSource).ToolArgsError};
}

const defaults={limit:2,maxLineLength:8,maxBytes:120,streamMinSize:4};
export function readScenes() {
  const scenes=[];
  const scene=(fields={})=>scenes.push({op:'execute',args:{file_path:' .\\main.TSX '},caps:defaults,
    text:['abc\r','\n','\u{1f642}x\n','tail'],display:'C:\\work\\file.tsx',path:'/work/FILE.TSX',...fields});
  scene();scene({size:4});scene({size:3});scene({size:0,agent:false});scene({agent:true,cwd:''});scene({missing:true});
  scene({type:'directory'});scene({type:'other'});scene({text:[]});scene({text:['\n','\n']});
  for(const fail of ['ensure','resolve','stat','read','stream','next:1','process','observed'])scene({fail,...(fail==='read'?{size:1}:{})});
  for(const args of [null,[],{}, {file_path:5,limit:false,offset:'x'}, {file_path:null},{file_path:'\ufeff\u00a0'},
    {file_path:'f',offset:0,limit:3},{file_path:'f',limit:1.5},{file_path:'f',limit:3},{file_path:'f',offset:1e21},{file_path:'f',offset:2,limit:1,other:{unused:true}}])scene({args});
  scene({text:['ヘ','\ud800','\udfff','\n','y'],caps:{...defaults,maxLineLength:2,maxBytes:1}});
  scene({text:['x\r\n','a\r','\n'],caps:{...defaults,maxLineLength:1}});
  scene({path:'newline\nfile.md'});scene({path:'\ud800.Kt'});scene({path:'.constructor'});
  return scenes;
}

export async function expectedRead(api,c){
  const calls=[];
  const policy=new api.Context(),fiber=await policy.plugin(api.policy);
  const signal=new AbortController().signal,agent={session:{}}, exec={signal,...(c.agent!==false?{agent}:{})};
  const target={displayPath:c.display,targetKey:'f-key'};
  const log=(op,...args)=>{
    calls.push([op,...args]);
    if(c.fail===op||op==='next'&&c.fail==='next:'+args[0])throw new api.FsError('provider '+c.fail,'FS_IO_ERROR');
  };
  let tool;
  const ctx={tools:{register(v){tool=v;}},workingDirectory:{async ensure(a,s){assert.equal(a,agent);assert.equal(s,signal);log('ensure');return c.cwd??'session-dir';}},
    fs:{async resolve(path,options){assert.equal(options.signal,signal);log('resolve',path,options.cwd??null);return target;},
      async stat(t,s){assert.equal(t,target);assert.equal(s,signal);log('stat');return c.missing?undefined:{type:c.type??'file',version:'stat-version',...(c.size!==undefined?{size:c.size}:{})};},
      async readText(t,s){assert.equal(t,target);assert.equal(s,signal);log('read');return c.text.join('');},
      async streamText(t,s){assert.equal(t,target);assert.equal(s,signal);log('stream');
        return (async function*(){for(let i=0;i<=c.text.length;i++){log('next',i);if(i<c.text.length)yield c.text[i];}})();},
      processPath(t){assert.equal(t,target);log('process');return c.path;}},
    emit(event,t,v,actor){assert.equal(event,'fs/observed');assert.equal(t,target);assert.equal(actor,exec);log('observed',v);policy.emit(event,t,v,actor);}
  };
  api.tool.applyReadTool(ctx,c.caps);
  const {name,parameters,description,guidance,output}=tool;
  const descriptor={name,parameters,description,guidance,output:{schema:output.schema}};
  const common={descriptor,call:tool.presentCall(c.args)??null,safe:tool.isConcurrencySafe(c.args),calls};
  let answer;
  try{
    const value=await tool.execute(c.args,exec),content=output.render(c.args,value),meta=output.presentationMeta(c.args,value);
    answer={...common,value,content,meta,card:tool.presentResult(c.args,{isError:false,content,meta})??null};
  }catch(e){
    if(!(e instanceof api.FsError || e instanceof api.ToolArgsError))throw e;
    answer={...common,error:{name:e.name,code:e.code,message:e.message,...(e.violations?{violations:e.violations}:{})}};
  }
  try{answer.guard=await policy.waterfall('fs/edit-intent',target,exec,()=>undefined);}
  catch(e){if(!(e instanceof api.FsError))throw e;answer.guard={code:e.code,message:e.message};}
  await fiber.dispose();
  return answer;
}
export function readReplayScenes(){
  const args={file_path:'f'},meta={path:'saved.md',offset:2,totalLines:4,lang:'md',lines:[{number:3,text:'saved',extra:{revision:1}}]};
  const text='<path>C:\\replay</path>\n<type>file</type>\n<content>\nbody\n</content>';
  const result={content:[{type:'text',text}],meta,isError:false};
  const scenes=[];
  const scene=(change={},argumentsValue=args)=>scenes.push({op:'card',args:argumentsValue,result:{...result,...change}});
  scene();scene({isError:true});scene({isError:'logged failure'});scene({},{});scene({meta:{...meta,lines:[{number:1,text:'outside'}]}});
  scene({content:[]});scene({content:[...result.content,...result.content]});scene({content:[{type:'image',text}]});
  for(const value of [text+'\n',text.replace('body',''),text.replace('replay','a\nb'),text.replace('body','\ud800\n</content>\nmore'),text.replace('<type>file','<type>other')])
    scene({content:[{type:'text',text:value}]});
  return scenes;
}
export async function compareReadTool(manifest,run){
  const api=originalRead(manifest),scenes=readScenes(),expected=[];
  for(const c of scenes)expected.push(await expectedRead(api,c));
  const actual=run(scenes);assert.equal(actual.length,scenes.length);
  for (const [i,result] of expected.entries())assert.deepStrictEqual(actual[i],result,'read execution '+i);
  const replays=readReplayScenes();let tool;
  api.tool.applyReadTool({tools:{register(t){tool=t;}}},defaults);
  assert.deepStrictEqual(run(replays),replays.map(({args,result})=>tool.presentResult(args,result)??null));
  return {executions:scenes.length,replays:replays.length,serviceCalls:expected.reduce((n,v)=>n+v.calls.length,0)};
}
