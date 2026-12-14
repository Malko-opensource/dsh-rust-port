import {readFileSync} from 'node:fs';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {isAbsolute,resolve} from 'node:path';
import {requestedViewMounts,validPartSites} from './product-view-mounts.mjs';

const normalized=p=>p?.split('?')[0].replaceAll('\\','/');
const base=fileURLToPath(new URL('../',import.meta.url));

// Follow the primary entry's real static and lazy chunks. A module present
// only in a different desktop window, a test entry, or a tree-shaken chunk
// does not satisfy the primary window's renderer contract.
export function verifyMountedBundle(bundle,mounts,root){
  const chunks=Object.values(bundle).filter(chunk=>chunk.type==='chunk');
  const byName=new Map(chunks.map(chunk=>[chunk.fileName,chunk]));
  const local=p=>normalized(resolve(root,p));
  const entry=chunks.find(chunk=>chunk.isEntry&&normalized(chunk.facadeModuleId)===local('app/index.html'));
  if(!entry||!mounts?.length)throw Error('Missing primary entry or its mounted views');
  const frontier=new Set([entry.fileName]),modules=new Set();
  for(const name of frontier){
    const chunk=byName.get(name);
    for(const [id,code] of Object.entries(chunk.modules))
      if(code.renderedLength!==0)modules.add(normalized(id));
    for(const ref of [...chunk.imports,...chunk.dynamicImports])if(byName.has(ref))frontier.add(ref);
  }
  const asserted=new Set();
  for(const row of mounts){
    for(const view of row.components){
      for(const part of [view.target,...view.sites.map(site=>site.consumer)]){
        if(isAbsolute(part)||!modules.has(local(part)))throw Error('Mounted view missing from primary bundle: '+part);
      }
      asserted.add(view.target);
    }
  }
  return {views:asserted.size,chunks:frontier.size};
}

export async function buildWithMountChecks({write=true}={}){
  const {build}=await import('vite');
  const manifest=JSON.parse(readFileSync(resolve(base,'upstream/translated.json'),'utf8'));
  const mounts=manifest.mountedViews,consumers=new Map();
  for(const row of mounts)for(const c of row.components)for(const {consumer} of c.sites)
    if(!consumers.has(consumer))consumers.set(consumer,readFileSync(resolve(base,consumer)));
  const actual=requestedViewMounts(consumers);
  for(const row of mounts)for(const c of row.components){
    const sites=actual.get(row.path)?.filter(s=>s.name===c.name);
    if(c.renderPart){
      const source=manifest.adapted.find(r=>r.path===row.path)?.source??manifest.uiProjections.find(r=>r.path===row.path)?.source;
      if(!source||!validPartSites(c.renderPart,sites,readFileSync(resolve(base,source))))throw Error('Product JSX capture sites differ: '+c.name);
    }
    if(JSON.stringify(sites)!==JSON.stringify(c.sites))throw Error('Product view call sites differ: '+row.path+'#'+c.name);
  }
  let evidence;
  await build({root:resolve(base,'app'),configFile:resolve(base,'app/vite.config.mjs'),build:{write},
    plugins:[{name:'verify-mounted-product-views',apply:'build',generateBundle(_options,bundle){
      evidence=verifyMountedBundle(bundle,mounts,base);
    }}]});
  if(!evidence)throw Error('Primary bundle evidence was unavailable');
  console.log('Verified '+evidence.views+' projected views in the primary desktop bundle.');
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url)await buildWithMountChecks();
