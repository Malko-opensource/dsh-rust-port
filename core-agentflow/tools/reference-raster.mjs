import {createHash} from 'node:crypto';
import {isDeepStrictEqual} from 'node:util';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {local,geometryPath} from './raster-policy.mjs';

export async function compareRaster(adapted,run) {
  const sharp=(await import('sharp')).default;
  const source={Error,Uint8Array,createHash,requireSharp:()=>sharp};
  evaluateDeclarations(adapted,{
    'packages/util/error/src/index.ts':['HarnessError'],
    'packages/attachment/attachment/src/error.ts':['AttachmentError'],
    'packages/util/brand/src/index.ts':['brandString'],
    [geometryPath]:['requestImageDimensions','longEdgeDimensions'],
    [local+'image.ts']:['MEDIA_TYPES','carriesRetainedMetadata','imageMetadata','detectImage','encodedAlphaIsCompatible'],
    [local+'encoding.ts']:['IMAGE_ENCODING_QUALITIES','WEBP_ENCODING_EFFORT','encode','encodingLadder','encodeFirstWithinLimit','isExhaustedEncoding'],
    [local+'normalization.ts']:['canPassThroughNormalization','verifyNormalizedImage','preparedPipeline','initialDimensions','normalizeImage'],
    [local+'store.ts']:['prepareImageFile','inspectMetadata','digest','displayName'],
  },source);
  const limits={maxImageBytes:50*1024*1024,maxImagesPerMessage:20,maxMessageImageBytes:200*1024*1024,
    maxImagePixels:64000000,maxImageDimension:65535,mediaTypes:['image/png','image/jpeg','image/webp','image/gif']};
  const policy={maxPixels:4194304,maxDimension:8192,maxBytes:4194304};
  const rows=[];
  function add(label,data,mediaType,overrides={},extra={}){rows.push({label,data,mediaType,limits,policy,...extra, ...overrides});}
  const texture=Buffer.alloc(41*29*4);
  for(let i=0;i<texture.length;i++) texture[i]=(i*71+(i>>3)*23+(i>>6)*31)%256;
  const pattern=()=>sharp(texture,{raw:{width:41,height:29,channels:4}});
  const opaque=await pattern().removeAlpha().png().toBuffer();
  const alpha=await pattern().png().toBuffer();
  const jpeg=await pattern().removeAlpha().jpeg().toBuffer();
  add('unchanged RGB PNG',opaque,'image/png',{name:'C:\\private/a\\  sample\u0001.png  '});
  add('unchanged RGBA PNG',alpha,'image/png',{name:'z'.repeat(254)+'🌎'});
  add('unchanged JPEG',jpeg,'image/jpeg');
  add('WebP',await pattern().webp().toBuffer(),'image/webp');
  add('opaque alpha WebP',await sharp({create:{width:12,height:8,channels:4,background:'#779944ff'}}).png().toBuffer(),'image/png',{policy:{...policy,maxDimension:5}});
  add('preserve alpha',alpha,'image/png',{policy:{...policy,maxPixels:87,maxDimension:7}});
  add('16-bit PNG',await pattern().toColourspace('rgb16').png().toBuffer(),'image/png');
  for(const orientation of [2,5,6,8]){
    add('EXIF '+orientation,await pattern().removeAlpha().withMetadata({orientation}).jpeg().toBuffer(),'image/jpeg',{policy:{...policy,maxPixels:190,maxDimension:11}});
  }
  add('GIF',await pattern().gif().toBuffer(),'image/gif');
  add('multi-frame GIF',await sharp(Buffer.concat([texture,texture]),{raw:{width:41,height:58,channels:4,pageHeight:29}}).gif({delay:[40,70]}).toBuffer(),'image/gif');
  add('smallest representation',opaque,'image/png',{policy:{...policy,maxBytes:1}});
  add('type mismatch',jpeg,'image/png');
  add('malformed header',Buffer.from([71,73,70]),'image/gif');
  add('broken scan',jpeg.subarray(0,Math.floor(jpeg.length*.75)),'image/jpeg');
  add('empty',Buffer.alloc(0),'image/png');
  add('bytes first',jpeg,'image/png',{limits:{...limits,maxImageBytes:1,maxImagePixels:1,maxImageDimension:1}});
  add('pixels before side',jpeg,'image/png',{limits:{...limits,maxImagePixels:1,maxImageDimension:1}});
  add('side before mismatch',jpeg,'image/png',{limits:{...limits,maxImageDimension:1}});
  const geometry=[[101,100,110,undefined,undefined],[100,101,110],[11,13,50],[9,2,120,3,1],[1,1,20],[401,1,56],[2,17,19,2,4]];
  const edges=[[6,9,2],[9,6,2],[5,8,8],[1,901,13],[4,1,2],[1,4,2]];
  const images=[];
  for(const row of rows){
    try{
      const value=await source.prepareImageFile(row,row.limits,row.policy);
      images.push({data:Buffer.from(value.data).toString('base64'),ref:value.ref});
    }catch(e){if(!e.code)throw e;images.push({code:e.code,message:e.message,cause:e.cause?.message??null});}
  }
  const actual=run({images:rows.map(({label,data,...rest})=>({...rest,data:data.toString('base64')})),
    geometry:geometry.map(([w,h,p,m,n])=>[w,h,p,m??null,n??null]),edges});
  const plain=value=>JSON.parse(JSON.stringify(value));
  for(const [i,row] of rows.entries())if(!isDeepStrictEqual(actual.images?.[i],plain(images[i])))throw Error('Image normalization differs: '+row.label);
  const projected=geometry.map(args=>source.requestImageDimensions(...args));
  const longEdges=edges.map(args=>source.longEdgeDimensions(...args));
  if(actual.images.length!==rows.length||!isDeepStrictEqual(actual.geometry,plain(projected))||!isDeepStrictEqual(actual.edges,plain(longEdges)))throw Error('Image projection dimensions or case count differ');
  return {images:rows.map(r=>r.label),geometry:geometry.length,longEdges:edges.length};
}
