import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import ts from 'typescript';
import {desktopWelcomeRuntimeSources as paths} from './desktop-welcome-runtime.mjs';

// Only test adapters assemble these pinned methods. No application module
// imports generated source or installs an executable renderer bridge.
export function welcomeOracleModule(){
  const blobs=[
    [0,'c693f385d684aa5b2ea671c5cc3d99209b78dcc0'],[1,'1c8fd919d05f5372e0b4f8089a81024dfdbd54cf'],
    [2,'7150655c484f471b426d895aee2c848a77db401b'],[3,'c767adea73ca15db08b6e57d6bf0d673d2e86f57'],
    [4,'de2c71663e7b9198d0272f483ac1b83675dce4f2'],[6,'de9d559ce1ba3ba1f3a87dea6dfa86fc07c9a324'],
    [7,'7a3a46058a0b6441ce7a177c063b473326e80d5f'],
  ];
  const [api,desktop,accountClient,local,grammar,account,protocol]=blobs.map(([i,blob])=>{
    const bytes=readFileSync(new URL('../upstream/adapters/'+paths[i],import.meta.url));
    assert.equal(createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'),blob,paths[i]);
    return ts.createSourceFile(paths[i],bytes.toString(),ts.ScriptTarget.Latest,true);
  });
  const name=(ast,key)=>{
    const found=ast.statements.find(s=>s.name?.text===key||s.declarationList?.declarations[0].name.text===key);
    assert.ok(found,key);return found;
  };
  const keep=(ast,...keys)=>keys.map(k=>name(ast,k).getText(ast)).join('\n');
  const methods=(ast,owner,...keys)=>keys.map(k=>{
    const method=name(ast,owner).members.find(m=>m.name?.getText(ast)===k);
    assert.ok(method,k);return method.getText(ast).replace(/^@Remote\s+/, '');
  }).join('\n');
  const code=[
    "import {randomUUID} from 'node:crypto';",
    'import {Document,isMap,isScalar,parseDocument} from '+JSON.stringify(import.meta.resolve('yaml'))+';',
    'import {z} from '+JSON.stringify(import.meta.resolve('zod'))+';',
    'const brandString = v=>v, launchEnvironmentOf=ctx=>ctx.launch, Service={init:Symbol()}; export {Service};',
    keep(grammar,'REF_PATTERN','KEY_SEGMENT_PATTERN','credentialRef','credentialKey','parseCredentialKey'),
    keep(local,'DOCUMENT_VERSION','describeYamlError','parseCredentialsDocument','renderFlatLayoutMigration',
      'parseRefs','parseRecords','asSection','parseRecord','assertFields','parseRecordEnv','assertJsonValue',
      'mutableDocument','renderRef','renderRecord','deleteSectionEntry','maskCredential'),
    'export {renderRef,renderRecord};',
    'export class Credentials{',methods(local,'LocalCredentialProvider','inherited','dotenvFallback','describe','readRecord'),'}',
    keep(protocol,'PlatformAuthError','platformOrigin'),
    keep(account,'KEY','grant'),
    'export class Account{',methods(account,'DeepSeekAccount','[Service.init]','getState'),'}',
    keep(accountClient,'accountView','validateBrowserDestination','desktopAccountBackend'),
    keep(desktop,'record','connectDesktopWelcome'),keep(api,'needsWelcome'),
  ].join('\n');
  const {outputText,diagnostics}=ts.transpileModule(code,{reportDiagnostics:true,compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}});
  assert.equal(diagnostics.length,0);
  return outputText;
}

