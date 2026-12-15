import assert from 'node:assert/strict';
import {win32} from 'node:path';
import {pinnedCommonJs} from './reference-ts.mjs';
import {imageSource,contextSource,attachmentErrorSource} from './image-tool.mjs';
import {readRoot,toolSchemaSource} from './read-tool.mjs';

const fsTypes='packages/fs/fs/src/types.ts',harness='packages/util/error/src/index.ts';
export function originalImageTool(manifest) {
  const load=pinnedCommonJs(manifest,new Map([['@deepseek-ai/dsh-fs',fsTypes],['@deepseek-ai/dsh-llm',harness],
    ['@deepseek-ai/dsh-error',harness],['@deepseek-ai/dsh-util-values','packages/util/values/src/index.ts'],
    ['@deepseek-ai/dsh-attachment',attachmentErrorSource],['@deepseek-ai/dsh-brand','packages/util/brand/src/index.ts']]),
    new Map([['node:path',()=>win32],['@deepseek-ai/dsh-tools',load=>({...load(toolSchemaSource),...load(contextSource)})]]));
  return {...load(imageSource),...load(attachmentErrorSource),...load(readRoot+'image-error.ts'),FsError:load(fsTypes).FsError};
}
const png=[137,80,78,71,13,10,26,10],jpeg=[255,216,255];
const ascii=s=>Array.from(s,c=>c.charCodeAt(0));
export function imageScenes(){
  const scenes=[],mediaTypes=['image/png','image/jpeg','image/webp','image/gif'];
  const limits={maxImageBytes:100,maxImagesPerMessage:2,maxMessageImageBytes:60,maxImagePixels:8888,maxImageDimension:444,mediaTypes};
  const ref={attachmentId:'id',mediaType:'image/jpeg',bytes:225,width:8,height:24,name:'saved\ud800'};
  const scene=(opts={})=>scenes.push({args:{file_path:'x.PNG'},display:'C:\\dir/image.UPPER.gif',path:'/world/\udfff',bytes:png,
    options:{provider:'fallback',model:'standard'},header:{provider:'session',model:'vision'},mods:['text','image'],limits,ref,...opts});
  scene();scene({limits:{...limits,maxImageBytes:32}});scene({args:{file_path:'x.png',limit:false,offset:[]},header:{model:''}});
  for(const [file_path,bytes] of [['C:.png',png],['..',jpeg],['.hidden',ascii('GIF87a')],['pic',ascii('GIF89a')],
    ['a\\x',ascii('RIFFxxxxWEBP')],['asset',ascii('RIFFxxxWEBP')],['asset',png.slice(0,-1)],['asset',[]],
    ['F:dir/mixed.WeBP\\',[]],['C:..',jpeg],['...gif',[]],['file.',png],['dir\\thing.Σ\ud800Z',png],['',png],['\u00a0\ufeff',[]]])scene({args:{file_path},bytes});
  for(const args of [null,[],{}, {file_path:false}])scene({args});
  for(const opts of [{store:false},{store:false,args:{file_path:'x.exe'}},{registry:false},{agent:false},{header:{},options:{}},
    {header:{model:null},options:{provider:'other',model:'chosen'}},{mods:null},{mods:['IMAGE']},{mods:[]},
    {registry:false,limits:{...limits,mediaTypes:[]}},{args:{file_path:'plain'},limits:{...limits,mediaTypes:['image/jpeg']}},
    {missing:true},{kind:'directory'},{kind:'other'},{display:'C:\\dir\\solo.JPG\\'},{display:'C:'},
    {ref:{...ref,name:undefined}},{ref:{...ref,originalDimensions:{width:9,height:27}}},
    {ref:{...ref,originalDimensions:{width:9,height:54}}},{ref:{...ref,width:1000,height:0,originalDimensions:{width:1005,height:1}}},
    {ref:{...ref,width:0,height:1,originalDimensions:{width:0,height:1e21}}}])scene(opts);
  for(const fail of ['model','ensure','resolve','stat','read','observed','process'])scene({fail});
  for(const code of ['IMAGE_DIMENSION_TOO_LARGE','IMAGE_TOO_MANY_PIXELS','IMAGE_TOO_LARGE','IMAGES_TOO_LARGE','UNSUPPORTED_IMAGE_TYPE',
    'INVALID_IMAGE','IMAGE_TYPE_MISMATCH','ATTACHMENT_WRITE_FAILED','TOO_MANY_IMAGES','INVALID_IMAGE_BASE64','INVALID_FILE_BASE64',
    'INVALID_ATTACHMENT_REF','ATTACHMENT_CORRUPT','ATTACHMENT_NOT_FOUND','ATTACHMENT_READ_FAILED','IMAGE_REQUEST_TOO_LARGE',
    'ATTACHMENT_PROJECTION_UNSUPPORTED','ATTACHMENT_FILES_UNSUPPORTED'])scene({save:{code,message:'store input'}});
  scene({save:{code:'ATTACHMENT_WRITE_FAILED',message:'bad 16-BiT png encoding'}});
  scene({args:{file_path:'asset'},save:{code:'IMAGE_TYPE_MISMATCH',message:'store input'}});
  scene({save:{code:'INVALID_IMAGE',message:'foreign',foreign:true}});
  return scenes;
}

