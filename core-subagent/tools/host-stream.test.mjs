import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {hostStreamContract, hostStreamSources, hostStreamTarget} from './host-stream.mjs';
import {openPackaged} from '../app/src/host-stream-iterator.js';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');

test('Host stream rules preserve the pinned local route, readiness, cancellation and allowlist', () => {
  const sources = new Map(hostStreamSources.map(path => [path, read('upstream/adapters/' + path)]));
  assert.equal(hostStreamContract(sources), read(hostStreamTarget));
  function change(i, from, to) {
    const path = hostStreamSources[i];
    assert.ok(sources.get(path).includes(from));
    return hostStreamContract(new Map(sources).set(path, sources.get(path).replace(from, to)));
  }
  assert.match(change(1, "ENDPOINT = '$events'", "ENDPOINT = '$changed'"), /EVENTS: &str = "\$changed"/);
  assert.doesNotMatch(change(3,"event: 'commands/change', mode: 'emit'","event: 'commands/change', mode: 'waterfall'"), /"commands\/change"/);
  assert.doesNotMatch(change(3,"  { event: 'commands/change',","  // { event: 'commands/change',"), /"commands\/change"/);
  assert.match(change(0,'no active Remote method exports this endpoint','no registered method'), /METHOD_UNAVAILABLE: &str = "no registered method"/);
  assert.throws(() => change(0,'signal, registration.lifetime.signal, peer.signal','signal, registration.lifetime.signal'), /lifetime/);
  assert.throws(() => change(7,"const local = connection.rpc.open?.('/api'", "const local = connection.rpc.open?.('/other'"), /connection.rpc.open/);
});

function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return {promise, resolve, reject};
}

test('packaged abort or return closes an opening stream exactly once after its ticket arrives', async () => {
  for (const cancel of ['return', 'abort']) {
    const started = deferred(), ticket = deferred(), calls = [], signal = new AbortController();
    let uplinkClosed = 0;
    const uplink = {[Symbol.asyncIterator]:() => ({return:() => { uplinkClosed++; }})};
    const stream = openPackaged(async (name, body) => {
      calls.push([name, body]);
      if (name === 'host_stream_open') { started.resolve(); return ticket.promise; }
      assert.equal(name, 'host_stream_close');
    }, '$events', {args:{}}, signal.signal, uplink);
    const first = stream.next();
    await started.promise;
    await Promise.resolve();
    assert.equal(uplinkClosed, 1);
    const end = cancel === 'return' ? stream.return() : (signal.abort(Error('retired')), undefined);
    ticket.resolve('server ticket');
    if (cancel === 'abort') await assert.rejects(first, /retired/);
    else assert.deepEqual(await first, {done:true, value:undefined});
    await end;
    assert.deepEqual(calls, [['host_stream_open',{endpoint:'$events',payload:'{"args":{}}'}],
      ['host_stream_close',{streamId:'server ticket'}]]);
    assert.equal(uplinkClosed, 1);
  }
});

test('return interrupts an idle native pull and closes its uplink once', async () => {
  const pending = deferred(), waiting = deferred();
  let close = 0, reads = 0, uplinkClosed = 0;
  const stream = openPackaged(async name => {
    if (name === 'host_stream_open') return 'owner ticket';
    if (name === 'host_stream_close') { close++; pending.resolve(null); return; }
    if (++reads === 1) return '{"type":"baseline"}';
    waiting.resolve(); return pending.promise;
  }, 'workspace/follow', {args:{}}, new AbortController().signal, {
    [Symbol.asyncIterator]:() => ({return:() => { uplinkClosed++; }}),
  });
  assert.deepEqual((await stream.next()).value, {type:'baseline'});
  assert.equal(uplinkClosed, 0);
  const read = stream.next();
  await waiting.promise;
  const end = stream.return('retired');
  assert.equal((await read).done,true);
  assert.deepEqual(await end,{done:true,value:'retired'});
  assert.equal(close,1);
  assert.equal(uplinkClosed,1);
});

test('Gateway retains typed failure vs carrier failure and unused argument fields stay unread', async () => {
  const args = {};
  Object.defineProperty(args, 'invalid', {get() { throw Error('unexpected argument read'); }});
  const remote = {code:'gateway/arguments-invalid',message:'invalid arguments',details:{endpoint:'workspace/follow'}};
  for (const reason of [JSON.stringify(remote), 'offline']) {
    const stream = openPackaged(async (command, {payload}) => {
      assert.equal(command,'host_stream_open');
      assert.equal(payload,'{"args":{"invalid":null}}');
      throw reason;
    }, 'workspace/follow',{args},new AbortController().signal);
    await assert.rejects(stream.next(), error => {
      assert.deepEqual(error.dshRemoteStreamFailure,reason==='offline' ? {kind:'carrier'}
        : {kind:'remote',code:remote.code,details:remote.details});
      return true;
    });
  }
});

