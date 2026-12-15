import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {units} from './language.mjs';

export function compareTerminalOutput(adapted, run) {
  const context = {Buffer};
  evaluateDeclarations(adapted,{'packages/terminal/terminal-bash/src/sanitize.ts':
    ['TerminalSanitizer','normalizeTerminalText','PROMPT_MARKER_PREFIX']},context);
  const Original = runInNewContext('TerminalSanitizer',context);
  const inputs=[], expected=[];
  function trace(limit, chunks) {
    const sanitizer=new Original(limit);
    const ops=chunks.map(text=>text===null?null:units(text));
    const output=chunks.map(text=>text===null?sanitizer.flush():sanitizer.push(text));
    inputs.push({limit,ops});
    expected.push(JSON.parse(JSON.stringify(output)));
  }
  const streams=[
    'a\r\nb\rc\x07끝\r', 'x\x1b[31mred\x1b[0m\r\n', 'a\x1b7b\x1b',
    'p\x1b]133;D;0\x07one\r\n\x1b]133;D;1\x1b\\two\r',
    'x\x1b]title\x1b\\a\x07b', '\x1b]title\x07a\x1b\\b', '🙂\ud800\udc00\ud800',
    '\x1b]0;가😀😀\x1bx\x1b\\visible', '\x1b[123456789mvisible',
  ];
  for(const stream of streams) for(const limit of [0,8,64]) {
    for(let split=0;split<=stream.length;split++)
      trace(limit,[stream.slice(0,split),stream.slice(split),null,null,'again',null]);
    trace(limit,[...units(stream).map(unit=>String.fromCharCode(unit)),null]);
  }
  trace(8,['\x1b]0;xxxxxxxxxxxx','\x1b','','\\tail','\x07after',null]);
  trace(2,['\x1b]','가','\x1b','\\x','\x1b]133;D;0\x07','\udfff',null]);
  const actual=run(inputs);
  assert.equal(actual.length,expected.length);
  for(const [index,values] of expected.entries())
    assert.deepEqual(actual[index],values,'terminal output differs for '+JSON.stringify(inputs[index]));
  return {streams:inputs.length,operations:inputs.reduce((sum,item)=>sum+item.ops.length,0)};
}