function describe(e){return {name:e.name,code:e.code,message:e.message,...(e.violations?{violations:e.violations}:{}),
  ...(Object.hasOwn(e,'cause')?{cause:describe(e.cause)}:{})};}
async function expected(api,c){
  const calls=[];
  const log=(op,...xs)=>{calls.push([op,...xs]);if(c.fail===op)throw new api.FsError('provider '+op,'FS_IO_ERROR');};
  const signal=new AbortController().signal,agent={session:{requestHeader:()=>({config:c.header})},options:c.options};
  const exec={signal,...(c.agent===false?{}:{agent})},target={displayPath:c.display,targetKey:'f-key'};
  const store={imageLimits:c.limits,async saveImage({data,mediaType,name}){
    log('save',Array.from(data),mediaType,name);
    if(c.save)throw c.save.foreign?new api.ImageInputError(c.save.message,c.save.code):new api.AttachmentError(c.save.message,c.save.code);
    return c.ref;
  }};
  const llm={async resolveModelInfo(provider,model,s){assert.equal(s,signal);log('model',provider,model);return {inputModalities:c.mods??undefined};}};
  let tool;
  const ctx={get(name){log('get',name);if(name==='attachments')return c.store===false?undefined:store;
      assert.equal(name,'llm');return c.registry===false?undefined:llm;},tools:{register(t){tool=t;}},
    workingDirectory:{async ensure(a,s){assert.equal(a,agent);assert.equal(s,signal);log('ensure');return 'cwd';}},
    fs:{async resolve(path,opts){assert.equal(opts.signal,signal);log('resolve',path,opts.cwd??null);return target;},
      async stat(t,s){assert.equal(t,target);assert.equal(s,signal);log('stat');return c.missing?undefined:{type:c.kind??'file',version:'stat-version',size:50000};},
      async readBytes(t,s,cap){assert.equal(t,target);assert.equal(s,signal);log('read',cap);return Uint8Array.from(c.bytes);},
      processPath(t){assert.equal(t,target);log('process');return c.path;}},
    emit(topic,t,observation,actor){assert.equal(topic,'fs/observed');assert.equal(t,target);assert.equal(actor,exec);log('observed',observation);}
  };
  api.applyReadImageTool(ctx);
  const {name,description,parameters,output}=tool;
  const result={descriptor:{name,description,parameters,output:{schema:output.schema}},safe:tool.isConcurrencySafe(c.args),call:tool.presentCall(c.args)??null,calls,
    sniff:api.sniffImageMediaType(c.bytes)??null,declared:typeof c.args?.file_path==='string'?api.imageMediaTypeForPath(c.args.file_path)??null:null};
  try {
    result.value=await tool.execute(c.args,exec);result.content=output.render(c.args,result.value);result.meta=output.presentationMeta(c.args,result.value);
  }catch(e){result.error=describe(e);result.guards=[api.isAttachmentError(e),api.isImageAdmissionError(e)];}
  return result;
}
export async function compareImageTool(manifest,run){
  const scenes=imageScenes(),api=originalImageTool(manifest),actual=run(scenes);
  assert.equal(actual.length,scenes.length);
  for(const [i,c] of scenes.entries())assert.deepStrictEqual(actual[i],await expected(api,c),'image read '+i);
  return {executions:scenes.length};
}
