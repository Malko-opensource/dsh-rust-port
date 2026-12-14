import {afterAll} from 'vitest';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import assert from 'node:assert/strict';
import {root} from '../convert.mjs';
import {originalRead} from '../reference-file-read.mjs';

const api=originalRead(JSON.parse(readFileSync(join(root,'upstream/translated.json'),'utf8')));
const actions=[],expected=[];
const copy=value=>JSON.parse(JSON.stringify(value??null));
function capture(action,value){actions.push(copy(action));expected.push(copy(value));return value;}
afterAll(()=>{
  const actual=JSON.parse(execFileSync('cargo',['run','--locked','--quiet','--manifest-path','runtime/Cargo.toml','--example','file_read'],
    {cwd:root,input:JSON.stringify(actions),encoding:'utf8',maxBuffer:64*1024*1024}));
  assert.equal(actual.length,actions.length);
  for(const [i,want] of expected.entries())assert.deepStrictEqual(actual[i],want,'original read test operation '+i);
},180000);
export const {READ_MAX_BYTES,READ_MAX_LINE_LENGTH}=api.render;
export const CODE_HIGHLIGHT_EXTENSIONS=capture({op:'extensions'},api.language.CODE_HIGHLIGHT_EXTENSIONS);
function languages(path){return capture({op:'language',path},[api.language.languageForPath(path),api.language.readLangHintForPath(path)]);}
export const languageForPath=path=>languages(path)[0];
export const readLangHintForPath=path=>languages(path)[1];
export const langFromPath=readLangHintForPath;
export function readMetaFromMeta(value){return capture({op:'meta',value:value??null},api.render.readMetaFromMeta(value));}
export async function buildWindow(input,request,path){
  const chunks=[];
  async function* recording(){for await(const chunk of input){chunks.push(chunk);yield chunk;}}
  let window;
  try{window=await api.render.buildWindow(recording(),request,path);}
  catch(error){
    if(!(error instanceof api.FsError))throw error;
    capture({op:'window',chunks,request,path},{error:{name:error.name,code:error.code,message:error.message}});throw error;
  }
  capture({op:'window',chunks,request,path},{value:window});return window;
}
