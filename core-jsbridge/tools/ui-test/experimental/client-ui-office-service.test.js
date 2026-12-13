// Port check of client-ui-office-frame-forwarding/src/client/service.ts (service.js): each client generates one
// client id and gives it to every lease it opens, and another client has another id, as the original's constructor does.
// The original plugin spec accepts any string there. The connection is replaced by a recorder of the lease opener.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-office-service.test.js
import {expect,test,vi} from 'vitest';

const {leases,recorder}=vi.hoisted(()=>{
  const leases=[];
  return {leases,recorder:()=>({OfficeConnection:class{
    constructor(_frames,_remote,lease){leases.push(lease);}
    dispatch(){} failAll(){} async dispose(){}
  }})};
});
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/connection.ts',recorder);
vi.mock('../../../app/src/experimental/client-ui-office-frame-forwarding/connection.js',recorder);

const clients=async OfficePreviewClient=>{
  const ids=[];
  for(let client=0;client<2;client++) {
    leases.length=0;
    const retain=vi.fn((_documentId,clientId)=>{ids.push([client,clientId]);});
    const ctx={
      remote:{officePreview:{retain,events:()=>{}},$stream:options=>Object.assign({options,dispose:async()=>{}},
        {[Symbol.asyncIterator]:async function*(){}})},
      logger:{warn:vi.fn()},effect:vi.fn(),
    };
    new OfficePreviewClient(ctx,{});
    const [lease]=leases;
    for(const documentId of ['doc-1','doc-2']) lease(documentId,()=>false).options.open(new AbortController().signal);
  }
  return ids;
};

test('one client id per client, the same for each of its leases',async()=>{
  const original=await clients((await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/service.ts')).OfficePreviewClient);
  const port=await clients((await import('../../../app/src/experimental/client-ui-office-frame-forwarding/service.js')).OfficePreviewClient);
  for(const ids of [original,port]) {
    expect(ids).toHaveLength(4);
    expect(ids[0][1]).toEqual(expect.any(String));
    expect(ids[0][1]).toBe(ids[1][1]);
    expect(ids[2][1]).toBe(ids[3][1]);
    expect(ids[0][1]).not.toBe(ids[2][1]);
  }
});
