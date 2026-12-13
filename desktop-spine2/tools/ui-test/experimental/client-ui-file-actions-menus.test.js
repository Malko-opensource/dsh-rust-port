// Port check of ui-file-actions' menus and lifetime beyond the original specs: the original registerFileMenus and apply
// and their ports run the same scenarios against one recording context (menu registrations, resolved items, the save
// and copy feedback, the reveal action, cancellation after unload, provided services and effect labels).
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-file-actions-menus.test.js
import {afterEach,expect,test,vi} from 'vitest';

const original={menus:await import('@dsh-original/packages/client/ui-file-actions/src/client/context-menus.tsx'),
  entry:await import('@dsh-original/packages/client/ui-file-actions/src/client/index.ts')};
const port={menus:await import('../../../app/src/experimental/ui-file-actions/context-menus.js'),
  entry:await import('../../../app/src/experimental/ui-file-actions/register.js')};

afterEach(()=>{ delete document.documentElement.dataset.platform; });

/** A context recording menu registrations, notices, effects and Host calls into `log`. */
function recordingContext(log,{statOk=true,statThrows=false,opened=true}={}) {
  const registrations=[],disposers=[];
  const ctx={
    effect:(body,label)=>{ log.push(['effect',label]); const dispose=body(); disposers.push(dispose); return dispose; },
    contextMenus:{
      register:(menu)=>{ registrations.push(menu); log.push(['register',menu.id,menu.target,menu.order]); return ()=>{ log.push(['unregister',menu.id]); }; },
      notify:(label,success,action)=>{ log.push(['notify',label,success,action===undefined ? undefined : {label:action.label,failureLabel:action.failureLabel}]); if(action) ctx.lastAction=action; },
    },
    remote:{
      workspaceFiles:{
        stat:async(sessionId,path)=>{ log.push(['stat',sessionId,path]); if(statThrows) throw new Error('offline'); return statOk ? {ok:true,value:{absolutePath:'/workspace/'+path}} : {ok:false}; },
        readBytes:async(sessionId,path)=>{ log.push(['readBytes',sessionId,path]); return {ok:true,value:{data:[1,2,3]}}; },
      },
      session:{openWorkspacePath:async(request)=>{ log.push(['openWorkspacePath',request]); return opened ? {ok:true} : {ok:false}; }},
    },
  };
  return {ctx,registrations,dispose:()=>{ for(const dispose of disposers.splice(0)) dispose?.(); }};
}

/** Item fields a menu shows. */
const shown=items=>items.map(({id,label,disabled,icon,separatorBefore,failureLabel})=>({id,label,disabled,icon,separatorBefore,failureLabel}));

/** Resolve both menus for one target and run every item, then the reveal action of a saved file; return the log. */
async function scenario(menus,{canSaveAs,outcome,platform,path,stat={}}) {
  if(platform!==undefined) document.documentElement.dataset.platform=platform;
  const log=[];
  const {ctx,registrations,dispose}=recordingContext(log,stat);
  const actions={canSaveAs,
    save:async(source,mode)=>{ log.push(['save',mode,source.name,source.mediaType,source.url,await source.read?.(new AbortController().signal).then(blob=>blob.type)]); return outcome; },
    copyImage:async(source)=>{ log.push(['copyImage',source.name,source.mediaType]); }};
  menus.registerFileMenus(ctx,actions,key=>'t:'+key);
  const signal=new AbortController().signal;
  for(const menu of registrations) {
    const target=menu.target==='file' ? {sessionId:'s1',path} : {sessionId:'s1',path,url:'blob:image',name:undefined,mediaType:''};
    const items=await menu.resolve(target,signal);
    log.push(['items',menu.id,shown(items)]);
    for(const item of items) {
      ctx.lastAction=undefined;
      await item.run().then(()=>log.push(['ran',item.id]),error=>log.push(['failed',item.id,error.message]));
      if(ctx.lastAction) await ctx.lastAction.run().then(()=>log.push(['revealed']),error=>log.push(['reveal failed',error.message]));
    }
  }
  dispose();
  const saveAfterUnload=(await registrations[1].resolve({sessionId:'s1',path,url:'blob:image'},signal))[1];
  await saveAfterUnload.run().then(()=>log.push(['ran after unload']),error=>log.push(['failed after unload',error.name]));
  return log;
}

const cases=[];
for(const canSaveAs of [true,false]) for(const path of ['docs/report.pdf','images/pic.png','images\\shot.JPG','notes'])
  for(const outcome of [{status:'saved',path:'/saved/out'},{status:'requested'},{status:'cancelled'},{status:'downloaded'}])
    cases.push({canSaveAs,path,outcome,platform:outcome.status==='saved' && path==='images/pic.png' ? 'darwin' : 'win32'});
cases.push({canSaveAs:true,path:'images/pic.png',outcome:{status:'saved',path:'/saved/out'},platform:'darwin',stat:{statOk:false}});
cases.push({canSaveAs:true,path:'images/pic.png',outcome:{status:'saved',path:'/saved/out'},platform:'linux',stat:{statThrows:true,opened:false}});

test.each(cases.map(scenario=>[JSON.stringify(scenario),scenario]))('menus resolve and run as the original: %s',async(_name,parameters)=>{
  const expected=await scenario(original.menus,parameters);
  expect(expected.some(entry=>entry[0]==='items')).toBe(true);
  expect(await scenario(port.menus,parameters)).toEqual(expected);
});

/** Apply one entry against a recording context, unload it, and return what it provided, registered and disposed. */
async function lifetime(entry) {
  const log=[];
  const {ctx,dispose}=recordingContext(log);
  let provided;
  const slots=[];
  Object.assign(ctx,{
    provide:(name,value)=>{ log.push(['provide',name,typeof value.save,typeof value.copyImage,value.canSaveAs]); provided=value; },
    inject:(deps,body)=>{ log.push(['inject',deps]); body(Object.assign(Object.create(ctx),{
      locale:{register:(namespace,dictionaries)=>{ log.push(['locale',namespace,Object.keys(dictionaries)]); return ()=>{}; },bind:()=>key=>key},
      slots:{inject:(name,body)=>{ for(const _ of body()); log.push(['slots',name,slots.map(slot=>slot.key)]); },
        register:(options)=>{ slots.push(options); return ()=>{}; }},
    })); },
  });
  entry.apply(ctx);
  const disposed=vi.spyOn(provided,'dispose');
  dispose();
  log.push(['disposed',disposed.mock.calls.length]);
  return log;
}

test('the entry provides fileActions, registers its icons and menus, and disposes them on unload as the original',async()=>{
  const expected=await lifetime(original.entry);
  expect(expected.at(-1)).toEqual(['disposed',1]);
  expect(await lifetime(port.entry)).toEqual(expected);
});
