import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {expect,it} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import {cases} from 'virtual:pinned-render-parts';

function dom(node){
  return node.nodeType===Node.TEXT_NODE?node.textContent:[
    node.namespaceURI,node.localName,[...node.attributes].map(a=>[a.name,a.value]).sort(),
    [...node.childNodes].filter(n=>n.nodeType!==Node.COMMENT_NODE&&!(n.nodeType===Node.TEXT_NODE&&!n.textContent)).map(dom)
  ];
}
for(const {name,Original,Converted,inputs} of cases)it.runIf(process.platform==='win32')(
  name+' retains its original DOM, CSS and nodes across lexical input and locale replacement',async()=>{
    const react=document.createElement('div'),svelte=document.createElement('div');
    const previous=globalThis.IS_REACT_ACT_ENVIRONMENT;globalThis.IS_REACT_ACT_ENVIRONMENT=true;
    document.body.append(react,svelte);
    const root=createRoot(react);
    let mounted;
    try{
      const states=[
        {label:'More',title:'Font family',role:'text',t:key=>'en '+key},
        {label:'더 보기 <&>',title:'서체',role:'code',t:key=>'한글 '+key},
        {label:'',title:'',role:'terminal',t:()=>''}
      ];
      let first;
      for(const values of states){
        act(()=>root.render(React.createElement(Original,values)));
        if(mounted)mounted.update(inputs(values));else mounted=mountComponent(Converted,svelte,inputs(values));
        expect(dom(svelte.firstElementChild)).toEqual(dom(react.firstElementChild));
        if(first)expect(svelte.firstElementChild).toBe(first);
        first=svelte.firstElementChild;
      }
    }finally{
      try{act(()=>root.unmount());await mounted?.destroy();}
      finally{react.remove();svelte.remove();globalThis.IS_REACT_ACT_ENVIRONMENT=previous;}
    }
  }
);
