import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import {transform} from 'lightningcss';
import {cssClassDeclaration} from './stylesheet-declarations.mjs';
import {styleDependencies} from './style-modules.mjs';

// The original loader returns a default class map and defers CSS text to
// module metadata. Keep the same ownership and avoid inserting global styles
// when a consumer is merely imported.
export function browserStyleOwners({sources,styles,packages,preset,classTypes=new Map()}) {
  const bytes=Buffer.from(preset);
  if(createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex')!=='f1d3a8f198ad6366c547b6dcf152d35a78649e09')
    throw Error('Browser CSS module compiler preset changed');
  const candidates=new Set(),owners=new Map();
  for(const [path,raw] of sources) {
    const source=raw.toString();
    if(!source.includes('.module.css')) continue;
    const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
    for(const s of tree.statements) if(ts.isImportDeclaration(s)&&s.importClause?.name&&!s.importClause.namedBindings&&
        !s.importClause.isTypeOnly&&!s.attributes&&ts.isStringLiteral(s.moduleSpecifier)&&/^\.\.?\/.+\.module\.css$/.test(s.moduleSpecifier.text)) {
      const target=posix.join(posix.dirname(path),s.moduleSpecifier.text);
      if (styles.has(target)) candidates.add(target);
    }
  }
  for(const path of candidates) {
    const raw=styles.get(path),rel=path.indexOf('/src/');
    if(rel<0)continue;
    const base=path.slice(0,rel), manifest=packages.get(base+'/package.json');
    if(!manifest)continue;
    const deps=styleDependencies(path,raw.toString(),styles);
    if(!deps||deps.length)continue;
    const name=JSON.parse(manifest.raw).name,key=path.slice(base.length+1);
    // Use the full repository-relative id so similarly named sheets in different packages stay distinct.
    const result=transform({filename:path,code:raw,minify:true,cssModules:{pattern:'[hash]_[local]'}});
    const classes=Object.entries(result.exports??{}).sort(([a],[b])=>a<b?-1:a>b?1:0);
    if(!classes.length||classes.some(([k,v])=>k==='__proto__'||v.composes.length)) continue;
    const target='app/src/client-modules/'+path+'.js',declarationTarget=target.replace(/\.js$/,'.d.ts');
    const values=Object.fromEntries(classes.map(([k,v])=>[k,v.name]));
    const js='export default '+JSON.stringify(values)+';\n';
    const declaration=classTypes.has(path)?cssClassDeclaration(classTypes.get(path)):'declare const styles: {\n'+classes.map(([k])=>'  '+JSON.stringify(k)+': string;').join('\n')+'\n};\nexport default styles;\n';
    const css=result.code.toString(),metadataTarget=target.replace(/\.js$/,'.meta.js');
    const metadata='export default {text: () => '+JSON.stringify(css)+'};\n';
    owners.set(path,{path,target,declarationTarget,metadataTarget,metadata,package:name,key,js,declaration,css});
  }
  return owners;
}

// Traverse eagerly imported local modules in their ESM evaluation order. A
// dynamic import owns its own chunk and is outside this static manifest.
export function packagedStyleMetadata(entry,packageId,generated,styles) {
  if (!styles.size) return [];
  const done=new Set(),used=new Map();
  function visit(path) {
    if(done.has(path))return;
    done.add(path);
    const style=styles.get(path);
    if(style) {
      const key=style.package===packageId?style.key:'node_modules/'+style.package+'/'+style.key;
      used.set(key,{key,target:style.metadataTarget});
      return;
    }
    const raw=generated.get(path);
    if(!raw||!(/\.[cm]?[jt]s$/.test(path)))return;
    const tree=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
    for(const n of tree.statements) {
      if(!(ts.isImportDeclaration(n)||ts.isExportDeclaration(n))||n.isTypeOnly||n.importClause?.isTypeOnly)continue;
      const spec=n.moduleSpecifier?.text;
      if(spec?.startsWith('.'))visit(posix.join(posix.dirname(path),spec));
    }
  }
  visit(entry);
  return [...used.values()];
}
