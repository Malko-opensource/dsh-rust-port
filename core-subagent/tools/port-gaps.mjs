import {extname, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {completionStatus} from './port-completion.mjs';

function descending(a,b) {
  return b.files-a.files || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0);
}

// An observed diagnostic identifies a candidate rule. One change may expose
// other diagnostics for the same file on a subsequent compilation.
export function pendingRules({includeFiles=false}={}) {
  const groups=new Map(), owners=new Map();
  function count(index,key,path) {
    if(!index.has(key)) index.set(key,{key,files:0,...(includeFiles?{paths:[]}:{})});
    const item=index.get(key);
    item.files++;
    if(includeFiles)item.paths.push(path);
  }
  const status=completionStatus({onPending:row=>{
    const typeFailure=row.browserTypeDiagnostic;
    let reason=typeFailure?.reason || row.browserValueDiagnostic?.reason || row.diagnostic?.replace(/^\d+:\d+:\s*/, '');
    if(!reason)reason=extname(row.path).toLowerCase() || '(no extension)';
    count(groups,[row.track,row.status,reason].join(' / '),row.path);
    if(typeFailure?.owner)count(owners,typeFailure.owner,row.path);
  }});
  return {revision:status.revision,productInputs:status.required,coverage:status.coverage,completedCode:status.completedCode,remaining:status.remaining,
    groups:[...groups.values()].sort(descending),typeDiagnosticOwners:[...owners.values()].sort(descending)};
}

if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  if(process.argv.slice(2).some(arg=>arg!=='--files'))throw Error('usage: npm run port:gaps -- [--files]');
  console.log(JSON.stringify(pendingRules({includeFiles:process.argv.includes('--files')}),null,2));
}
