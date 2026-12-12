import {readFileSync,readdirSync} from 'node:fs';
import {resolve,join} from 'node:path';
import {describe,expect,it} from 'vitest';
import {root} from '../convert.mjs';
import {convertExcel as original} from '../../upstream/adapters/packages/client/ui-sidebar-documentpreview/src/client/excel/convert.ts';
import {convertExcel as converted} from '../../app/src/documents/excel/convert.js';
import {EXCEL_DEFAULTS} from '../../app/src/documents/preview-defaults.js';

const windows=describe.runIf(process.platform==='win32');
const fixtures=resolve(root,'upstream/adapters/packages/client/ui-sidebar-documentpreview/tests/fixtures');
const legacy=resolve(root,'upstream/adapters/apps/web/tests/fixtures/office/preview.xls');

windows('complete workbook data matches the pinned source parser',()=>{
  const cases=[['xls','preview.xls',legacy]];
  for(const folder of ['excel-opc','excel-xml']){
    for(const name of readdirSync(join(fixtures,folder)).filter(n=>n.endsWith('.xlsx')).sort())
      cases.push(['xlsx',folder+'/'+name,join(fixtures,folder,name)]);
  }
  it.each(cases)('compares %s fixture %s',async(format,_name,file)=>{
    const bytes=Uint8Array.from(readFileSync(file));
    const reference=await original(bytes.slice(),format,EXCEL_DEFAULTS);
    expect(reference.sheets.length).toBeGreaterThan(0);
    expect(await converted(bytes.slice(),format,EXCEL_DEFAULTS)).toEqual(reference);
  });
  it.each([['csv','001,"é,中",=1+2\r\n0,""'],['tsv','가\t007\t=2+2']])('compares literal %s cells',async(format,document)=>{
    const bytes=new TextEncoder().encode(document);
    const reference=await original(bytes,format,EXCEL_DEFAULTS);
    expect(await converted(bytes,format,EXCEL_DEFAULTS)).toEqual(reference);
  });
  it.each([['csv',[0xff,0xff]],['xlsx',[1,2,3,4]],['xls',[0,0,0,0]]])('matches %s rejection codes',async(format,input)=>{
    const bytes=Uint8Array.from(input);
    const [left,right]=await Promise.allSettled([original(bytes,format,EXCEL_DEFAULTS),converted(bytes,format,EXCEL_DEFAULTS)]);
    expect(left.status).toBe('rejected');
    expect(right.status).toBe('rejected');
    expect(left.reason.code).toBeTypeOf('string');
    expect(right.reason.code).toBe(left.reason.code);
  });
});
