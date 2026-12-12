// Erase TypeScript types from original files: node erase.cjs <srcDir> <outDir> <header> files...
const FACTORY=require('node:fs').realpathSync(require('node:path').join(__dirname,'../..'));  // parent folder of dsh-rust-port and dsh-rust-port-checks
const ts=require(FACTORY+'/dsh-rust-port/node_modules/typescript');
const fs=require('fs'),path=require('path');
const [src,out,header,...files]=process.argv.slice(2);
fs.mkdirSync(out,{recursive:true});
for(const f of files){
  let code=fs.readFileSync(path.join(src,f),'utf8');
  // keep blank lines through the transpiler
  code=code.replace(/^[ \t]*$/gm,'/*__BLANK__*/');
  let js=ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,removeComments:false,verbatimModuleSyntax:false,isolatedModules:true,jsx:ts.JsxEmit.Preserve},fileName:f}).outputText;
  js=js.replace(/^[ \t]*\/\*__BLANK__\*\/[ \t]*$/gm,'').replace(/\/\*__BLANK__\*\//g,'');
  js=js.replace(/(from\s+['"]\.{1,2}\/[^'"]+)\.ts(['"])/g,'$1.js$2').replace(/(import\(\s*['"]\.{1,2}\/[^'"]+)\.ts(['"])/g,'$1.js$2');
  js=js.replace(/\n{3,}/g,'\n\n');
  const target=path.join(out,f.replace(/\.ts$/,'.js'));
  fs.mkdirSync(path.dirname(target),{recursive:true});
  fs.writeFileSync(target,`// ${header.replace('%f',f)}\n`+js);
  console.log('wrote',target);
}
