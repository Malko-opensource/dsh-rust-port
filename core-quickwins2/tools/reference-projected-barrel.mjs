import {readFileSync} from 'node:fs';
import {join,posix} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {referenceBytes} from './reference-values.mjs';
import {controlPublicExports,controlIndex,controlIndexTarget} from './control-components.mjs';
import {popupPublicExports} from './component-menu.mjs';
import {projectedBarrelExports} from './tsx-projections-barrels.mjs';
import {clientResolver} from './client-modules.mjs';

export function verifyProjectedBarrel(root,manifest){
  const original=referenceBytes(manifest.adapted.find(r=>r.path===controlIndex));
  const tracked=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'))).files.map(r=>[r.path,true]));
  const resolveRelative=clientResolver(tracked,new Map(),{});
  const resolvePath=(p,s)=>{if(s.startsWith('.'))return resolveRelative(s,p)??posix.join(posix.dirname(p),s);};
  const output=new Map(manifest.uiProjections.filter(r=>r.whole).flatMap(r=>r.targets.filter(p=>/\/index\.(?:d\.ts|js)$/.test(p)).map(p=>[p,readFileSync(join(root,p))])));
  const current=controlPublicExports(original.toString()).code+popupPublicExports(original,controlIndexTarget);
  const actual=projectedBarrelExports({original,current,path:controlIndex,target:controlIndexTarget,rows:manifest.uiProjections,resolvePath,output});
  if(!isDeepStrictEqual(actual.exports,manifest.projectedControlExports)||actual.code!==readFileSync(join(root,controlIndexTarget),'utf8'))throw Error('Public Svelte barrel differs');
  return actual.exports.length;
}
