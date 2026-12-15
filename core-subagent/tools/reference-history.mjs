import { runInNewContext } from 'node:vm';
import { evaluateDeclarations } from './reference-declarations.mjs';
import { units } from './language.mjs';

// The original encoder builds storage rows. The original page/controller functions
// derive expected answers independently of the native decoder and window routine.
export function historyReference(manifest) {
  const context = { SessionLogOffset: n => n, SessionSeq: n => n, RemoteError: Error, turnOutlineEntriesSchema: {}, turnOutlineStateSchema: {} };
  evaluateDeclarations([...manifest.adapted,...manifest.stringSets,...manifest.errorModules], {
    'packages/session/session-turn-outline/src/projection.ts':['PROMPT_PREVIEW_LIMIT','RESPONSE_PREVIEW_LIMIT','preview','EMPTY_OUTLINE','turnOutlineProjectionDefinition'],
    'packages/core/session/src/known-event-types.ts':['KNOWN_SESSION_EVENT_TYPES'],
    'packages/core/session/src/surface.ts':['SURFACE_EVENT_TYPES','isSurfaceEvent','isAppendSurfaceEvent'],
    'packages/api/session-controller/src/history.ts':['MESSAGE_TYPES','DEFAULT_MAX_MESSAGES','validateHistoryWindow','paginate','pageRecords','entryFor'],
    'packages/api/session-controller/src/history/controller.ts':['resolveHistoryRequest','history'],
    'packages/session/session-format/src/error.ts':['SessionFormatError'],
    'packages/session/session-format/src/json.ts':['sessionFormatCount'],
    'packages/session/session-format-v1-to-v2/src/codec.ts':['encodeSourceEventRanges','encodeSeqRanges','decodeSeqRanges']
  },context);
  const events = [];
  const add = (type,data,extra={}) => events.push({type,seq:events.length,time:events.length+100,data,...extra});
  const prompt = (text,extra={}) => add('user/message',{id:'msg-'+events.length,role:'user',
    source:{kind:'user'},content:[{type:'text',text}]},{surfaceOp:'append',...extra});
  add('turn/start',{turn:1});
  add('extension/detail',{opaque:'\ud800'}, {ignorable:true});
  prompt('한글'); prompt('Old'); prompt('Grouped',{sourceEventSeqs:[0,1,2]});
  prompt('Model copy',{surfaceOp:{op:'replace',startSeq:3,endSeq:4},sourceEventSeqs:[3,4]});
  add('turn/end',{turn:1});
  add('turn/start',{turn:2}); prompt('Newest');
  const answer = (turn, content) => add('assistant/message',{turn,step:1,stream:[],message:{
    id:'a-'+events.length,role:'assistant',source:{kind:'model',provider:'fixture',model:'fixture'},content
  }},{surfaceOp:'append'});
  answer(2,[{type:'text',text:'first draft'}]);
  add('turn/start',{turn:2}); // Retried boundary keeps the standing turn and its draft.
  answer(2,[{type:'text',text:'한'.repeat(118)+'🙂'},{type:'text',text:'after budget'}]);
  answer(2,[{type:'text',text:'  '}]);
  add('turn/end',{turn:2});
  add('turn/start',{turn:3});
  prompt(' ');
  prompt(' '.repeat(1000)+'unread');
  add('turn/start',{turn:4});
  prompt('가'.repeat(48)+'🙂');
  answer(4,[{type:'text',text:'unfinished draft'}]);
  const projection = runInNewContext('turnOutlineProjectionDefinition',context);
  const outline = JSON.parse(JSON.stringify(projection.wire.view(events.reduce(projection.apply,projection.init()))));
  const observation = {events,cursor:events.length-1};
  const windows = [{},{maxMessages:1},{maxMessages:2},{beforeSeq:5,maxMessages:1},{throughSeq:-1},
    {beforeSeq:0},{throughSeq:5},{throughSeq:events.length},{maxMessages:0},{beforeSeq:-1},
    {maxMessages:5,turnWindow:{minMessages:1,minTurns:1}},{maxMessages:3,turnWindow:{minMessages:4,minTurns:1}},
    {maxMessages:null}];
  const expected = windows.map(w => {
    try {return context.history(observation,context.resolveHistoryRequest(w));}
    catch {return null;}
  });
  // JSON transport removes realm-specific prototypes, keeping literal surrogate and event data.
  const plain = JSON.parse(JSON.stringify(expected));
  const vocabulary = Array.from(runInNewContext('KNOWN_SESSION_EVENT_TYPES',context),units);
  // A later committed turn exposes the first physical error on both storage encodings.
  const inputs=['null','[]','[2,0]','[[0,2]]','[[1,1],2]','[1,1]','[[1,1],0]',
    '[[0,1],1]','[3,[-1,0]]','[0,0,0,0,[1,1]]','[[1,3]]','[[2,0]]','[[1]]',
    '[[0,1,2]]','[[-0,1]]','[[0,1e400]]','[3,2]','[1.5]','["1"]','[9007199254740992]'];
  const rawEvent=(seq,extra='')=>'{"type":"extension/range-fixture","ignorable":true,"data":{},"time":0,"seq":'+seq+extra+'}';
  const rangeRows=inputs.map(raw=>[rawEvent(0),rawEvent(1),rawEvent(2),rawEvent(3,',"sourceEventSeqs":'+raw),
    '{"type":"turn/end","seq":4,"time":1,"data":{"turn":1}}']);
  const ranges=inputs.map(raw=>{
    try{return {values:Array.from(context.decodeSeqRanges(JSON.parse(raw),3))};}
    catch(error){if(error.name!=='SessionFormatError')throw error;return {error:error.message};}
  });
  return {inputs:{rows:events.map(e=>context.encodeSourceEventRanges(e)),windows,rangeRows},
    expected:{plain,zstd:plain,outline,zstdOutline:outline,vocabulary,ranges,zstdRanges:ranges}};
}
