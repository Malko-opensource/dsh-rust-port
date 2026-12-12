import assert from 'node:assert/strict';
import {createElement} from 'react';
import * as components from './original.js';

const format=value=>Object.is(value,-0)?'-0':String(value);
if(process.argv[2]==='server'){
  const {renderToStaticMarkup}=await import('react-dom/server');
  const {render}=await import('svelte/server');
  const {default:View}=await import('./server/View.js');
  const factories=await import('./server/markdown/generated/Fixture.js');
  let subscriptions=0;
  const props={subscribe:()=>{subscriptions++;return ()=>{};},snapshot:()=>3,format};
  const original=name=>renderToStaticMarkup(createElement(components[name],props));
  const port=name=>render(View,{props:{...props,factory:factories[name]}}).body;
  assert.match(original('Fixture'),/<p>3<\/p>/);
  assert.match(port('Fixture'),/<p>3<\/p>/);
  assert.throws(()=>original('ClientOnly'),/Missing getServerSnapshot/);
  assert.throws(()=>port('ClientOnly'),/Missing getServerSnapshot/);
  assert.equal(subscriptions,0);
}else{
  const {JSDOM}=await import('jsdom');
  const dom=new JSDOM('<!doctype html><body/>');
  for(const key of ['window','document','navigator','Node','Text','Element','HTMLElement','Comment','Document','DocumentFragment','MutationObserver']){
    Object.defineProperty(globalThis,key,{configurable:true,value:dom.window[key]});
  }
  const {flushSync:reactFlush}=await import('react-dom'),{createRoot}=await import('react-dom/client');
  const {flushSync,tick,mount,unmount}=await import('svelte'),{mountComponent}=await import('./client/mount.js');
  const {default:View}=await import('./client/View.js'),{Fixture,ClientOnly}=await import('./client/markdown/generated/Fixture.js');
  function source(){
    let value=1,reads=0,adds=0,drops=0;
    const live=new Set(),dead=[];
    return {snapshot:function(){assert.equal(this,undefined);reads++;return value;},
      subscribe:function(listener){
        assert.equal(this,undefined);
        if(!adds)value=2; // Changed between first render and the committed subscription; no notification.
        adds++;live.add(listener);
        return ()=>{assert.ok(live.delete(listener));drops++;dead.push(listener);};
      },
      notify(next){value=next;for(const f of live)f();},
      stats(){return [live.size,adds,drops];},
      stale(){const before=reads;for(const f of dead)f();return reads-before;}
    };
  }
  async function exercise(engine){
    const a=source(),b=source(),targets=[],views=[],trace=[];
    let renders=0;
    const settle=async()=>{await tick();flushSync();await Promise.resolve();};
    const props=s=>({subscribe:s.subscribe,snapshot:s.snapshot,format:v=>{renders++;return format(v);}});
    function mount(source){
      const target=document.body.appendChild(document.createElement('div'));
      targets.push(target);
      if(engine==='react'){
        const root=createRoot(target);
        const set=p=>reactFlush(()=>root.render(createElement(components.Fixture,p)));
        set(props(source));return {set,stop:()=>reactFlush(()=>root.unmount())};
      }
      const v=mountComponent(View,target,{...props(source),factory:Fixture});
      return {set:p=>v.update(p),stop:()=>v.destroy()};
    }
    async function record(){await settle();trace.push([targets.map(e=>e.textContent),a.stats(),b.stats()]);}
    try{
      views.push(mount(a));await record();assert.equal(targets[0].textContent,'2');
      views.push(mount(a));await record();assert.equal(a.stats()[0],2);
      for(const n of [0,-0,NaN]){reactFlush(()=>a.notify(n));await record();assert.equal(targets[0].textContent,format(n));}
      const before=renders;
      reactFlush(()=>a.notify(NaN));await record();assert.equal(renders,before);
      views[0].set({...props(a),snapshot:()=>17});await record();assert.equal(targets[0].textContent,'17');
      views[0].set(props(b));await record();assert.equal(targets[0].textContent,'2');
      reactFlush(()=>a.notify(5));await record();assert.equal(targets[1].textContent,'5');
      await views.pop().stop();await record();assert.equal(a.stats()[0],0);
      await views.pop().stop();await record();assert.equal(b.stats()[0],0);
      if(engine==='svelte'){assert.equal(a.stale(),0);assert.equal(b.stale(),0);}
      return trace;
    }finally{for(const view of views)await view.stop();for(const target of targets)target.remove();}
  }
  try{
    assert.deepEqual(await exercise('svelte'),await exercise('react'));
    const s=source(),target=document.body.appendChild(document.createElement('div')),props={factory:ClientOnly,subscribe:s.subscribe,snapshot:s.snapshot,format};
    const first=mount(View,{target,props});
    await unmount(first);
    await tick();assert.equal(s.stats()[0],0);
    const next=mountComponent(View,target,props);
    await tick();flushSync();
    assert.equal(target.textContent,'2');assert.equal(s.stats()[0],1);
    await next.destroy();assert.equal(s.stats()[0],0);target.remove();
  }
  finally{dom.window.close();}
}
