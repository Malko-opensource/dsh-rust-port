// Strip TypeScript types from one original module, keeping comments and layout; prints JS to stdout.
// Usage: node strip-types.mjs <file.ts>
import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
const require=createRequire(new URL('../../dsh-rust-port/package.json',import.meta.url));
const ts=require('typescript');
const source=readFileSync(process.argv[2],'utf8');
const out=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,verbatimModuleSyntax:false,removeComments:false,useDefineForClassFields:true,jsx:ts.JsxEmit.Preserve}});
process.stdout.write(out.outputText);
