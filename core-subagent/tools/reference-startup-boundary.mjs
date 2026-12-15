import assert from 'node:assert/strict';
import {dirname} from 'node:path';
import {pathToFileURL} from 'node:url';
import {runInNewContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {startupBoundarySource} from './startup-boundary.mjs';

const error=(message,{name='Error',className=name,stack,cause,errors}={})=>({
  kind:'error', name, class:className, message, stack, cause, errors,
});

export async function bootBoundaryCases(adapted) {
  const cases=[
    {stage:'prepare', root:0, values:[error('early settings')]},
    {stage:'mount',root:0,values:[error('mount',{cause:1}),error('leaf',{stack:'activity stack'})]},
    {stage:'mount',root:0,values:[error('outer',{cause:1}),error('group',{className:'AggregateError',name:'AggregateError',errors:2}),
      {kind:'array',items:[3,4,3]},error('first',{stack:'provider one',cause:5}),{kind:'text',value:'child'},
      error('cause',{cause:3})]},
    {stage:'mount',root:0,values:[error('left',{stack:'never appended',cause:1}),error('right',{cause:0})]},
    {stage:'prepare',root:0,values:[{kind:'text',value:'\ud800 warning'}]},
  ];
  const expected=[];
  for (const row of cases) {
    let disposing=0;
    class Context {
      logger={exporter(){}};
      fiber={dispose:async()=>{disposing++;}};
      async plugin(){}
      provide(){}
    }
    const values=row.values.map(value=>{
      if (value.kind==='text') return value.value;
      if (value.kind==='array') return [];
      if (value.class==='AggregateError') return new AggregateError([],value.message);
      const observed=new Error(value.message);
      observed.name=value.name;
      return observed;
    });
    for (const [i,node] of row.values.entries()) {
      const value=values[i];
      if (node.kind==='array') value.push(...node.items.map(index=>values[index]));
      if (node.kind!=='error') continue;
      Object.defineProperty(value,'stack',{value:node.stack});
      if (node.cause!==undefined) value.cause=values[node.cause];
      if (node.errors!==undefined) value.errors=values[node.errors];
    }
    const failure=values[row.root];
    const env={Context, Error, AggregateError, Set, dirname, pathToFileURL, Loader:class {}, dshHomePath:null,
      dshPath:null, mountRootInclude:async()=>{if(row.stage==='mount') throw failure;}};
    evaluateDeclarations(adapted,{[startupBoundarySource]:['formatActivationError','StartupError','boot']},env);
    const boot=runInNewContext('boot',env);
    try {
      await boot('dsh','/fixture/profile.yml',undefined,()=>{if(row.stage==='prepare') throw failure;});
      assert.fail('expected boot failure');
    } catch (error) {
      assert.equal(error.cause,failure);
      assert.equal(disposing,2);
      expected.push(error.message);
    }
  }
  return {cases,expected};
}

export async function compareBootBoundary(adapted,run) {
  const {cases,expected}=await bootBoundaryCases(adapted);
  assert.deepEqual(run(cases),expected);
  return {cases:cases.length};
}
