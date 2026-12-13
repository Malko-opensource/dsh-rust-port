import ts from 'typescript';
import {renderFamily} from '../../../tools/tsx-projections-render-family.mjs';
import {namedFunction,popupTree,raw} from '../../../tools/popup-hooks.mjs';

const directory='packages/client/ui-trajectory/src/client/';
export const timingSource=directory+'TrajectoryTable.tsx';
export function trajectoryTimingFiles(source) {
  const family=renderFamily(timingSource,source,{entry:'RequestTiming',owners:new Map([
    ['react',new Set(['useState'])],['./TrajectoryTable.module.css',new Set(['default'])],['./trajectory-record.ts',new Set(['formatElapsedSeconds'])]]),
    tags:new Set(['dl','dt','dd','div','button']),attributes:new Set(['type','className','title','onClick','metrics','record','preview','timestamp','t']),
    methods:new Set(['round','max','isFinite','toFixed','padStart','getHours','getMinutes','getSeconds','getMilliseconds','getFullYear',
      'getMonth','getDate','getSelection','getRangeAt','intersectsNode']),constructors:new Set(['Date']),
    globals:new Map([['undefined',null],['String',null],['Date',null],['Math',['round','max']],['Number',['isFinite']],['window',['getSelection']]]),
    values:new Map([[directory+'trajectory-record.ts','app/src/client-modules/'+directory+'trajectory-record.js']])});
  const tree=popupTree(timingSource,source),table=namedFunction(tree,'TrajectoryTable');
  const bindings=new Map(table.body.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]).map(d=>[raw(d.name),d.initializer]));
  const filters=bindings.get('selectedRequestRecordTemplates'),assistant=bindings.get('selectedRequestAssistant'),anchor=bindings.get('selectedRequestAnchor');
  if(!filters||!ts.isCallExpression(filters)||raw(filters.expression)!=='useMemo'||filters.arguments.length!==2||
      raw(filters.arguments[1])!=='[allRecords, selectedRequestInfo]'||!ts.isArrowFunction(filters.arguments[0])||filters.arguments[0].parameters.length||
      !assistant||!anchor||!bindings.get('selectedRequestRecords')||raw(bindings.get('selectedRequestRecords'))!=='selectedRequestRecordTemplates.map(currentRecord)')
    throw Error('Unproven request timing record selection');
  const filter=raw(filters.arguments[0].body);
  const compact=n=>n.replace(/\s+/gu,'');
  if(compact(filter)!=='selectedRequestInfo===undefined?[]:allRecords.filter(record=>record.turn===selectedRequestInfo.turn&&record.group===selectedRequestInfo.group)'||
      compact(raw(assistant))!=="selectedRequestRecords.find(record=>record.cell.kind==='message'&&record.cell.requestOnly!==true)"||
      compact(raw(anchor))!=='selectedRequestAssistant??selectedRequestRecords[0]')throw Error('Unproven request timing record fields');
  const sites=[];
  function visit(n){
    if(ts.isJsxSelfClosingElement(n)&&raw(n.tagName)==='RequestTiming')sites.push(n.attributes.properties.map(raw).join(' '));
    ts.forEachChild(n,visit);
  }
  visit(table);
  const args='assistant={selectedRequestAssistant} anchor={selectedRequestAnchor} request={selectedRequestInfo}';
  if(sites.length!==2||!sites.includes(args+' preview t={t}')||!sites.includes(args+' t={t}'))
    throw Error('Unproven request timing caller');
  // All records passed here contain their current cells, including live partial
  // cells. The original memo maps stable row templates back to these same cells.
  const returns='\nexport function requestTimingSelection(allRecords,selectedRequestInfo) {\n'+
    '  const selectedRequestRecords = '+filter+';\n  const selectedRequestAssistant = '+raw(assistant)+';\n'+
    '  const selectedRequestAnchor = '+raw(anchor)+';\n  return {assistant:selectedRequestAssistant,anchor:selectedRequestAnchor};\n}\n';
  return new Map([['app/src/markdown/generated/RequestTiming.js',family.code+returns]]);
}
