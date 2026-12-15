import assert from 'node:assert/strict';
import {pinnedCommonJs} from './reference-ts.mjs';
import {ringSource} from './job-output-ring.mjs';

export function ringScenarios() {
  const append=(text,cap,options)=>({op:'append',text,cap,options});
  const read=from=>({op:'read',from});
  return [
    [read(0),append('',4),append('abc',8,{channel:'stdout'}),read(2),read(3),
      append('de',8,{channel:'stderr',gapBefore:true}),append('fgh',6),read(0),read(3),read(100)],
    [append('a한😀',6,{channel:'log'}),read(0),read(4),{op:'trim',cap:3},
      read(0),read(8),append('z',3),read(8)],
    [append('\ud800x\udc00',15),read(0),{op:'trim',cap:5},read(0),
      {op:'trim',cap:0},read(0),read(7),append('b',1),read(7)],
    [append('a\ud83d\ude00é',5),read(0),{op:'trim',cap:2},read(5),read(7)],
  ];
}

export function observeRing(OutputRing, scenarios) {
  return scenarios.map(steps=>{
    const ring=new OutputRing();
    return steps.map(step=>{
      let appended=null,read=null;
      switch(step.op){
        case 'append': appended=ring.append(step.text,step.options,step.cap); break;
        case 'trim': ring.trim(step.cap); break;
        case 'read': read=ring.readFrom(step.from); break;
      }
      return {retainedBytes:ring.retainedBytes,total:ring.total,earliest:ring.earliest,appended,read};
    });
  });
}

export function compareJobOutputRing(manifest, run) {
  const reference=pinnedCommonJs(manifest,new Map())(ringSource);
  const scenarios=ringScenarios();
  assert.deepEqual(run(scenarios),observeRing(reference.OutputRing,scenarios));
  return {scenarios:scenarios.length,steps:scenarios.flat().length};
}
