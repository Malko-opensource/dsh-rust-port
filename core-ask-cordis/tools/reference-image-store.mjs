import {createHash} from 'node:crypto';
import {mkdtemp,mkdir,readFile,rm,writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {dirname,join} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {imageStorePath} from './image-store.mjs';

export async function compareImageReads(adapted,run) {
  const sharp=(await import('sharp')).default;
  const context={Error,Uint8Array,createHash,readFile,join,requireSharp:()=>sharp};
  evaluateDeclarations(adapted,{
    'packages/util/error/src/index.ts':['HarnessError'],
    'packages/attachment/attachment/src/error.ts':['AttachmentError'],
    'packages/attachment/attachment-local/src/image.ts':['MEDIA_TYPES','carriesRetainedMetadata','imageMetadata','probeImage'],
    [imageStorePath]:['ID_PATTERN','digest','ensureReference','normalizedImagePath','readImageFile'],
  },context);
  const root=await mkdtemp(join(tmpdir(),'dsh-image-read-'));
  const rows=[];
  const add=(label,reference)=>rows.push({label,reference});
  try {
    for(const [format,mediaType] of [['png','image/png'],['jpeg','image/jpeg'],['gif','image/gif'],['webp','image/webp']]){
      let pipeline=sharp({create:{width:3,height:2,channels:3,background:'#aa1166'}});
      if(format==='jpeg')pipeline=pipeline.withMetadata({orientation:6});
      const data=await pipeline[format]().toBuffer();
      const hash=createHash('sha256').update(data).digest('hex');
      const reference={attachmentId:'sha256:'+hash,mediaType,bytes:data.length,width:format==='jpeg'?2:3,height:format==='jpeg'?3:2};
      const path=context.normalizedImagePath(root,reference);
      await mkdir(dirname(path),{recursive:true});
      await writeFile(path,data);
      add(format,reference);
      if(format==='png'){
        for(const [field,value] of Object.entries({bytes:data.length+1,width:9,height:11,mediaType:'image/jpeg'}))
          add('mismatch-'+field,{...reference,[field]:value});
        add('unknown-id',{...reference,attachmentId:'sha256:'+'b'.repeat(64)});
        add('bad-id',{...reference,attachmentId:'sha256:../other'});
        const bad={...reference,attachmentId:'sha256:'+'c'.repeat(64)}, badPath=context.normalizedImagePath(root,bad);
        await mkdir(dirname(badPath),{recursive:true});await writeFile(badPath,data);
        add('corrupt-digest',bad);
        const junk=Buffer.from('unrecognized raster'),invalid={...reference,attachmentId:'sha256:'+createHash('sha256').update(junk).digest('hex')};
        const invalidPath=context.normalizedImagePath(root,invalid);
        await mkdir(dirname(invalidPath),{recursive:true}); await writeFile(invalidPath,junk);
        add('invalid-image',invalid);
      }
    }
    const expected=[];
    for(const {label,reference} of rows){
      try{
        const value=await context.readImageFile(root,reference);
        expected.push({bytes:Buffer.from(value.data).toString('hex')});
      }catch(error){
        if(!error.code || !error.message || ['png','jpeg','gif','webp'].includes(label)) throw error;
        expected.push({code:error.code,message:error.message});
      }
    }
    const actual=run({root,references:rows.map(r=>r.reference)});
    if(!Array.isArray(actual)||actual.length!==rows.length)throw Error('Image read result count differs');
    for(const [i,row] of rows.entries())if(!isDeepStrictEqual(expected[i],actual[i]))throw Error(
      'Image read mismatch: '+JSON.stringify({label:row.label,expected:expected[i],actual:actual[i]}));
    return rows.map(r=>r.label);
  }finally{await rm(root,{recursive:true,force:true});}
}
