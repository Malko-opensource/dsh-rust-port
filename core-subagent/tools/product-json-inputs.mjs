import {posix} from 'node:path';

// The Host asks for <specifier>/locale/en.json, enumerates the physical English
// directory, then independently resolves every published language address.
const localeExport=/^(\.((?:\/[^*/]+)*))\/locale\/([^*/]+)\.json$/u;
const languageId=/^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*$/u;

function localTarget(dir,address,target) {
  if(typeof target!=='string'||!target.startsWith('./')||target.includes('\\')||
      /[?#%\0*]/u.test(target)||target.slice(2).split('/').some(p=>!p||p==='.'||p==='..'||p.toLowerCase()==='node_modules')){
    throw Error('Unproved local package export '+address+' in '+dir);
  }
  return posix.join(dir,target);
}

function exportedFile(exports,dir,address) {
  if(Object.hasOwn(exports,address)) {
    if(exports[address]===null)return;
    return localTarget(dir,address,exports[address]);
  }
  // Match Node's package subpath pattern precedence: longest prefix before
  // the star, then longest complete pattern for two equal prefixes.
  const matches=[];
  for(const [pattern,target] of Object.entries(exports)) {
    const star=pattern.indexOf('*');
    if(star<0||pattern.indexOf('*',star+1)>=0)continue;
    const prefix=pattern.slice(0,star),suffix=pattern.slice(star+1);
    if(address.startsWith(prefix)&&address.endsWith(suffix)&&address.length>prefix.length+suffix.length)
      matches.push({prefix,suffix,pattern,target});
  }
  matches.sort((a,b)=>b.prefix.length-a.prefix.length||b.pattern.length-a.pattern.length);
  if(!matches.length||matches[0].target===null)return;
  const {prefix,suffix,target}=matches[0];
  if(typeof target!=='string')throw Error('Unproved conditional package export '+address+' in '+dir);
  const replacement=address.slice(prefix.length,address.length-suffix.length);
  return localTarget(dir,address,target.replaceAll('*',()=>replacement));
}

// sourceFiles contains the actual bytes for every JSON file in the resolved
// locale directory. packageResources supplies this for package-root locale/**.
// Only specifiers with explicit language exports participate in this pass.
export function explicitLocaleDictionaries(dir,manifest,sourceFiles) {
  const exports=manifest.exports;
  if(!exports||typeof exports!=='object'||Array.isArray(exports))return [];
  const groups=new Set();
  for(const address of Object.keys(exports)) {
    const match=localeExport.exec(address);
    if(match)groups.add(match[1]);
  }
  const result=[];
  for(const prefix of [...groups].sort()) {
    const specifier=manifest.name+prefix.slice(1);
    const address=prefix+'/locale/';
    const english=exportedFile(exports,dir,address+'en.json');
    if(!english)continue;
    if(!english.startsWith(dir+'/locale/')||!sourceFiles.has(english))
      throw Error('Missing complete source locale directory for '+specifier+' at '+english);
    const physical=posix.dirname(english);
    const entries=[];
    const languages=new Set();
    for(const file of sourceFiles.keys()) {
      if(!file.endsWith('.json')||posix.dirname(file)!==physical)continue;
      const name=posix.basename(file),language=name.slice(0,-5),id=language.toLowerCase();
      if(!languageId.test(language)||languages.has(id))throw Error('Invalid or duplicate locale '+specifier+'/'+name);
      languages.add(id);
      const publicAddress=address+name;
      const target=exportedFile(exports,dir,publicAddress);
      if(!target||!sourceFiles.has(target))throw Error('Missing published dictionary '+specifier+'/locale/'+name);
      if(posix.dirname(target)!==physical)throw Error('Dictionary outside the English locale directory for '+specifier+'/locale/'+name);
      const raw=sourceFiles.get(target);
      JSON.parse(raw);
      entries.push({language:id,path:target});
    }
    entries.sort((a,b)=>a.language<b.language?-1:a.language>b.language?1:0);
    result.push({specifier,english,entries});
  }
  return result;
}
