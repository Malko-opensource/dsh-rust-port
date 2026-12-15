import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {referenceBytes} from './reference-values.mjs';
import {gatewayResolver,gatewayTypeConfig,generatedTypePath} from './gateway-declarations.mjs';
import {inferWithPublishedTypes,publishedTypeBytes} from './client-anchored-inference.mjs';

// Reconstruct the source's dependency selection from the pinned workspace and
// the public signatures actually shipped with the renderer.
export function referenceClientInference(root,manifest,embedded,libraries) {
  const checkedImports=row=>row.publishedTypeImports??row.runtimeLinks?.publishedImports;
  const entries=[...manifest.browserValues,...manifest.browserTypes].filter(checkedImports);
  for (const row of entries) if (row.publishedTypeImports && row.runtimeLinks?.publishedImports &&
      !isDeepStrictEqual(row.publishedTypeImports,row.runtimeLinks.publishedImports)) throw Error('Conflicting original compiler inputs: '+row.path);
  const generated=publishedTypeBytes(root,manifest.checkedTypeFiles,readFileSync);
  const originals=new Map(entries.map(r=>[r.path,referenceBytes(r)]));
  const tracked=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'),'utf8')).files.map(r=>[r.path,true]));
  for(const owner of manifest.remoteGraph.owners) tracked.set(generatedTypePath(owner),true);
  const packages=[...embedded].filter(([p])=>p.endsWith('/package.json')).map(([p,r])=>[p,r.data]);
  const cfg=gatewayTypeConfig(referenceBytes(manifest.gatewayTypeGraph.tsconfig),manifest.remoteGraph.owners,packages);
  const locate=gatewayResolver(tracked,cfg.paths,cfg.exports);
  const published=new Map([...manifest.client.map(r=>[r.path,r.target]),...manifest.browserTypes.map(r=>[r.path,r.target]),
    ...manifest.browserValues.filter(r=>r.whole).map(r=>[r.path,r.declarationTarget])]);
  const gateway=new Set(manifest.gatewayTypeGraph.targets),anchors=new Map();
  for (const row of entries) for (const edge of checkedImports(row)) {
    if (edge.external) continue;
    const allowedGateway=edge.target==='app/src/gateway/declarations/'+edge.origin.replace(/(?:\.d)?\.tsx?$/,'.d.ts')&&gateway.has(edge.target);
    const style=manifest.browserStyles.some(r=>r.path===edge.origin&&r.declarationTarget===edge.target);
    const slot=manifest.slotTypes.some(r=>r.path===edge.origin&&r.target===edge.target);
    const control=manifest.controlTypeModules?.some(r=>r.path===edge.origin&&r.declarationTarget===edge.target);
    const projected=manifest.uiProjections.some(r=>r.whole&&r.path===edge.origin&&r.targets.includes(edge.target)&&edge.target.endsWith('/index.d.ts'));
    const allowedBrowser=slot || style || control || projected || published.get(edge.origin)===edge.target || manifest.client.some(r=>r.path===edge.origin&&r.target===edge.target) ||
      manifest.browserTypes.some(r=>r.path===edge.origin&&r.target===edge.target);
    if ((!allowedGateway&&!allowedBrowser)||locate(edge.specifier,row.path)!==edge.origin||
        anchors.has(edge.origin)&&anchors.get(edge.origin)!==edge.target)
      throw Error('Public browser compiler dependency differs: '+row.path+' -> '+edge.specifier);
    anchors.set(edge.origin,edge.target);
  }
  const result=inferWithPublishedTypes({root,sources:originals,paths:originals.keys(),resolve:locate,anchors,generated,libraries});
  const used=new Set();
  for (const row of entries) {
    const checked=result.get(row.path);
    if (!checked || !isDeepStrictEqual(checked.imports,checkedImports(row)))
      throw Error('Original public type inference differs: '+row.path);
    for(const key of checked.files.keys()) used.add(key);
  }
  if (used.size!==generated.size) throw Error('Published type input set differs');
  return result;
}
