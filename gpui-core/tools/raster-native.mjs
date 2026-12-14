// Extract the dependency's buffer workers at build time. Rust owns admission,
// transforms and scheduling. The shared library exports only the byte-buffer ABI.
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync,mkdirSync,copyFileSync} from 'node:fs';
import {resolve,join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
const root=fileURLToPath(new URL('../',import.meta.url));
const pins={
  'common.h':'70a4f13f5e56a956edd8340066240865e39d3039157bd511930de2bf5aa17ba9','common.cc':'c3c56a37bb780dfd97ee53d3556d9ba3d674b1b9cf7d57caf94248f982207a75',
  'operations.h':'6f41d329634471dff8e093d12e38ff356293079e2aeecc5b922fc23ba99799e6','operations.cc':'a61e6545cde7d2f2ae508b4eceeeec9db9ef711211d5cba1ed470f9325f914fb',
  'pipeline.h':'e09c3dbd873071a373e6d95679b470a6fe1be5fc2ef781b00fd87958b5ab5e98','pipeline.cc':'445ed9aa726806dc01188cf13a2866ee47ccd38504cddd049e4e639703edc0e9',
  'metadata.h':'5e02c25ec821a525b0caf31161b1e8675ff32cfd098c17cda0b888440362b057','metadata.cc':'a127c134c9e537db9c63962ff1aa1d0762a8d517d746a844e6b43b299e11a581',
};
const only=(s,key)=>{const i=s.indexOf(key);if(i<0||s.indexOf(key,i+key.length)>=0)throw Error('Unexpected codec source anchor '+key);return i;};
function section(s,a,b){return s.slice(only(s,a),only(s,b));}
export function generateWorkers(dir){
  mkdirSync(dir,{recursive:true});
  for(const [name,sha] of Object.entries(pins)){
    let s=readFileSync(join(root,'node_modules/sharp/src',name),'utf8').replaceAll('\r\n','\n');
    if(createHash('sha256').update(s).digest('hex')!==sha)throw Error('Unreviewed native codec source '+name);
    s=s.replace('#include <napi.h>','#include <cstring>\n#include <functional>\n#include <mutex>');
    if(name==='common.h')s=s.replace(section(s,'  // Convenience methods','  enum class ImageType'),'');
    if(name==='common.cc')s=s.replace(section(s,'  // Convenience methods','  // How many tasks are in the queue?'),'');
    if(name==='pipeline.h'||name==='metadata.h')s=s.replace(/^Napi::Value .*;$/m,'');
    if(name==='pipeline.cc'||name==='metadata.cc'){
      const key=name==='pipeline.cc'?'Pipeline':'Metadata';
      const worker=key+'Worker';
      const helpers=key==='Pipeline'?section(s,'  void MultiPageUnsupported(','\n};\n\n/*\n  pipeline(options'):''; 
      const after=key==='Metadata'?s.slice(only(s,'const char *PNG_COMMENT_START =')):'';
      const ctor='class '+worker+' {\n public:\n  explicit '+worker+'('+key+'Baton* b) : baton(b) {}\n';
      s=s.slice(0,only(s,'class '+worker+' :'))+ctor+section(s,'  void Execute()','  void OnOK()')+
        ' private:\n  '+key+'Baton* baton;\n'+helpers+'\n};\n'+after;
      s=s.replace(/ +sharp::counter(?:Queue--|Process\+\+);\n/g,'');
    }
    if(s.includes('Napi::')||s.includes('<napi.h>'))throw Error('Unexpected JS runtime dependency '+name);
    writeFileSync(join(dir,name),s);
  }
  copyFileSync(join(root,'runtime/native/raster/bridge.cc'),join(dir,'bridge.cc'));
}
if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url))generateWorkers(resolve(process.argv[2]));

