import ts from 'typescript';
import {isDeepStrictEqual} from 'node:util';
import {referenceBytes} from './reference-values.mjs';
import {units} from './language.mjs';

function encode(value) {
  if (typeof value==='string') return units(value);
  if (typeof value==='boolean') return value;
  if (typeof value!=='number') throw Error('Unexpected scalar result');
  const bits=Buffer.alloc(8);
  bits.writeDoubleBE(value);
  return Number.isNaN(value) ? 'nan' : bits.toString('hex');
}

// Import only the closed declarations under comparison. Unrelated original
// service initializers require the complete host and belong to the app tests.
async function referenceModule(row) {
  const source=referenceBytes(row).toString('utf8');
  const tree=ts.createSourceFile(row.path,source,ts.ScriptTarget.Latest,true);
  const names=new Set(row.functions.map(f=>f.name));
  const constants=new Set([...row.constants,...(row.regexConstants ?? [])]), code=[], literals=new Map();
  const strings=new Set(['','a','A','ab','\0','한글','😀','\ud800','\udfff',' A\u00a0','\ufeffa\ufeff','a/b\\c','/','\\','a\na']);
  const numbers=new Set([0,1,-1,0.5,-0.5,2,-2,NaN,Infinity,-Infinity,Number.MIN_VALUE,Number.MAX_VALUE,Number.MAX_SAFE_INTEGER,1e21,1e20,1e-6,1e-7,1000000000000000128,100000000000000100.0]);
  for (const text of row.regexSamples ?? []) strings.add(text);
  for (const text of ["$$", "$&", "$1-$2-$10-$01", "$'","$`","$<name>",'a\u2028b','a\r\nb']) strings.add(text);
  const delimiters=new Set();
  function collect(node){
    if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression) &&
      node.expression.name.text === 'split' && node.arguments.length >= 1) {
      if (ts.isStringLiteralLike(node.arguments[0])) delimiters.add(node.arguments[0].text);
      if (node.arguments.length === 2) {
        for (const limit of [-4_294_967_295, -1.9, 1.9, 4_294_967_295, 4_294_967_296, 4_294_967_297]) {
          numbers.add(limit);
        }
      }
    }
    if(ts.isStringLiteralLike(node) || ts.isTemplateHead(node) || ts.isTemplateMiddle(node) || ts.isTemplateTail(node)) strings.add(node.text);
    if(ts.isNumericLiteral(node)){
      const v=Number(node.text);
      numbers.add(v);numbers.add(v-1);numbers.add(v+1);numbers.add(-v);
    }
    ts.forEachChild(node,collect);
  }
  for(const stmt of tree.statements){
    if(ts.isFunctionDeclaration(stmt) && names.has(stmt.name?.text)){
      code.push(stmt.getText(tree).replace(/^export\s+/,'')); collect(stmt.body);
    }
    if(ts.isVariableStatement(stmt))for(const d of stmt.declarationList.declarations){
      if(!constants.has(d.name.text) && !names.has(d.name.text))continue;
      code.push('const '+d.getText(tree)+';');collect(d.initializer);
    }
  }
  // Exercise actual source separators, element boundaries, missing indices,
  // leading zeroes and number conversions through the original callable.
  for(const separator of delimiters){
    const seeds=[...strings].filter(s=>s.length<=8);
    for(const seed of seeds){
      for(const tail of ['0','1','255','256','0000','', '\ud800']){
        strings.add([seed,'0','0',tail].join(separator));
      }
    }
    for(const sequence of [[],['',''],['x','','y'],['\ud800','\udfff']])strings.add(sequence.join(separator));
  }
  const members=[...names,...constants].map(name=>'['+JSON.stringify(name)+','+name+']');
  code.push('export default ['+members.join(',')+'];');
  const js=ts.transpileModule(code.join('\n'),{compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext}}).outputText;
  const original=new Map((await import('data:text/javascript;base64,'+Buffer.from(js).toString('base64'))).default);
  for (const s of [...strings]) { strings.add('x'+s);strings.add(s+'x');strings.add(s+s);numbers.add(s.length); }
  literals.set('string',[...strings]);literals.set('number',[-0,...numbers]);literals.set('boolean',[false,true]);
  return {original,literals};
}

