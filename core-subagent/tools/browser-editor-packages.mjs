import {createHash} from 'node:crypto';
import {parse} from 'yaml';
import {lockedDependencyTree} from './markdown-views.mjs';

export const editorPackages=new Set(['lexical','@lexical/history','@lexical/plain-text','@lexical/text','@lexical/utils']);
export function editorPatchManifest(lockBytes,npmPackages,readPatch) {
  const lock=parse(lockBytes),importer=lock.importers['packages/client/ui-conversation'];
  const dependencies={...importer.devDependencies,...importer.dependencies};
  const verify=lockedDependencyTree(lock,npmPackages,'conversation editor',true);
  for (const name of editorPackages) verify(name,dependencies[name].version,'node_modules/'+name);
  const name='lexical', pin=dependencies[name].version,[version]=pin.split('(');
  const file=name+'@'+version+'.patch',sha256=createHash('sha256').update(readPatch(file)).digest('hex');
  if (!pin.includes('(patch_hash='+sha256+')') || lock.patchedDependencies[name+'@'+version]!==sha256)
    throw Error('The conversation editor patch differs from the pinned source');
  return [{name,version,file,sha256}];
}
