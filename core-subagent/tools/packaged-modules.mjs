import {createHash} from 'node:crypto';
import {existsSync,readdirSync,readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {packagedStyleMetadata} from './browser-style-owners.mjs';
import {discoverPackageClients} from './discover-package-clients.mjs';

const faces = [
  ['typert/registry','typertRegistry','gateway/registry/client/index.js','packages/typert/registry'],
  ['connection','connection','connection/index.js'],
  ['api/gateway','gateway','gateway/client/index.js','packages/api/gateway'],
  ['api/remotes','remotes','gateway/remotes/index.js','packages/api/remotes'],
  ['api/workspace-files','workspaceFiles','workspace-files/index.js','packages/api/workspace-files'],
  ['modules','moduleSystem','client-modules/packages/client/modules/src/client/index.js'],
  ['shortcuts','shortcuts','ported/packages/client/shortcuts/src/client/index.js'],
  ['file-upload','fileUpload','attachments/file-upload-service.js'],
  ['resources','resources','client-modules/packages/client/resources/src/client/index.js'],
  ['ui-renderer','renderer','desktop-renderer.js'],
  ['ui-responsive','responsive','responsive-service.js'],
  ['ui-entry-customization','entryCustomization','entry-customization.js'],
  ['ui-directory-picker-native','directoryPicker','shell-views/directory-plugin.js'],
  ['ui-settings','settings','settings-service/index.js'],
  ['ui-settings-general','settingsGeneral','settings-views/plugin.js'],
  ['ui-context-menu','contextMenu','context-menu/index.js'],
  ['ui-file-drag','fileDrag','attachments/file-drag.js'],
  ['ui-sidebar-files','sidebarFiles','workspace-browser/index.js'],
  ['ui-sidebar-documentpreview','documentPreview','documents/plugin.js'],
  ['ui-sidebar-browser','sidebarBrowser','sidebar-browser-plugin.js'],
];
// These client entry points can be supplied by an upstream boot manifest.
// Their native profile rows will ship with the theme and workspace providers.
const manifestFaces = [
  ['ui-attachment','attachment','attachments/plugin.js'],
  ['ui-theme','theme','theme/index.js'],
  ['ui-layout','layout','shell-views/layout-plugin.js'],
  ['ui-sidebar','sidebar','shell-views/sidebar-plugin.js'],
  ['client-ui-stats','statistics','statistics/index.js','packages/experimental/client-ui-stats'],
];
const registry = 'app/src/packaged-module-catalog.js';

// The desktop ships an immutable application. A shared change may affect every face,
// including Svelte templates, shared services, styles or a Vite dependency.
function applicationRevision(root, output, revision, owned) {
  const files = new Map();
  const visit = path => {
    for (const entry of readdirSync(resolve(root,path),{withFileTypes:true})) {
      if (entry.name.startsWith('.')) continue;
      const child = path+'/'+entry.name;
      if (entry.isDirectory()) visit(child);
      else if (entry.isFile() && child !== registry && !child.endsWith('.tmp')) {
        const managed = /^app\/src\/(?:ported|translated|client-types|client-modules)\//.test(child);
        if (!managed || output.has(child) || owned.has(child)) files.set(child,undefined);
      }
    }
  };
  visit('app/src');
  for (const path of ['app/vite.config.mjs','package-lock.json']) files.set(path,undefined);
  for (const [path,data] of output)
    if (path.startsWith('app/src/') && path !== registry) files.set(path,data);
  const hash = createHash('sha256').update(revision);
  for (const path of [...files.keys()].sort()) {
    const bytes = Buffer.from(files.get(path) ?? readFileSync(resolve(root,path)));
    hash.update(path).update('\0').update(String(bytes.length)).update(':').update(bytes);
  }
  return hash.digest('hex');
}

export function packagedModules(root, output, resources, revision, syncedConfigs, owned,discovery) {
  const appRevision = applicationRevision(root,output,revision,owned);
  const catalog = [], ids = [], imports = [], styleEntries=[],styleImports=new Map();
  function includeStyles(id,target) {
    const styles=packagedStyleMetadata(target,id,output,discovery?.styles??new Map());
    if (!styles.length) return;
    const fields=styles.map(s=>{
      if (!styleImports.has(s.target)) styleImports.set(s.target,'stylesheet'+styleImports.size);
      return JSON.stringify(s.key)+': '+styleImports.get(s.target);
    });
    styleEntries.push('  ['+JSON.stringify(id)+', () => ({stylesheets:{'+fields.join(',')+'}})],');
  }
  const registered=new Set();
  for (const moduleFace of [...faces,...manifestFaces]) {
    const [dir,key,target,owner = 'packages/client/'+dir]=moduleFace;
    const path = owner+'/package.json';
    const pkg = JSON.parse(resources.get(path).raw);
    registered.add(pkg.name);
    includeStyles(pkg.name,'app/src/'+target);
    const client = pkg.dsh?.client;
    const face = pkg.exports?.['./client'];
    if (client?.platform !== 'web' || !(typeof face === 'string' || typeof face?.default === 'string') ||
        (!output.has('app/src/'+target) &&
         !(owned.has('app/src/'+target) && existsSync(resolve(root,'app/src/'+target))))) {
      throw Error('Missing packaged web module face: '+dir);
    }
    const {inject,immediately,external} = client;
    for (const values of [inject,external]) if (values !== undefined &&
        !(Array.isArray(values) && values.every(id => typeof id === 'string'))) throw Error('Invalid dependencies: '+dir);
    if (immediately !== undefined && typeof immediately !== 'boolean') throw Error('Invalid immediately flag: '+dir);
    const rev = createHash('sha1').update(pkg.name).update('\0').update(appRevision).digest('hex').slice(0,12);
    const host = owner+'/src/index.ts';
    const configPath = syncedConfigs.has(host) ? host : undefined;
    if (key==='shortcuts' && !configPath) throw Error('Missing synced shortcut configuration');
    if (key==='connection' && !configPath) throw Error('Missing synced connection recovery configuration');
    if (['contextMenu','documentPreview'].includes(key) && !configPath) throw Error('Missing synced configuration for '+dir);
    if (faces.includes(moduleFace)) catalog.push({id:pkg.name,rev,inject,immediately,external,configPath});
    ids.push('  '+key+': '+JSON.stringify(pkg.name)+',');
    if (key !== 'moduleSystem') imports.push('  ['+JSON.stringify(pkg.name)+', () => import('+JSON.stringify('./'+target)+')],');
  }
  const discovered=discovery?discoverPackageClients({...discovery,resources,already:registered}):[];
  for(const entry of discovered) {
    includeStyles(entry.id,entry.target);
    if(!output.has(entry.target))throw Error('Missing generated client entry: '+entry.path);
    imports.push('  ['+JSON.stringify(entry.id)+', () => import('+JSON.stringify('./'+entry.target.slice('app/src/'.length))+')],');
    if(entry.host) {
      const rev=createHash('sha1').update(entry.id).update('\0').update(appRevision).digest('hex').slice(0,12);
      catalog.push({id:entry.id,rev,inject:entry.inject,immediately:entry.immediately,external:entry.external,
        configPath:syncedConfigs.has(entry.host)?entry.host:undefined});
    }
  }
  output.set('runtime/resources/packaged-modules.json',JSON.stringify(catalog,null,2)+'\n');
  output.set(registry,['// Generated from the packaged client entry points.',
    ...[...styleImports].map(([path,name])=>'import '+name+' from '+JSON.stringify('./'+path.slice('app/src/'.length))+';'),
    'export const packageIds = Object.freeze({',...ids,'});',
    'export const packagedImports = new Map([',...imports,']);','export const packagedMetadata = new Map([',...styleEntries,']);',''].join('\n'));
  return discovered;
}