// Cover each source literal/edge in every argument position, then compare
// rotated and identical inputs. Unlike the equality-only fragment this is a
// behavioral sample, so the report retains the exact number of cases.
function* inputs(params,literals) {
  if(!params.length){yield [];return;}
  const domains=params.map(p=>literals.get(p.type)), seen=new Set();
  const size=Math.max(...domains.map(d=>d.length));
  function* once(args) {
    const signature=JSON.stringify(args.map(encode));
    if(!seen.has(signature)){seen.add(signature);yield args;}
  }
  for(let i=0;i<size;i++){
    yield* once(domains.map(d=>d[i%d.length]));
    yield* once(domains.map((d,j)=>d[(i+j)%d.length]));
  }
  for(let j=0;j<domains.length;j++)for(const value of domains[j]){
    yield* once(domains.map((d,k)=>j===k?value:d[0]));
  }
}

export async function compareScalars(rows, run) {
  let requests=[], expected=[], count=0, bytes=0;
  function flush() {
    if (!requests.length) return;
    const actual=run(requests);
    if (!Array.isArray(actual)||actual.length!==expected.length) throw Error('Scalar Rust probe output count differs');
    for (const [i,value] of expected.entries()) if (!isDeepStrictEqual(value,actual[i]))
      throw Error('Scalar mismatch: '+JSON.stringify({...requests[i],expected:value,actual:actual[i]}));
    count+=requests.length;
    requests=[];
    expected=[];
    bytes=0;
  }
  function compare(request, value) {
    // Bound both sides of the JSON transport while retaining the exact request on failure.
    const size=Buffer.byteLength(JSON.stringify(request))+Buffer.byteLength(JSON.stringify(value))+2;
    if (bytes+size>8*1024*1024) flush();
    requests.push(request);
    expected.push(value);
    bytes+=size;
  }
  for(const row of rows) {
    const {original,literals}=await referenceModule(row);
    for(const c of row.exportedConstants){
      compare({module:row.path,item:c.name,args:[]},encode(original.get(c.name)));
    }
    for(const fn of row.functions)for(const args of inputs(fn.params,literals)){
      compare({module:row.path,item:fn.name,args:args.map(encode)},encode(original.get(fn.name)(...args)));
    }
  }
  flush();
  return {modules:rows.length,functions:rows.reduce((n,r)=>n+r.functions.length,0),cases:count};
}

export function scalarProbeDispatch(rows) {
  const cases=[];
  const reader={number:'number',string:'text',boolean:'flag'};
  for(const row of rows){
    const path='scalar_functions::'+row.module+'::';
    function arm(name,params,result,call){
      const args=params.map((p,i)=>'a'+i);
      let value=call;
      if(result==='number')value='bits('+value+')';
      cases.push('        ('+JSON.stringify(row.path)+', '+JSON.stringify(name)+', ['+args.join(', ')+']) => serde_json::json!('+value+'),');
    }
    for(const c of row.exportedConstants)arm(c.name,[],c.type,path+'C_'+c.name);
    for(const f of row.functions){
      const args=f.params.map((p,i)=>(p.type==='string'?'&':'')+reader[p.type]+'(a'+i+')?');
      arm(f.name,f.params,f.type,path+'f_'+f.name+'('+args.join(', ')+')');
    }
  }
  return ['fn evaluate(case: &Case) -> Result<Value, String> {','    Ok(match (case.module.as_str(), case.item.as_str(), case.args.as_slice()) {',
    ...cases,'        _ => return Err(format!("Unknown scalar or argument count: {} {}",case.module,case.item)),','    })','}',''].join('\n');
}
