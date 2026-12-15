import {readFileSync} from 'node:fs';
import {readFile} from 'node:fs/promises';
import {dirname} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {inspect} from 'node:util';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import * as yaml from 'yaml';
import {referenceBytes} from './reference-values.mjs';

const manifest=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url)));
function original(path) {
  const raw=referenceBytes(manifest.adapted.find(row=>row.path===path)).toString();
  return ts.createSourceFile(path,raw,ts.ScriptTarget.Latest,true);
}
function declarations(file,names){
  return names.map(name=>{
    const stmt=file.statements.find(s=>s.name?.text===name||
      ts.isVariableStatement(s)&&s.declarationList.declarations.some(v=>v.name.getText()===name));
    if(!stmt)throw Error('Missing original '+file.fileName+' '+name);
    return stmt.getText().replace(/^export\s+/,'');
  }).join('\n');
}
const boot=original('packages/boot/app-boot/src/index.ts');
const include=original('vendor/include/src/index.ts');
const composition=original('packages/boot/app-boot/src/startup-diagnostics.ts');
const fatal=original('apps/desktop-host/src/fatal-diagnostic.ts');
const util=original('vendor/loader/src/config/utils.ts');
const cls=include.statements.find(s=>ts.isClassDeclaration(s)&&s.name?.text==='Include');
const methods=['[Service.init]','_read','_locate'].map(name=>cls.members.find(m=>m.name?.getText()===name).getText());

const code=[
  declarations(util,['isPlainObject','isJsExpr','validateOptions']),
  declarations(include,['ConfigFileError','isENOENT','parseSyntax','yamlOptions','unresolvedAliases','findInvalidEntries','seek']),
  'class FileReader {'+methods.join('\n')+'}',
  declarations(boot,['StartupError','formatActivationError','startupDiagnostic','failureDetail','auditStartupEntries',
    'identify','activeGroups','rejectedOptions','inactiveEntries','requiredStartupEntryIds','FIBER_DISPOSED',
    'FIBER_ACTIVE','FIBER_FAILED','FIBER_PENDING','mountRootInclude','boot']),
  declarations(composition,['stateName','pluginState','captureStartupComposition']),
  declarations(fatal,['MAX_FATAL_DIAGNOSTIC_CHARS','MAX_ORIGINAL_ERROR_CHARS','MAX_STARTUP_ENTRY_CHARS','formatFatalDiagnostic']),
].join('\n');

// Drive only the initial read and audit against one real file. The Loader carrier holds the
// resulting failure until boot tears it down. No package module is imported or executed.
const carrier=`
  const bootstrapIncludes=new WeakMap(), Loader={},Group={},Include=FileReader,EntryTree={sep:':'};
  const dshHomePath={},dshPath={},prepareProfilePatches=()=>[],observeLoaderRejectionCheckpoint=async()=>{};
  class Context {
    reflect={store:{}};
    logger={exporter(){},warn(){}};
    fiber={dispose:async()=>{this.loader=undefined;}};
    provide(){}
    get(key){return this[key];}
    async plugin(){
      const entries=[];
      this.loader={builtins:{},root:{data:[]},entries:()=>entries,resolve:id=>entries.find(e=>e.id===id),await:async()=>{},
        create:async options=>{
          const file=Object.assign(new FileReader(),{filename:fileURLToPath(options.config.path),config:options.config,type:'application/yaml'});
          try {await file[Service.init]().next();} catch(error){
            const fiber={state:FIBER_FAILED,await:async()=>{throw error;}};
            entries.push({id:options.id,options,disabled:false,fiber,parent:{tree:{ctx:this}}});
            this.loader.root.data.push(options);
            return options.id;
          }
          throw Error('Expected an initial file failure');
        }};
    }
  }
  (async()=>{
    try { await boot('dsh',filename); } catch(error){
      if(!(error instanceof StartupError))throw error;
      const cause=error.cause.errors[0],report=formatFatalDiagnostic(error);
      return {path:error.startup.configurationPath, error:cause.name, message:cause.message,
        accepted: error.entries[0].required, stage:cause.stage??null,
        composition:error.composition, section:report.slice(report.indexOf('--- startup composition ---'))};
    }
    throw Error('Expected a required entry failure');
  })()`;
const env={...yaml,readFile,dirname,fileURLToPath,pathToFileURL,inspect,Service:{init:Symbol('init')}};
const tags=declarations(include,['JsExpr']);
const program=ts.transpileModule(tags+'\n'+code+'\n'+carrier,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
export function rootIncludeFailureReference(filename){
  return runInNewContext(program,{...env,filename},{timeout:1500});
}
if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url){
  process.stdout.write(JSON.stringify(await Promise.all(process.argv.slice(2).map(rootIncludeFailureReference))));
}
