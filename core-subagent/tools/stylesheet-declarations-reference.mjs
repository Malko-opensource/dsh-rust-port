import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {resolve,dirname,relative,sep} from 'node:path';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {styleConfigInput,stylesheetDeclarations} from './stylesheet-declarations.mjs';

function probe(root,ambient,imports,unchecked){
  const path=resolve(root,'app','__style_type_probe__.ts');
  const lines=['declare const key: string;'];
  for(const [i,asset] of imports.entries()){
    const spec=asset.file?'./'+relative(dirname(path),resolve(root,asset.file)).split(sep).join('/'):asset.spec;
    lines.push('import binding'+i+' from '+JSON.stringify(spec)+';');
    lines.push('export const result'+i+' = binding'+i+(asset.indexed?'[key]':'')+';');
  }
  const options={module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,
    target:ts.ScriptTarget.ES2024,noEmit:true,types:[],strict:true,skipLibCheck:false,noUncheckedIndexedAccess:unchecked,lib:['lib.es2024.d.ts']};
  const host=ts.createCompilerHost(options);
  const original=host.getSourceFile;
  host.getSourceFile=(file,...args)=>resolve(file)===path?ts.createSourceFile(file,lines.join('\n'),ts.ScriptTarget.Latest,true):original(file,...args);
  const program=ts.createProgram([path,...ambient.map(p=>resolve(root,p))],options,host);
  const diagnostics=ts.getPreEmitDiagnostics(program).filter(d=>d.category===ts.DiagnosticCategory.Error);
  if(diagnostics.length)throw Error(ts.flattenDiagnosticMessageText(diagnostics[0].messageText,'\n'));
  const checker=program.getTypeChecker(), tree=program.getSourceFile(path);
  const entries=[];
  for(let i=0;i<imports.length;i++){
    const at=tree.statements[1+i*2],decl=tree.statements[2+i*2].declarationList.declarations[0];
    const type=checker.getTypeAtLocation(at.importClause.name),symbol=checker.getSymbolAtLocation(at.importClause.name);
    const owner=checker.getAliasedSymbol(symbol).declarations?.[0]?.getSourceFile().fileName;
    entries.push({owner,shape:checker.typeToString(type),read:checker.typeToString(checker.getTypeAtLocation(decl.name)),
      readonly:checker.getIndexInfoOfType(type,ts.IndexKind.String)?.isReadonly??null});
  }
  return entries;
}

// Compare TypeScript's actual import results in the original package ambient
// scope with its results when consuming the product's concrete CSS declarations.
export function checkStylesheetBindings(root,owners,options){
  const originals=new Map(),groups=new Map(),counts={projects:owners.length,moduleImports:0};
  for(const row of owners){
    const unchecked=options[row.config];
    assert.equal(typeof unchecked,'boolean');
    const key=row.gitBlob+'#'+unchecked;
    if(!originals.has(key)){
      const inputs=row.rules.map(r=>({spec:'./__probe'+r.pattern.slice(1),indexed:r.pattern==='*.module.css'}));
      const observed=probe(root,[row.target],inputs,unchecked);
      originals.set(key,Object.fromEntries(row.rules.map((r,i)=>[r.shape,observed[i]])));
      for(const [i,r] of row.rules.entries()){
        const value=observed[i];
        if(r.shape==='ambient')assert.equal(value.shape,'any');
        else {
          assert.equal(resolve(value.owner),resolve(root,row.target));
          if(r.shape==='text')assert.equal(value.shape,'string');
          else {
            assert.equal(value.read,unchecked?'string | undefined':'string');
            assert.equal(value.readonly,r.shape==='readonly-classes');
          }
        }
      }
    }
    for(const a of row.assets.filter(a=>a.declaration)){
      if(!groups.has(unchecked))groups.set(unchecked,[]);
      groups.get(unchecked).push({asset:a,expected:originals.get(key)[a.shape]});
    }
  }
  for(const [unchecked,items] of groups){
    const actual=probe(root,[],items.map(({asset})=>({file:asset.target,indexed:true})),unchecked);
    items.forEach(({asset,expected},i)=>{
      assert.equal(resolve(actual[i].owner),resolve(root,asset.declaration));
      for(const key of ['shape','read','readonly'])assert.equal(actual[i][key],expected[key],asset.target+' '+key);
    });
    counts.moduleImports+=actual.length;
  }
  return counts;
}
export function verifyStylesheetDeclarations(root,manifest,tracked){
  const sources=new Map(),configs=new Map();
  for(const input of manifest.styleDeclarationInputs){
    assert.equal(input.gitBlob,tracked.get(input.path)?.blob);
    (styleConfigInput(input.path)?configs:sources).set(input.path,referenceBytes(input));
  }
  const styles=new Map(manifest.styles.filter(s=>s.path.endsWith('.css')).map(s=>[s.path,s.target]));
  const result=stylesheetDeclarations({sources,configs,styles,tracked});
  assert.deepEqual(result.owners,manifest.stylesheetDeclarations);
  assert.deepEqual(result.unchecked,manifest.stylesheetSourceOptions);
  for(const [path,code] of result.files)assert(readFileSync(resolve(root,path)).equals(Buffer.from(code)),'Stylesheet declaration differs: '+path);
  return checkStylesheetBindings(root,result.owners,result.unchecked);
}
