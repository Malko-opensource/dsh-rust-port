import assert from 'node:assert/strict';
import {createHash,randomUUID} from 'node:crypto';
import {Buffer} from 'node:buffer';
import {constants,createReadStream} from 'node:fs';
import {chmod,link,mkdir,mkdtemp,open,readdir,readFile,rm,stat,unlink,writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {dirname,join,parse,relative,resolve} from 'node:path';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {imageStorePath} from './image-store.mjs';
import {admissionPath,fileStorePath} from './attachment-publication.mjs';

export const publicationDeclarations={
  'packages/util/error/src/index.ts':['HarnessError'],'packages/attachment/attachment/src/error.ts':['AttachmentError'],
  'packages/util/brand/src/index.ts':['brandString'],
  [imageStorePath]:['ID_PATTERN','durableHomes','digest','ensureReference','normalizedImagePath','syncDirectory','ensureDurableDirectory','ensureDurableHome',
    'commitPreparedImageFile','publishImmutableObject','publishImmutableObjectStream','publishImmutableAlias','stageImmutableObject','publishStagedObject','digestFile','removeTemporary'],
  [fileStorePath]:['FILE_ID_PATTERN','WINDOWS_DEVICE_NAME','isWindowsDeviceName','utf8Prefix','fileLeafName','ensureFileReference','storedFilePath','storedFileObjectPath','saveFileVerbatim','saveFileStreamVerbatim','readFileStreamVerbatim'],
  [admissionPath]:['decodeCanonicalBase64','decodeBase64','saveInput','admitEncodedImages','admitEncodedFile'],
};
function original(manifest){
  const ctx={Error,Uint8Array,Buffer,createHash,randomUUID,constants,createReadStream,chmod,link,mkdir,open,unlink,join,dirname,parse,resolve,process:{platform:process.platform}};
  // These modules both declare private helpers. Evaluate the actual functions in
  // dependency order, with the pinned Error superclass and branding implementation.
  evaluateDeclarations(manifest.adapted,publicationDeclarations,ctx);
  return ctx;
}
const hash=data=>createHash('sha256').update(Uint8Array.from(data)).digest('hex');
const bytes=[0,7,20,255],id='sha256:'+hash(bytes);
const file=(name,extra={})=>({attachmentId:id,name,bytes:bytes.length,...extra});
const image=(extra={})=>({attachmentId:id,bytes:bytes.length,width:2,height:2,mediaType:'image/png',...extra});
const blocks=Array.from({length:65539},(_,i)=>i%251);
export function publicationScenes(){
  const out=[];
  const add=(group,op,fields={})=>out.push({group,op,...fields});
  for(const name of [undefined,'','\ufeff','..','...','normal.tar.gz','C:\\private/aux.txt','foo/com10.txt','con .txt','x/PRn...','NUL','lPt9.a','a\u0000b\u007fc','a<>:"|?*z',
    'abc\ud800',('文'.repeat(85))+'more','x'.repeat(254)+'🚀','a'.repeat(253)+'. .x','a/b/','\u0085a\u0085'])add('names','leaf',{name});
  add('same','save',{name:'doc',data:bytes});add('same','save',{name:'doc',data:bytes});
  add('same','stream',{name:'dir\\alias.txt',chunks:[[0],[],[7,20],[255]]});add('same','read',{file:file('doc')});
  add('empty','stream',{chunks:[]});add('empty','read',{file:file('file',{attachmentId:'sha256:'+hash([]),bytes:0})});
  add('large','stream',{name:'large',chunks:[blocks.slice(0,513),blocks.slice(513)]});
  const large=file('large',{attachmentId:'sha256:'+hash(blocks),bytes:blocks.length});
  for(const change of [{},{abort:0},{abort:1},{file:{...large,bytes:0}}])add('large','read',{file:large,...change});
  for(const abort of [0,1,2])add('abort'+abort,'stream',{chunks:[[1],[2]],abort});
  add('fault','stream',{chunks:[[1],[2]],fail:1});add('target','target-error',{chunks:[[1],[2]]});
  add('parallel','parallel',{names:['a','a','b','文'],data:bytes});
  add('bad-object','save',{name:'a',data:bytes});add('bad-alias','save',{name:'a',data:bytes});
  add('bad-alias','read',{file:file('a')});add('missing','read',{file:file('a')});add('unreadable','read',{file:file('a')});
  for(const f of [file('../unused'),file('aux.txt'),file('ok',{attachmentId:id+'\n'}),file('ok',{attachmentId:'sha256:XYZ'})])add('invalid','read',{file:f});
  add('direct','publish',{data:bytes,sha:hash(bytes)});add('wrong','publish',{data:[1],sha:hash(bytes)});
  add('missing-alias-source','alias-error',{sha:hash(bytes)});
  add('image','commit',{data:bytes,image:image({name:'original',originalDimensions:{width:20,height:20}})});
  add('image','commit',{data:bytes,image:image()});add('bad-image','commit',{data:[1],image:image()});
  add('bad-image','commit',{data:bytes,image:image({bytes:99})});add('bad-image','commit',{data:bytes,image:image({attachmentId:'bad'})});
  for(const data of ['AAcU/w==','','AA','AB==','AA===','A A==','\ud800','-A==','aGVsbG8=\n'])
    add('wire-file','file-admission',{upload:{data,name:'wire📄'}});
  const png=(data,name)=>({mediaType:'image/png',data,...(name!==undefined?{name}:{})});
  for(const images of [[],[png('AA==')],[png('AA==','\udfff'),png('AQI=','')],[png('AQ=='),png('')],[png('AQ=='),png('AQJ=')],[png('AA==\n')]])
    add('wire-image','image-admission',{images});
  return out;
}
async function expected(api,c){
  const signal=new AbortController(),reason=new Error('cancelled'),calls=[],chunks=[];
  async function* stream(){
    for(let i=0;i<=c.chunks.length;i++){
      if(c.abort===i)signal.abort(reason);
      if(c.fail===i)throw new Error('source stopped');
      if(i<c.chunks.length)yield Uint8Array.from(c.chunks[i]);
    }
  }
  const store={async saveFile(v){calls.push({...v,data:Array.from(v.data)});return api.saveFileVerbatim(c.root,v);},
    async saveImages(values){calls.push(values.map(v=>({...v,data:Array.from(v.data)})));
      return values.map(v=>({attachmentId:hash(v.data),mediaType:v.mediaType,bytes:v.data.length,width:1,height:1}));}};
  try{
    let value=true;
    switch(c.op){
      case 'leaf':value=api.fileLeafName(c.name);break;
      case 'save':value=await api.saveFileVerbatim(c.root,{data:Uint8Array.from(c.data),name:c.name});break;
      case 'stream':value=await api.saveFileStreamVerbatim(c.root,{data:stream(),name:c.name,signal:signal.signal});break;
      case 'parallel':value=await Promise.all(c.names.map(name=>api.saveFileVerbatim(c.root,{data:Uint8Array.from(c.data),name})));break;
      case 'target-error':await api.publishImmutableObjectStream(c.root,stream(),()=>{throw new Error('target stopped');},signal.signal);break;
      case 'read':{const it=api.readFileStreamVerbatim(c.root,c.file,signal.signal)[Symbol.asyncIterator]();
        for(;;){if(c.abort===chunks.length)signal.abort(reason);
          let next;try{next=await it.next();}catch(e){assert.equal((await it.next()).done,true);throw e;}
          if(next.done)break;chunks.push([next.value.byteLength,hash(next.value)]);}
        break;}
      case 'commit':value=await api.commitPreparedImageFile(c.root,{data:Uint8Array.from(c.data),ref:c.image});break;
      case 'publish':await api.publishImmutableObject(c.root,join(c.root,'direct','object'),Uint8Array.from(c.data),c.sha);break;
      case 'alias-error':await api.publishImmutableAlias(c.root,join(c.root,'no-source'),join(c.root,'direct','alias'),c.sha);break;
      case 'file-admission':value=await api.admitEncodedFile(store,c.upload);break;
      case 'image-admission':value=await api.admitEncodedImages(store,c.images);break;
      default:throw Error('unhandled '+c.op);
    }
    return {value,calls,chunks};
  }catch(e){
    if(e===reason)return {error:'cancelled',calls,chunks};
    if(c.op==='target-error'&&e.message==='target stopped')return {error:e.message,calls,chunks};
    if(e.name!=='AttachmentError')throw e;
    return {error:{name:e.name,code:e.code,message:e.message,...(e.cause?{cause:e.cause.message==='source stopped'?e.cause.message:'io'}:{})},calls,chunks};
  }
}
const versionRoot=(root,group)=>join(root,group,'attachments','v1');
async function seed(root){
  const sha=hash(bytes);
  for(const [group,parts] of [['bad-object',['file-objects',sha.slice(0,2),sha]],['bad-alias',['files',sha.slice(0,2),sha,'a']],['unreadable',['files',sha.slice(0,2),sha,'a']]]){
    const target=join(versionRoot(root,group),...parts);
    if(group==='unreadable')await mkdir(target,{recursive:true});
    else {await mkdir(dirname(target),{recursive:true});await writeFile(target,Buffer.from([8,9]));}
  }
}
async function tree(root) {
  const entries=[],links=new Map();
  async function visit(dir){
    for(const name of (await readdir(dir)).sort()){
      const path=join(dir,name),key=relative(root,path),s=await stat(path,{bigint:true});
      if(s.isDirectory()){entries.push([key,'directory']);await visit(path);continue;}
      const inode=s.dev+':'+s.ino;
      if(!links.has(inode))links.set(inode,key);
      const data=await readFile(path);entries.push([key,'file',hash(data),Number(s.mode&0o200n)===0,links.get(inode)]);
    }
  }
  await visit(root);return entries;
}
export async function compareAttachmentPublication(manifest,run){
  const api=original(manifest),cases=publicationScenes(),base=await mkdtemp(join(tmpdir(),'dsh-local-attachment-'));
  const dirs=['source','native'].map(s=>join(base,s));
  try{
    await Promise.all(dirs.map(seed));
    const inputs=root=>cases.map(c=>({...c,root:versionRoot(root,c.group)}));
    const wanted=[];for(const c of inputs(dirs[0]))wanted.push(await expected(api,c));
    const actual=run(inputs(dirs[1]));assert.equal(actual.length,cases.length);
    for(const [i,v] of wanted.entries())assert.deepStrictEqual(actual[i],JSON.parse(JSON.stringify(v)),'local attachments '+cases[i].group+' '+i);
    const sourceTree=await tree(dirs[0]);assert.deepStrictEqual(await tree(dirs[1]),sourceTree,'files, hard links, modes and staging directory contents');
    return {cases:cases.length,entries:sourceTree.length};
  }finally{await rm(base,{recursive:true,force:true,maxRetries:3});}
}
