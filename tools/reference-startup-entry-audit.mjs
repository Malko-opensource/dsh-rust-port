import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {startupEntrySources} from './startup-entry-audit.mjs';

// The Windows native test invokes only these pure validation declarations from
// the pinned blob. The Loader expression evaluator and plugins are never loaded.
// Inputs are parsed inside the context: isJsExpr uses `instanceof Object`, which
// is false for objects from another realm, so a cross-realm input would hide
// every expression (the Loader parses its YAML in its own realm).
const raw=readFileSync(new URL('../upstream/adapters/'+startupEntrySources[0],import.meta.url),'utf8');
const file=ts.createSourceFile('loader-options.ts',raw,ts.ScriptTarget.Latest,true);
const names=new Set(['isJsExpr','isPlainObject','validateOptions','formatIssue','formatIssues','EntryValidationError']);
const defs=file.statements.filter(s=>names.has(s.name?.text)).map(s=>s.getText().replace(/^export\s+/,''));
if(defs.length!==names.size)throw Error('Incomplete Loader validation reference');
const fn=runInNewContext(ts.transpileModule('(function(){'+defs.join('\n')+'\nreturn text=>{const options=JSON.parse(text);const issues=validateOptions(options,":");return {issues,message:issues.length?new EntryValidationError(issues).message:null}}})()',
  {compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,{}, {timeout:1000});
const options=[
  null,0,[],{}, {name:'x',disabled:{__jsExpr:'untouched'}}, {name:'x',group:true,config:[]},
  {id:0,name:42,group:null,config:[],disabled:'no',inject:[false,2,'ok'],intercept:[],isolate:{'12':false,'2':3,n:null}},
  {name:'group',group:true,config:{}}, {name:'x',inject:{__jsExpr:'opaque'},isolate:{__jsExpr:'opaque'}},
  {name:'x',disabled:{__jsExpr:12}}, {id:'nested:id',name:'',isolate:{yes:true,label:'',no:false}}, {__jsExpr:'1'},
];
process.stdout.write(JSON.stringify(options.map(input=>({input,...fn(JSON.stringify(input))}))));
