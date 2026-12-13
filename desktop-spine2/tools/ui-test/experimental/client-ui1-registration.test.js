// Port checks of the UI1 plugin entries' registration metadata, which the original specs check only in part (surviving
// order mutants): each original entry and its port run `apply` against one recording context that grants every access,
// serves every config form, runs every injection and effect at once, and records slot, context-menu and command
// registrations (slot, id, key, order, locale; menu id, target, order; command id, regions, modals, defaults).
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui1-registration.test.js
import {afterEach,expect,test,vi} from 'vitest';

const entries={
  'ui-shortcuts':['@dsh-original/packages/client/ui-shortcuts/src/client/index.ts','../../../app/src/experimental/ui-shortcuts/register.js'],
  'ui-open-in-app':['@dsh-original/packages/client/ui-open-in-app/src/client/index.ts','../../../app/src/experimental/ui-open-in-app/register.js'],
  'ui-settings-session-log':['@dsh-original/packages/client/ui-settings-session-log/src/client/index.ts','../../../app/src/experimental/ui-settings-session-log/register.js'],
  'ui-file-actions':['@dsh-original/packages/client/ui-file-actions/src/client/index.ts','../../../app/src/experimental/ui-file-actions/register.js'],
  'ui-brand-official':['@dsh-original/packages/client/ui-brand-official/src/client/index.ts','../../../app/src/experimental/ui-brand-official/register.js'],
};

afterEach(()=>{ vi.unstubAllEnvs(); });

/** Run one entry's `apply` against a recording context; return what it registered, in order. */
async function registrations(entry) {
  const recorded=[];
  const inert=()=>new Proxy(function(){},{
    get:(_,key)=>key==='then' || typeof key==='symbol' ? undefined : inert(),
    apply:()=>inert(),construct:()=>inert(),
  });
  const run=(body)=>{ const result=body(); if(result && typeof result[Symbol.iterator]==='function' && typeof result!=='string') for(const _ of result); return ()=>{}; };
  const services={
    slots:{inject:(_name,body)=>run(body),
      register:(options)=>{ recorded.push(['slot',options.name,options.id,options.key,options.order,options.locale]); return ()=>{}; }},
    contextMenus:{register:(menu)=>{ recorded.push(['menu',menu.id,menu.target,menu.order]); return ()=>{}; },notify:()=>{}},
    shortcuts:new Proxy({},{get:(_,key)=>key==='register' || key==='registerFixed'
      ? (command)=>{ recorded.push([key,command.id,command.regions,command.modals,JSON.stringify(command.defaults)]); return ()=>{}; }
      : inert()}),
    configForms:{get:()=>inert(),whileServed:(_names,body)=>run(body)},
    remoteAccess:{whenAccess:(_key,body)=>run(body)},
    effect:(body)=>run(body),
    provide:(name)=>{ recorded.push(['provide',name]); },
  };
  const ctx=new Proxy({},{get(_,key) {
    if(key==='inject') return (_deps,body)=>run(()=>body(ctx));
    if(key in services) return services[key];
    return typeof key==='symbol' || key==='then' ? undefined : inert();
  }});
  await entry.apply(ctx);
  return recorded;
}

for(const [name,[originalPath,portPath]] of Object.entries(entries)) test(`${name} registers the same contributions as the original`,async()=>{
  vi.stubEnv('DSH_CLIENT_BUILD_PROFILE','official');
  const original=await import(/* @vite-ignore */ originalPath);
  const port=await import(/* @vite-ignore */ portPath);
  expect(port.inject).toEqual(original.inject);
  const expected=await registrations(original);
  expect(expected.length).toBeGreaterThan(0);
  expect(await registrations(port)).toEqual(expected);
});
