import {readFileSync} from 'node:fs';
import {JSDOM} from 'jsdom';
import {expect,it} from 'vitest';
import {flushSync,mount,unmount} from 'svelte';
import BackgroundNotice from '../../app/src/BackgroundNotice.svelte';

const read=name=>readFileSync(new URL('../../upstream/adapters/apps/desktop/renderer/'+name,import.meta.url),'utf8');
const copy={id:'de',title:'App',message:'Hintergrund',close:'Schließen',confirm:'Bestätigen'};
const state={revision:'window-1',copy,accept:0,cancel:-1};
const original={revision:state.revision,locale:copy.id,title:copy.title,message:copy.message,detail:'',
  buttons:[copy.confirm],closeLabel:copy.close,cancelId:-1,technicalDetails:'',technicalDetailsLabel:''};
function snapshot(doc) {
  return {lang:doc.documentElement.lang,title:doc.title,message:doc.querySelector('h1').textContent,
    close:doc.querySelector('.close').getAttribute('aria-label'),confirm:doc.querySelector('.primary').textContent,
    focus:doc.activeElement?.tagName==='MAIN'?'dialog':doc.activeElement?.className};
}
it.runIf(process.platform==='win32')('matches the owned Electron prompt and preserves cancellation across focus traversal',async()=>{
  for(const choice of ['escape','confirm','close']) {
    const dom=new JSDOM(read('update-dialog.html'),{runScripts:'outside-only'});
    const reference=[],actual=[];
    dom.window.dshUpdateDialog={
      status:async()=>original,subscribe:()=>()=>{},
      respond:async(revision,index)=>{reference.push([revision,index]);}
    };
    dom.window.eval(read('update-dialog.js'));
    await new Promise(resolve=>setTimeout(resolve,0));
    const app=mount(BackgroundNotice,{target:document.body,props:{state,
      respond:async index=>{actual.push([state.revision,index]);}}});
    flushSync();
    try {
      const left=dom.window.document;
      expect(snapshot(document)).toEqual(snapshot(left));
      for(const shiftKey of [true,false,false,true]) {
        for(const doc of [left,document]) doc.dispatchEvent(new doc.defaultView.KeyboardEvent('keydown',{key:'Tab',shiftKey,bubbles:true,cancelable:true}));
        expect(snapshot(document)).toEqual(snapshot(left));
      }
      for(const doc of [left,document]) {
        if(choice==='escape') doc.dispatchEvent(new doc.defaultView.KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true}));
        else doc.querySelector(choice==='confirm'?'.primary':'.close').click();
        doc.querySelector('.primary').click();
      }
      expect(actual).toEqual(reference);
      expect(actual).toEqual([[state.revision,choice==='confirm'?0:-1]]);
    } finally { await unmount(app); dom.window.close(); }
  }
});
