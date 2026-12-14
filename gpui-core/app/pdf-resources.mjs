import {readFileSync,readdirSync} from 'node:fs';
import {createRequire} from 'node:module';
import {dirname,join} from 'node:path';
const require=createRequire(import.meta.url);
function pdfLicenseFiles(root) {
    return ['LICENSE', ...['cmaps', 'standard_fonts', 'wasm'].flatMap(directory => readdirSync(join(root, directory)).filter(name => name.startsWith('LICENSE')).sort()
            .map(name => `${directory}/${name}`))];
}
function pdfLicenseBanner() {
    const root = dirname(require.resolve('pdfjs-dist/package.json'));
    const notice = pdfLicenseFiles(root).map(name => `${name}\n\n${readFileSync(join(root, name), 'utf8').trimEnd()}`).join('\n\n');
    return ['//! Bundled PDF.js license notices', ...notice.split('\n').map(line => `// ${line}`)].join('\n');
}
function pdfAssets() {
    const root = dirname(require.resolve('pdfjs-dist/package.json'));
    return JSON.stringify(Object.fromEntries([
        ['cMapUrl', 'cmaps'], ['standardFontDataUrl', 'standard_fonts'], ['wasmUrl', 'wasm'],
    ].map(([kind, directory]) => [kind, Object.fromEntries(readdirSync(join(root, directory)).filter(name => !name.startsWith('LICENSE')).sort()
            .map(name => [name, readFileSync(join(root, directory, name)).toString('base64')]))])));
}
export function documentPdfResources(){
  const target='/client-modules/packages/client/ui-sidebar-documentpreview/src/client/pdf/assets.js';
  return {name:'document-pdf-resources',
    transform(code,id){
      if(!id.split('?')[0].replaceAll('\\','/').endsWith(target))return null;
      if(!code.includes('__DSH_PDFJS_ASSETS__'))throw Error('Missing PDF binary asset binding');
      return {code:code.replace('__DSH_PDFJS_ASSETS__',()=>pdfAssets()),map:null};
    },
    generateBundle(){this.emitFile({type:'asset',fileName:'licenses/pdfjs.txt',source:pdfLicenseBanner()});}
  };
}
