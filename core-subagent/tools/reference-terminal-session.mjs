import assert from 'node:assert/strict';
import {EventEmitter} from 'node:events';
import {runInNewContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {units} from './language.mjs';
import {sessionOutputPath} from './terminal-session-output.mjs';
import {terminalOutputPath} from './terminal-output.mjs';

export async function compareTerminalSession(adapted, run) {
  let raw, now;
  const context = {
    Buffer, TextDecoder, Promise, Date: {now: () => now},
    requireHeadless: () => ({Terminal: class {
      onData() { return {dispose() {}}; }
      write(text,done) { raw.push(text); done(); }
      dispose() {}
    }}),
  };
  evaluateDeclarations(adapted,{
    [terminalOutputPath]: ['TerminalSanitizer','normalizeTerminalText','PROMPT_MARKER_PREFIX','CONTROLLED_PROMPT'],
    [sessionOutputPath]: ['utf8Tail','COALESCED_CHUNK_UNITS','BoundedTextBuffer','LocalSendOperation','LocalPtySession'],
  },context);
  const [Session,Send,prompt,marker] = runInNewContext('[LocalPtySession, LocalSendOperation, CONTROLLED_PROMPT, PROMPT_MARKER_PREFIX]',context);
  const markerText='\x1b]'+marker+'0\x07';
  const requests=[{}, {offset:0,count:1}, {offset:1,count:2}, {offset:0,count:3}, {offset:9007199254740991},
    {offset:-1}, {count:0}, {offset:0.5}, {offset:9007199254740992}, {offset:-1,count:0}];
  const traces=[];
  const observe=(ops,scrollBytes=60,lines=4,maxRead=12)=>traces.push({ops,scrollBytes,lines,maxRead,requests});
  const bytes = value=>({bytes:[...value]});
  const text = value=>({text:units(value)});
  const wire = Buffer.from('\ufeff한😀a\r\n'+markerText+prompt+'\n끝');
  for(let split=0;split<=wire.length;split++) {
    observe([bytes(wire.subarray(0,split)),bytes(wire.subarray(split)),'readSend','end']);
  }
  for(const limit of [0,1,2,3,4,7,64]) for(const lines of [1,2,5]) {
    observe([text('old\r\n한😀'), 'readSend', text('\ud800\udc00\ud800'),
      text('\udc00\n끝\n'), 'settle',text('after'),'readSend','settle','end'],limit,lines,7);
  }
  observe([bytes([0xef]),bytes([0xbb]),bytes([0xbf]),bytes([0xef,0xbb,0xbf]),
    bytes([0xc0,0xaf,0xe0,0x80,0x80,0xed,0xa0,0x80,0xf0,0x9f]),bytes([0x28,0xf0]),'end']);
  observe([text(markerText),text(prompt.slice(0,-1)),text(prompt.slice(-1)),text('x'),'reset',
    text(prompt),text(markerText+prompt+'long tail'),text(markerText+prompt),text('\r'),'end'],120,10,100);
  observe([text('one\ntwo\nthree\n'),'settle',text('x'),'readSend','end'],8,3,12);
  observe([text('x'.repeat(6000)+'\n끝\n'),'readSend','end'],18,2,9);
  observe([text(Array(505).fill('a').join('\n')),'end'],5000,700,5000);

  const expected=[];
  for (const trace of traces) {
    raw=[]; now=0;
    const output=new EventEmitter();
    const session=new Session({pid:1,output,done:new Promise(()=>{})},
      {cols:80,rows:24,maxReadBytes:trace.maxRead,scrollbackMaxBytes:trace.scrollBytes,scrollbackLines:trace.lines});
    const send=new Send(trace.maxRead,0,()=>{});
    session.active=send;
    const rows=[];
    for(const op of trace.ops) {
      now++; raw=[];
      let delta=null, settled=null;
      if (typeof op==='object') {
        output.emit('data',op.bytes ? Buffer.from(op.bytes) : String.fromCharCode(...op.text));
      } else if (op==='readSend') { delta=send.readOutput(); }
      else if (op==='reset') { session.resetReadinessEvidence(); }
      else if (op==='settle') {
        if (!send.settled) {
          send.settle('timeout',{kind:'running'},session.scrollback.truncated);
          const result=await send.done;
          settled=[result.viewport,result.truncated];
        }
      } else if (op==='end') { output.emit('end'); }
      const reads=trace.requests.map(request=>{
        try { return session.read(request); } catch (error) { return error.message; }
      });
      rows.push({raw,reads,delta,settled,promptSeen:session.promptSeen,promptTextSeen:session.promptTextSeen,
        tail:session.promptTail,empty:session.scrollback.isEmpty,last:session.lastOutputAt});
    }
    expected.push(JSON.parse(JSON.stringify(rows)));
  }
  const actual=run(traces);
  assert.equal(actual.length,traces.length);
  for(const [index,result] of expected.entries()) assert.deepEqual(actual[index],result,'terminal session trace '+index);
  return {traces:traces.length,events:traces.reduce((n,t)=>n+t.ops.length,0)};
}
