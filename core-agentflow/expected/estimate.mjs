import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const P = FACTORY+'/dsh-rust-port-checks/original-841f76d/packages'
const est = await import(P + '/llm/token-meter/src/estimate.ts')
const out = {}
out.msg1 = est.estimateMessage({role:'user', content:[{type:'text', text:'hello world, 한글 😀'}]})
out.sys = est.estimateMessage({role:'system', content:[{type:'text', text:'  sys prompt  '},{type:'text', text:''},{type:'image', source:'x'}]})
out.tool = est.estimateMessage({role:'assistant', content:[{type:'reasoning', text:'think'},{type:'tool-call', id:'c1', name:'read', arguments:'{"path":"a"}'}]})
out.img = est.estimateMessage({role:'user', content:[{type:'image', mediaType:'image/png', data:'abcd', offloaded:true}]})
out.tools = est.estimateToolsTokens({tools:[{name:'a', description:'b', parameters:{type:'object'}}]})
console.log(JSON.stringify(out))
