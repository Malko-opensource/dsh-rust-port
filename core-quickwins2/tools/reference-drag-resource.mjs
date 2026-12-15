import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { lstat, mkdir, mkdtemp, open, realpath, rm, stat, writeFile } from 'node:fs/promises';
import { basename, join, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { evaluateDeclarations } from './reference-declarations.mjs';
import { addressSource, dragSource } from './desktop-file-drag.mjs';
import { dragHostSource } from './drag-resource.mjs';

// Compare the pinned Host protocol and the desktop's second verification with the mounted
// Rust reader. The reference context supplies local-authority operations for this fixture.
export async function compareDragResources(adapted, run) {
  const ctx = {createHash, createReadStream, stat, AbortSignal, Uint8Array, Error};
  evaluateDeclarations(adapted, {
    [addressSource]: ['FILE_ADDRESS_PREFIX','encodeSegment','encodePath','isDriveSegment','sessionFileAddress','parseFileAddress'],
    [dragHostSource]: ['localDragResource'],
    [dragSource]: ['sameVersion','verifiedVersion'],
  }, ctx);
  const folder = await mkdtemp(join(tmpdir(), 'dsh-borrow-'));
  try {
    const root = await realpath(folder), work = join(root, 'workspace');
    await mkdir(work);
    const large = Buffer.alloc(2*65536+3,0x75);
    await writeFile(join(work, '문서.bin'),large);
    await writeFile(join(work, 'empty.txt'), '');
    const fs = {
      async lstat(p,{cwd}) {
        try { const v=await lstat(resolve(cwd,p)); return {type:v.isFile()?'file':'other'}; }
        catch(e) { if(e.code==='ENOENT') return undefined; throw e; }
      },
      async resolve(p,opts) { return {targetKey:await realpath(resolve(opts?.cwd??work,p))}; },
      processPath: t=>t.targetKey, processPathFromHostPath:p=>p,
      async stat(t) {
        const v=await stat(t.targetKey,{bigint:true});
        return {type:v.isFile()?'file':'other',size:Number(v.size),version:[v.dev,v.ino,v.size,v.mtimeNs,v.ctimeNs].join(':')};
      },
      async readByteRange(t,{offset,length}) {
        const handle=await open(t.targetKey,'r');
        try {const b=Buffer.alloc(length);const {bytesRead}=await handle.read(b,0,length,offset);return b.subarray(0,bytesRead);}
        finally {await handle.close();}
      },
    };
    const services={fs,workspaceFiles:{scopeOf:id=>id==='stored'?{workspaceRoot:work}:undefined}};
    const address=(name,id='stored')=>ctx.sessionFileAddress(id,name);
    const sample={address:address('문서.bin'),name:'문서.bin'};
    const cases=[
      {...sample,label:'multiple read ranges',size:large.length,hash:createHash('sha256').update(large).digest('hex')},
      {...sample,label:'renamed',name:'renamed.bin'}, {...sample,label:'size changed',size:2},
      {...sample,label:'different hash',hash:'0'.repeat(64)},
      {label:'authorized empty file',address:address('empty.txt'),name:'empty.txt'},
      {label:'unknown session',address:address('empty.txt','absent'),name:'empty.txt'},
      {label:'raw path',address:join(work,'empty.txt'),name:'empty.txt'},
      {label:'directory',address:address(''),name:'workspace'},
      {label:'missing',address:address('absent'),name:'absent'},
    ];
    const expected=[];
    for(const item of cases) {
      try {
        const file=await ctx.localDragResource({get:key=>services[key]},item.address);
        const declared=file && basename(file.path)===item.name && (item.size===undefined || item.size===file.size) &&
          (item.hash===undefined || item.hash===file.sha256);
        expected.push(declared && await ctx.verifiedVersion(file,new AbortController().signal) ? 'borrow' : 'copy');
      } catch(e) { expected.push(e.message); }
    }
    const actual=await run({root,work,cases});
    if(JSON.stringify(expected)!==JSON.stringify(actual)) throw Error('Native file borrowing mismatch '+JSON.stringify({cases:cases.map(c=>c.label),expected,actual}));
    return cases.map(c=>c.label);
  } finally { await rm(folder,{recursive:true,force:true}); }
}

