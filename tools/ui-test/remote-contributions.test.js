import {describe, expect, it} from 'vitest';
import * as source from '../../upstream/adapters/packages/api/remotes/src/client/index.ts';
import * as port from '../../app/src/gateway/remotes/index.js';

async function exercise(assembly, failAt) {
  const mounted=[], released=[];
  const refusal=new Error('registration refused');
  const remote={
    async $mount(info) {
      if(mounted.length===failAt) throw refusal;
      mounted.push(info);
      return async ()=>{released.push(info.package)};
    },
  };
  let failure;
  try { const dispose=await assembly.apply({remote}); await dispose(); }
  catch(error) { if(error!==refusal) throw error; failure=error.message; }
  return {mounted,released,failure};
}

function describeContribution(info) {
  return {
    name:info.package,
    endpoints:info.descriptors.map(descriptor=>({
      id:descriptor.id,service:descriptor.service,mode:descriptor.mode??'unary',receiver:descriptor.invocation.kind,
      implementation:descriptor.implementation,sourceLocation:descriptor.sourceLocation,
      inputs:descriptor.parameters.map(parameter=>[parameter.wire,parameter.source,parameter.acceptsUndefined]),
      result:descriptor.result.typeSymbol,
      inputSchema:info.methods[descriptor.namespace+'/'+descriptor.method]?.input().jsonSchema,
    })),
  };
}

describe('source-generated business Remote assembly',()=>{
  it('preserves source mount order, public descriptors, Zod validation and cleanup',async ()=>{
    const reference=await exercise(source);
    const actual=await exercise(port);
    expect(port.inject).toEqual(source.inject);
    expect(actual.mounted.map(describeContribution)).toEqual(reference.mounted.map(describeContribution));
    expect(actual.released).toEqual(reference.released);
    expect(actual.released).toEqual(actual.mounted.map(info=>info.package).reverse());
    expect(actual.mounted).toHaveLength(34);
    const descriptors=actual.mounted.flatMap(info=>info.descriptors);
    expect(new Set(descriptors.map(item=>item.namespace+'/'+item.method)).size).toBe(167);
    expect(descriptors.filter(item=>item.mode==='stream')).toHaveLength(20);
    const getInput=run=>run.mounted.find(info=>info.methods['credentials/describe']).methods['credentials/describe'].input({strict:true}).create();
    const original=getInput(reference), converted=getInput(actual);
    for(const [value,valid] of [[{refs:['one']},true],[{},false],[{refs:[1]},false],[{refs:[],extra:1},false]]) {
      expect(converted.safeParse(value).success).toBe(original.safeParse(value).success);
      expect(converted.safeParse(value).success).toBe(valid);
    }
  });
  it.each([0,16,33])('unwinds the previously mounted owners when mount %i fails',async failAt=>{
    const reference=await exercise(source,failAt);
    const actual=await exercise(port,failAt);
    expect(actual.failure).toBe(reference.failure);
    expect(actual.failure).toBe('registration refused');
    expect(actual.released).toHaveLength(failAt);
    expect(actual.released).toEqual(reference.released);
    expect(actual.released).toEqual(actual.mounted.map(info=>info.package).reverse());
  });
});
