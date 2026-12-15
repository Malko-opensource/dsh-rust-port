import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {slotPublicTypes,slotRendererPath} from './slot-public-types.mjs';
import {slotCorePath} from './root-slots.mjs';
import {clientValueSource} from './client-values.mjs';
import {linkClientSource} from './client-modules.mjs';
import {gatewayResolver,gatewayTypeConfig} from './gateway-declarations.mjs';
import {referenceBytes} from './reference-values.mjs';

export function referenceSlotTypes(root,manifest,embedded) {
  const paths=[slotCorePath,slotRendererPath],entries=manifest.slotTypes;
  if(!isDeepStrictEqual(entries.map(r=>r.path),paths)) throw Error('Missing slot registration or renderer contract');
  const sources=new Map(entries.map(r=>[r.path,referenceBytes(r)]));
  const tracked=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'),'utf8')).files.map(r=>[r.path,true]));
  const packages=[...embedded].filter(([p])=>p.endsWith('/package.json')).map(([p,r])=>[p,r.data]);
  const config=gatewayTypeConfig(referenceBytes(manifest.gatewayTypeGraph.tsconfig),manifest.remoteGraph.owners,packages);
  const locate=gatewayResolver(tracked,config.paths,config.exports);
  const prefix='app/src/gateway/declarations/';
  const owners=new Map(manifest.gatewayTypeGraph.targets.filter(p=>p.startsWith(prefix))
    .map(p=>[p.slice(prefix.length).replace(/\.d\.ts$/,'.ts'),p]));
  for(const row of manifest.client)owners.set(row.path,row.target);
  for(const [index,rebuilt] of slotPublicTypes(sources,locate,owners).entries()){
    const row=entries[index],runtime=row.target.replace(/\.d\.ts$/,'.js');
    const links=row.path===slotCorePath?{'./store.ts':'./store.js','./renderer.ts':'./renderer.js'}:{};
    const js=linkClientSource(row.path,clientValueSource(sources.get(row.path).toString()),links);
    if(rebuilt.target!==row.target||runtime!==row.js||!isDeepStrictEqual(rebuilt.dependencies,row.dependencies)||
        !isDeepStrictEqual({...rebuilt.links},row.links)||readFileSync(join(root,row.target),'utf8')!==rebuilt.declaration||
        readFileSync(join(root,runtime),'utf8')!==js)throw Error('Slot implementation or declarations differ: '+row.path);
  }
  return entries.length;
}
