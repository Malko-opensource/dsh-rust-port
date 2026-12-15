import {createContext,runInContext} from 'node:vm';
import {spawnSync} from 'node:child_process';
import * as fs from 'node:fs';
import {join,relative} from 'node:path';
import {tmpdir} from 'node:os';
import {isDeepStrictEqual as equal} from 'node:util';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {pathsModule,projectModule} from './desktop-profile-ownership.mjs';
import {desktopWindowContract,instancePath,primaryPath,platformPath} from './desktop-window.mjs';
import {referenceBytes} from './reference-values.mjs';

export function compareDesktopOwnership(adapted,run){
  const ctx=createContext({...fs,join,process,Error});
  evaluateDeclarations(adapted,{[pathsModule]:['resolveDesktopPaths'],[projectModule]:['DesktopProjectManager']},ctx);
  const Manager=runInContext('DesktopProjectManager',ctx);
  const root=fs.mkdtempSync(join(tmpdir(),'desktop-ownership-'));
  const dead=spawnSync(process.execPath,['-e',''],{windowsHide:true});
  if(dead.status!==0||!dead.pid)throw Error('Could not obtain a terminated child PID');
  const kinds=['clean','operation fails','active owner','plus and trailing text','terminated','terminated prefix','zero','negative','empty','unsafe integer','directory','junction'];
  const cases=[],wants=[],after=[];
  function prepare(home,kind){
    const paths=ctx.resolveDesktopPaths(home);
    fs.mkdirSync(paths.profile,{recursive:true});
    const values={'active owner':String(process.pid)+'\n','plus and trailing text':'\ufeff +'+process.pid+'suffix','terminated':String(dead.pid)+'\n',
      'terminated prefix':dead.pid+' notes','zero':'0','negative':'-1','empty':'','unsafe integer':'9007199254740992'};
    if(kind in values)fs.writeFileSync(paths.lock,values[kind]);
    if(kind==='directory')fs.mkdirSync(paths.lock);
    if(kind==='junction'){
      const held=join(home,'keep');fs.mkdirSync(held);fs.writeFileSync(join(held,'sentinel'),'preserved');fs.symlinkSync(held,paths.lock,'junction');
    }
    return paths;
  }
  function leftover(paths,home){
    let info;try{info=fs.lstatSync(paths.lock);}catch(e){if(e.code==='ENOENT')return null;throw e;}
    if(info.isSymbolicLink())return ['junction',fs.readFileSync(join(home,'keep','sentinel'),'utf8')];
    if(info.isDirectory())return ['directory'];
    return ['file',fs.readFileSync(paths.lock,'utf8')];
  }
  return (async()=>{
    try{
      for(const [i,kind] of kinds.entries()){
        const orig=join(root,'orig',String(i)),port=join(root,'port',String(i));
        const paths=prepare(orig,kind),native=prepare(port,kind);
        const manager=new Manager(paths,{});const fail=kind==='operation fails';
        const want={profile:relative(orig,paths.profile),lock:relative(orig,paths.lock),ran:false,ownPid:false,nested:null,error:null};
        try{
          await manager.withLock(async()=>{
            want.ran=true;
            want.ownPid=fs.readFileSync(paths.lock,'utf8')===String(process.pid)+'\n';
            try{await manager.withLock(()=>{});}catch(e){want.nested=e.message;}
            if(fail)throw Error('operation refused');
          });
        }catch(e){want.error=e.message;}
        wants.push(want);cases.push({home:port,fail});after.push([native,port,leftover(paths,orig)]);
      }
      const result=run(cases);
      for(const [i,want] of wants.entries())if(!equal(want,result[i])||!equal(after[i][2],leftover(after[i][0],after[i][1])))
        throw Error('Desktop profile ownership differs: '+JSON.stringify({name:kinds[i],want,result:result[i]}));
      return kinds;
    }finally{fs.rmSync(root,{force:true,recursive:true});}
  })();
}
export function desktopWindowSpec(adapted){
  const paths=[primaryPath,instancePath,platformPath];
  const sources=new Map(paths.map(p=>[p,referenceBytes(adapted.find(s=>s.path===p))]));
  const {sizes}=desktopWindowContract(sources);
  const ctx=createContext({});
  evaluateDeclarations(adapted,{[instancePath]:['claimDesktopSingleInstance']},ctx);
  for(const owned of [true,false]){
    const calls=[];let focus;
    const app={requestSingleInstanceLock:()=>{calls.push('claim');return owned;},quit:()=>calls.push('quit'),
      on:(event,cb)=>{calls.push(event);focus=cb;}};
    const result=ctx.claimDesktopSingleInstance(app,()=>calls.push('focus'));
    focus?.();
    if(owned!==result||!equal(calls,owned?['claim','second-instance','focus']:['claim','quit']))throw Error('Unexpected source instance lifecycle');
  }
  return sizes;
}
export function compareDesktopDocument(adapted){
  const mark=fs.readFileSync(new URL('../desktop/src/primary_platform.js',import.meta.url),'utf8'),
    fullscreen=fs.readFileSync(new URL('../desktop/src/primary_fullscreen.js',import.meta.url),'utf8');
  function sample(platform,initial,original){
    const events=[];let load;let send;
    const doc={documentElement:initial?{dataset:{}}:null};
    const win={addEventListener:(event,fn)=>{if(event==='DOMContentLoaded')load=fn;}};
    win.top=win;
    const ctx=createContext({window:win,document:doc,process:{platform},DESKTOP_IPC:{windowFullscreen:'fullscreen'},
      ipcRenderer:{on:(_name,fn)=>{send=fn;}}});
    if(original){
      evaluateDeclarations(adapted,{[platformPath]:['markDocumentPlatform','syncWindowFullscreen']},ctx);
      ctx.markDocumentPlatform();ctx.syncWindowFullscreen();
    }else{
      runInContext(mark,ctx)(platform);
      if(platform==='win32'||platform==='darwin'){const callback=runInContext(fullscreen,ctx);send=(_event,flag)=>callback(flag);}
    }
    const snapshot=()=>events.push(doc.documentElement?{...doc.documentElement.dataset}:null);
    snapshot();send?.({},true);snapshot();
    if(!initial)doc.documentElement={dataset:{}};load?.();snapshot();
    for(const flag of [false,true,true,false,false]){send?.({},flag);snapshot();}
    return events;
  }
  let count=0;
  for(const platform of ['win32','darwin','linux'])for(const existing of [true,false]){
    if(!equal(sample(platform,existing,true),sample(platform,existing,false)))throw Error('Document platform or fullscreen marker differs: '+platform);
    count++;
  }
  return count;
}
