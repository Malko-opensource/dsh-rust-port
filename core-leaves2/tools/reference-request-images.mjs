import {createHash,randomUUID} from 'node:crypto';
import {mkdir,mkdtemp,readFile,readdir,rename,rm,writeFile} from 'node:fs/promises';
import {dirname,join} from 'node:path';
import {tmpdir} from 'node:os';
import {isDeepStrictEqual} from 'node:util';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {geometryPath,local} from './raster-policy.mjs';
import {requestPath} from './request-image.mjs';

async function contents(root) {
  const files=[];
  async function scan(rel){
    let entries;try{entries=await readdir(join(root,rel),{withFileTypes:true});}catch(e){if(e.code==='ENOENT')return;throw e;}
    for(const f of entries){
      const key=rel?rel+'/'+f.name:f.name;
      if(f.isDirectory())await scan(key);
      else files.push([key,(await readFile(join(root,key))).toString('base64')]);
    }
  }
  await scan('');return files.sort(([a],[b])=>a.localeCompare(b));
}
export async function compareRequestImages(adapted,run){
  const sharp=(await import('sharp')).default;
  const ctx={Error,Uint8Array,createHash,randomUUID,mkdir,readFile,rename,rm,writeFile,dirname,join,requireSharp:()=>sharp};
  evaluateDeclarations(adapted,{
    'packages/util/error/src/index.ts':['HarnessError'],
    'packages/attachment/attachment/src/error.ts':['AttachmentError'],
    'packages/util/brand/src/index.ts':['brandString'],
    [geometryPath]:['requestImageDimensions','longEdgeDimensions'],
    [local+'image.ts']:['MEDIA_TYPES','carriesRetainedMetadata','imageMetadata','probeImage','detectImage','encodedAlphaIsCompatible'],
    [local+'encoding.ts']:['IMAGE_ENCODING_QUALITIES','WEBP_ENCODING_EFFORT','encode','encodingLadder','encodeFirstWithinLimit','isExhaustedEncoding'],
    [local+'store.ts']:['ID_PATTERN','digest','ensureReference','normalizedImagePath','readImageFile'],
    [requestPath]:['REQUEST_IMAGE_TRANSFORM_VERSION','digest','checkedInteger','validateTarget','descriptor','requestImageVariantId','pipeline','sourcePipeline','createRequestImage','cachePath','readCached','verifyRequestImage','writeCached','readRequestImageFile'],
  },ctx);
  const root=await mkdtemp(join(tmpdir(),'request-images-'));
  try{
    const samples=Buffer.alloc(97*63*4);
    for(let i=0;i<samples.length;i++)samples[i]=(i*47+(i>>2)*17+(i>>5)*89)%256;
    const raw=()=>sharp(samples,{raw:{width:97,height:63,channels:4}});
    const opaque=await raw().removeAlpha().png().toBuffer(),alpha=await raw().png().toBuffer(),tall=await raw().rotate(90).removeAlpha().png().toBuffer();
    const reusable=await sharp({create:{width:2,height:3,channels:3,background:'#214863'}}).jpeg().toBuffer();
    const target={width:97,height:63,maxImageBytes:50000,imageTargetBytes:20000};
    const policy={minShrinkFactor:1.1,byteHeadroom:.95};
    const specs=[
      ['pass-through',opaque],['single-axis resize',opaque,{width:57,height:30}],['portrait bounds',tall,{width:23,height:41}],
      ['hard cap preserves preferable resolution',opaque,{imageTargetBytes:1}],
      ['multi-step hard cap',opaque,{maxImageBytes:460,imageTargetBytes:300}],
      ['1x1 refusal',opaque,{maxImageBytes:1,imageTargetBytes:1}],
      ['transparent resize',alpha,{width:20,height:20}],
      ['usable cache',opaque,{},reusable],['replace malformed cache',opaque,{width:19,height:13},Buffer.from([1,2,3])],
      ['alpha-incompatible cache',alpha,{width:23,height:19},reusable],
      ['oversize cache',opaque,{width:17,height:8},opaque],
      ['unchanged source leaves a bad cache alone',opaque,{},Buffer.from([0])],
      ['fractional target',opaque,{width:1.5}],['zero bound',opaque,{height:0}],
      ['unsafe integer',opaque,{maxImageBytes:2**53}],['inverted limits',opaque,{imageTargetBytes:50001}],
      ['alternate policy',opaque,{maxImageBytes:500,imageTargetBytes:400},undefined,{minShrinkFactor:1.9,byteHeadroom:.8}],
      ['already cancelled',opaque,{},undefined,policy,{abort:true}],
      ['descriptor UTF-16 order and number spelling',opaque,{width:1e-7},undefined,{minShrinkFactor:1e21,byteHeadroom:1e-7},{idOnly:true,customId:'id\u0001"\uD800'}],
    ];
    const cases=[],expected=[],caches=[];
    for(const [i,[label,data,bounds,seed,overrides,options]] of specs.entries()){
      const t={...target,...bounds},p=overrides??policy,meta=await sharp(data).metadata();
      const hex=createHash('sha256').update(data).digest('hex');
      const ref={attachmentId:options?.customId??'sha256:'+hex,name:'part 🌱.png',mediaType:'image/png',width:meta.width,height:meta.height,bytes:data.length};
      const id=ctx.requestImageVariantId(ref,t,p),portRoot=join(root,'port',String(i)),origRoot=join(root,'orig',String(i));
      for(const dir of [origRoot,portRoot]){
        const object=join(dir,'objects',hex.slice(0,2),hex);
        await mkdir(dirname(object),{recursive:true});await writeFile(object,data);
        if(seed){const path=ctx.cachePath(join(dir,'cache'),id.slice(7));await mkdir(dirname(path),{recursive:true});await writeFile(path,seed);}
      }
      cases.push({root:portRoot,cache:join(portRoot,'cache'),reference:ref,target:t,policy:p,idOnly:!!options?.idOnly,abort:!!options?.abort});
      if(options?.idOnly){expected.push(id);}
      else{
        const ctl=new AbortController();if(options?.abort)ctl.abort(new Error('request cancelled'));
        try{
          const stored=await ctx.readImageFile(origRoot,ref,ctl.signal);
          const image=await ctx.readRequestImageFile(join(origRoot,'cache'),stored,t,p,ctl.signal);
          expected.push({...image,data:Array.from(image.data)});
        }catch(e){if(!e.code&&!options?.abort)throw e;expected.push({...(e.code?{code:e.code}:{}),message:e.message});}
      }
      caches.push(await contents(join(origRoot,'cache')));
    }
    const actual=run(cases);
    if(actual.length!==cases.length)throw Error('Missing native request rows');
    for(const [i,[label]] of specs.entries()){
      if(!isDeepStrictEqual(actual[i],JSON.parse(JSON.stringify(expected[i]))))throw Error('Request bytes, identity or error differ: '+label);
      if(!isDeepStrictEqual(await contents(cases[i].cache),caches[i]))throw Error('Request cache path or contents differ: '+label);
    }
    return specs.map(s=>s[0]);
  }finally{await rm(root,{recursive:true,force:true});}
}
