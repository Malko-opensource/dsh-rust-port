import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import ts from 'typescript';
import {launchPaths} from './launch-environment.mjs';
import {referenceBytes} from './reference-values.mjs';

function reference(rows) {
  const [snapshot,boot]=launchPaths.map(path=>ts.createSourceFile(path,referenceBytes(rows.find(r=>r.path===path)).toString(),ts.ScriptTarget.Latest,true));
  const declarations=boot.statements.filter(node=>{
    const name=ts.isVariableStatement(node)?node.declarationList.declarations[0].name?.text:node.name?.text;
    return ['BOOTSTRAP_NAMES','BOOTSTRAP_PREFIXES','HOME_LAYER_PROXY_NAMES','HOME_LAYER_ENDPOINT_NAMES',
      'isHomeLayerRouteName','isBootstrapOnly','readEnvLayer','loadLayeredEnv'].includes(name);
  });
  assert.equal(declarations.length,8);
  const body=ts.transpileModule(snapshot.text+'\n'+declarations.map(n=>n.getText(boot)).join('\n'),{
    compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}
  }).outputText;
  return [
    "import {readFileSync} from 'node:fs'; import {resolve} from 'node:path'; import {parseEnv} from 'node:util';",
    'const c=JSON.parse(readFileSync(0,"utf8")); const resolveDshHome=()=>c.home;',body,
    'const answers=s=>({values:c.queries.map(q=>(q.sources?s.getFrom(q.name,q.sources):s.get(q.name))??null),ssh:launchedThroughSsh(s)});',
    'let result; const warnings=[];',
    'if(c.layers){const env=createLaunchEnvironmentSnapshot(c.layers.map(l=>({...l,values:Object.fromEntries(l.values)})));',
    '  result=answers(launchEnvironmentOf({get:key=>key===DSH_LAUNCH_ENVIRONMENT_KEY?env:undefined}));',
    '}else{try{const s=loadLayeredEnv("dsh",c.cwd,line=>warnings.push(line));',
    '  result={snapshot:answers(s),child:c.queries.map(q=>process.env[q.name]??null),warnings};',
    '}catch(error){result={error:error.message,warnings}}}process.stdout.write(JSON.stringify(result));'
  ].join('\n');
}

export function compareLaunchEnvironment(rows,run) {
  const dir=mkdtempSync(join(tmpdir(),'dsh-env-'));
  try {
    const cases=[];
    const add=(project,user,vars=[],options={})=>{
      const base=join(dir,String(cases.length)),home=join(base,'home'),cwd=options.same?home:join(base,'project');
      mkdirSync(home,{recursive:true});
      if(!options.same)mkdirSync(cwd,{recursive:true});
      for(const [folder,content] of [[cwd,project],[home,user]]){
        if(content===undefined) continue;
        const path=join(folder,'.env');
        if(content===null)mkdirSync(path);else writeFileSync(path,content);
      }
      const keys=['PORT_LABEL','PORT_ONLY','PORT_EMPTY','mixed','MIXED','SSH_CONNECTION','SSH_TTY',
        'HTTP_PROXY','http_proxy','DEEPSEEK_BASE_URL','MULTI','UNFINISHED','AFTER','10','2','FORMAT','COMMENT','LITERAL'];
      const queries=[...keys.map(name=>({name})),...['PORT_LABEL','MIXED','SSH_TTY'].flatMap(name=>
        [[],['user-env','process'],['user-env','project-env']].map(sources=>({name,sources})))];
      const inherited=[...vars];
      if(process.platform==='win32' && process.env.SystemRoot) inherited.push(['SystemRoot',process.env.SystemRoot]);
      cases.push({cwd,home,inherited,queries,...options.layers&&{layers:options.layers}});
    };
    add(undefined,undefined);
    add('PORT_LABEL=project\nPORT_ONLY=project\nPORT_EMPTY=lower\nSSH_TTY=file','PORT_LABEL=home\nPORT_EMPTY=home',
        [['PORT_LABEL','inherited'],['PORT_EMPTY',''],['SSH_CONNECTION','transport']]);
    add('PORT_LABEL="project"\r\nMIXED=first\nmixed=last','PORT_LABEL=home\nMIXED=home');
    add(undefined,'http_proxy=http://home.invalid\nDEEPSEEK_BASE_URL=https://home.invalid');
    add('HTTP_PROXY=http://home.invalid',undefined,[],{same:true});
    add(null,'PORT_LABEL=from-home');
    add('PORT_LABEL=from-project',null);
    for(const name of ['PaTh','XdG_TEST','dsh_example','HTTP_PROXY','deepseek_base_url','SSL_CERT_FILE','NODE_OPTIONS']){
      add('PORT_ONLY=project\n'+name+'=test','PORT_LABEL=home');
    }
    for(const name of ['deepseek_base_url','NODE_EXTRA_CA_CERTS','DSH_HOME']) add('PORT_ONLY=project',name+'=test');
    add('PORT_LABEL=one\r\nexport PORT_ONLY = "two"\nPORT_EMPTY=\nMULTI="a\\nb\nc" after\nLITERAL=\'q#x\'\nFORMAT=`raw#value`\nCOMMENT=value  #tail\n2=two\n10=ten\nBAD LINE\nUNFINISHED="oops\nAFTER=last',undefined);
    add('PORT_LABEL=old\nPORT_LABEL=new\n # comment\nPORT_ONLY=ok',undefined);
    add(undefined,undefined,[],{layers:[
      {source:'user-env',path:'user-file',values:[['PORT_LABEL','user'],['PORT_ONLY','user only']]},
      {source:'process',values:[['PORT_LABEL','old'],['SSH_CONNECTION','old']]},
      {source:'project-env',path:'project-file',values:[['PORT_LABEL','project'],['SSH_TTY','file']]},
      {source:'process',values:[['PORT_EMPTY',''],['mixed','first'],['MIXED','last']]}
    ]});
    const path=join(dir,'reference.mjs');
    writeFileSync(path,reference(rows));
    const expected=cases.map(c=>{
      const result=spawnSync(process.execPath,[path],{encoding:'utf8',env:Object.fromEntries(c.inherited),input:JSON.stringify(c)});
      if(result.error)throw result.error;
      assert.equal(result.status,0,result.stderr);
      return JSON.parse(result.stdout);
    });
    assert.deepEqual(run(cases),expected);
    return cases.length;
  } finally {rmSync(dir,{recursive:true,force:true});}
}
