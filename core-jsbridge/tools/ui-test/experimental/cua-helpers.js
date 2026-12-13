// Helpers for the cua parity tests: the original panel.client.spec.tsx fixture state, and a recording plugin
// context for mount.ts / register.js parity (services, slot definitions, effect labels, component names).
export const value={system:{platform:'darwin',accessibility:false,screenRecording:true,
  helper:{pid:9,path:'/native/helper'},parent:{pid:8,path:'/host/node'}},allowedApps:[],blockedApps:[],persistentAvailable:true};
export const initial=()=>({windowsProvider:{value:null,busy:false,error:null},
  system:{value:null,busy:true,error:null},applications:{value:null,busy:true,error:null},
  icons:{value:null,busy:true,error:null},busy:true,changing:false,toast:null});
export function observed(v) {
  return {system:{value:v.system,busy:false,error:null},applications:{value:v,busy:false,error:null},
    icons:{value:{},busy:false,error:null},busy:false};
}

/** Records what a client mount registers; `services` are provided to ctx.inject (others never activate). */
export async function recordPlugin(mount,{services=['remote.cuaAccess','remote.pluginInventory','slots','locale']}={}) {
  const events=[];
  const name=component=>(component?.name ?? '').replace(/^\$*|_?Svelte$|\[.*$/g,'');
  const scope=label=>({
    effect(fn,text){events.push(['effect',label,text]);if(fn.constructor?.name==='GeneratorFunction')return async()=>{};const out=fn();return out;},
    on(event,fn){events.push(['on',label,event,typeof fn]);return()=>{};},
    plugin(fn){events.push(['plugin',label]);const owner={remote:{async $mount(c){events.push(['remote.$mount',c?.package]);}}};
      const p=Promise.resolve(fn(owner));p.dispose=async()=>{events.push(['plugin.dispose'])};return p;},
    locale:{register(ns,dicts){events.push(['locale',ns,Object.keys(dicts).sort()]);return()=>{};},getSnapshot:()=>({active:'en'}),
      resolveText:text=>text.en},
    remote:{cuaAccess:{},pluginInventory:{list:async()=>({ok:true,value:{entries:[]}})}},
    slots:{
      inject(slot,fn){events.push(['slots.inject',label,slot]);fn();return()=>{};},
      register(options,component){
        const {inject:face,select,...rest}=options;
        events.push(['slots.register',label,JSON.parse(JSON.stringify(rest)),{inject:typeof face,select:typeof select},name(component)]);
        if(face) events.push(['inject.keys',Object.keys(face()).sort()]);
        return()=>{};
      },
    },
    inject(list,fn){events.push(['inject',label,list]);const active=list.every(s=>services.includes(s));
      if(active) fn(scope('child'));const p=Promise.resolve();p.dispose=async()=>{events.push(['inject.dispose',list])};return p;},
  });
  await mount(scope('root'));
  return events;
}
