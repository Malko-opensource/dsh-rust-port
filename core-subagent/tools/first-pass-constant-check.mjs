import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,dirname} from 'node:path';

const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
function checkValue({symbol,type},value){
  assert(/^LOCAL_[A-Za-z_][A-Za-z0-9_]*$/.test(symbol));
  if(type==='boolean'){assert.equal(typeof value,'boolean');return symbol+' == '+value;}
  if(type==='number'){
    if(value==='nan')return symbol+'.is_nan()';
    assert(/^[0-9a-f]{16}$/.test(value));
    return symbol+'.to_bits() == 0x'+value;
  }
  assert(type==='string'&&Array.isArray(value)&&value.every(n=>Number.isInteger(n)&&n>=0&&n<=65535));
  return 'super::same('+symbol+', &['+value.join(',')+'])';
}

// A Rust const assertion is evaluated when rustc emits metadata. This checks
// the emitted initializers without running the application or a test binary.
export function verifyFirstPassConstants(root,revision,rustc='rustc'){
  const base=join(root,'first-pass'), index=JSON.parse(readFileSync(join(base,'index.json')));
  assert.equal(index.revision,revision);
  assert(/^[0-9a-f]{64}\/sources\.json$/.test(index.manifest));
  const sourceMap=readFileSync(join(base,index.manifest));
  assert.equal(hash(sourceMap),dirname(index.manifest));
  const manifest=JSON.parse(sourceMap),dir=join(base,dirname(index.manifest));
  assert.equal(manifest.revision,revision);
  const proof=['const fn same(a:&[u16], b:&[u16])->bool { if a.len()!=b.len(){return false;} let mut i=0; while i<a.len(){if a[i]!=b[i]{return false;}i+=1;}true }'];
  let declarations=0, modules=0;
  for(const row of manifest.files){
    const f=row.fragments?.find(fragment=>fragment.kind==='local-primitive-constants');
    if(!f)continue;
    assert(!row.path.split('/').some(s=>!s||s==='.'||s==='..'||s.includes('\\')||s.includes(':')));
    assert.equal(f.target,'runtime/'+row.path+'/local_constants.rs');
    assert(row.outputs.includes(f.target));
    const code=readFileSync(join(dir,f.target));
    assert.equal(hash(code),manifest.sha256[f.target]);
    assert.equal(f.bindings.length,f.expected.length);
    proof.push('mod m'+modules+' {',code.toString(),...f.bindings.map((b,i)=>'const _: () = assert!('+checkValue(b,f.expected[i])+');'),'}');
    modules++;declarations+=f.bindings.length;
  }
  assert(modules>0,'Missing source-local primitive declarations');
  const temp=mkdtempSync(join(tmpdir(),'dsh-first-constants-'));
  try{
    writeFileSync(join(temp,'check.rs'),proof.join('\n'));
    execFileSync(rustc,['--edition=2021','--crate-type=lib','--emit=metadata','check.rs'],{cwd:temp});
  } finally {rmSync(temp,{recursive:true,force:true});}
  return {modules,declarations};
}
