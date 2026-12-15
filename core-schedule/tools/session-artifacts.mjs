import ts from 'typescript';
import {numericCaptureCodec} from './numeric-capture-codecs.mjs';

export const rawFilenamePath='packages/session/session-format/src/filename.ts';

const jsonl='packages/session/session-persistence-jsonl/src/format.ts';
const sqlite='packages/session/session-persistence-sqlite/src/paths.ts';

// Both original backends ship these functions. Share their native path operations only
// while their executable bodies match; reject an unfamiliar path expression.
export function sessionArtifacts(sources) {
  const modules=[jsonl,sqlite].map(path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true));
  const printer=ts.createPrinter({removeComments:true});
  const names=['encodeSegment','projectKey','projectDir','sessionDir'];
  const bodies=new Map();
  for(const name of names){
    const functions=modules.map(tree=>tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name));
    if(functions.some(fn=>!fn?.body))throw Error('missing session path function '+name);
    const rendered=functions.map((fn,i)=>printer.printNode(ts.EmitHint.Unspecified,fn.body,modules[i]));
    if(rendered[0]!==rendered[1])throw Error('session backends disagree on '+name);
    bodies.set(name,functions[0].body);
  }
  function expr(node){
    if(ts.isIdentifier(node)&&['root','cwd','id'].includes(node.text))return node.text;
    if(ts.isStringLiteral(node)&&/^[A-Za-z0-9_-]+$/.test(node.text))return JSON.stringify(node.text);
    if(ts.isCallExpression(node) && ts.isIdentifier(node.expression)){
      const args=node.arguments.map(expr);
      if(node.expression.text==='join'&&args.length===2)return args[0]+'.join('+args[1]+')';
      const target={projectKey:'project_key',encodeSegment:'encode_segment',projectDir:'project_dir'}[node.expression.text];
      if(target)return target+'('+args.join(', ')+')?';
    }
    throw Error('unsupported Session path expression');
  }
  const [branch,normal]=bodies.get('projectDir').statements;
  if(bodies.get('projectDir').statements.length!==2 || !ts.isIfStatement(branch) ||
      branch.expression.getText(modules[0])!=='cwd === undefined' || branch.elseStatement ||
      !ts.isReturnStatement(branch.thenStatement) || !ts.isReturnStatement(normal))throw Error('unsupported missing project directory');
  const leaf=bodies.get('sessionDir').statements;
  if(leaf.length!==1||!ts.isReturnStatement(leaf[0]))throw Error('unsupported Session directory');
  const rawCodec=numericCaptureCodec(rawFilenamePath,sources.get(rawFilenamePath),(from,name)=>
    from==='./json.ts'&&name==='sessionFormatVersion'?'crate::session_format_json::numeric_version':undefined);
  if(rawCodec?.length!==2||!rawCodec.some(f=>f.kind==='parse'&&f.name==='parseSessionFormatLogFilename')||
     !rawCodec.some(f=>f.kind==='format'&&f.name==='sessionFormatLogFilename'))throw Error('Unproved Session generation basename codec');
  return ['// Generated from the identical JSONL and SQLite Session path functions.',
    'use std::path::{Path,PathBuf};','pub use crate::session_files::{project_key,segment as encode_segment};',
    'pub fn project_dir(root:&Path,cwd:Option<&[u16]>)->Result<PathBuf,String>{',
    '    Ok(match cwd { None => '+expr(branch.thenStatement.expression)+', Some(cwd) => '+expr(normal.expression)+' })','}',
    'pub fn session_dir(root:&Path,cwd:Option<&[u16]>,id:&[u16])->Result<PathBuf,String>{',
    '    Ok('+expr(leaf[0].expression)+')','}',...rawCodec.map(f=>f.code),''].join('\n');
}
