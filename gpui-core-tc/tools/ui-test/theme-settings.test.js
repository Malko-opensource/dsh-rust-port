import React,{act,useSyncExternalStore} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {expect,it,vi} from 'vitest';
import {createSnapshotStore} from '../../app/src/ported/packages/client/store/src/client/index.ts';
import {bindSnapshotSelector} from '../../app/src/sidebar-snapshot.js';
import {AppearanceRow as ReactAppearance} from '../../upstream/adapters/packages/client/ui-theme/src/client/AppearanceRow.tsx';
import {FontSettingsGroup as ReactFonts} from '../../upstream/adapters/packages/client/ui-theme/src/client/FontSettingsGroup.tsx';
import {AppearanceRow} from '../../app/src/theme/AppearanceRow.js';
import {FontSettingsGroup} from '../../app/src/theme/FontSettingsGroup.js';
import {mountComponent} from './mount.svelte.js';

async function exercise(svelte,components,initial,run) {
  const store=createSnapshotStore(initial), host=document.createElement('main');
  document.body.append(host);
  const dispatch=svelte?flushSync:act;
  const props={t:key=>key,setTheme:vi.fn(),setFontFamily:vi.fn(),setFontSize:vi.fn(),
    useStore:svelte?bindSnapshotSelector(store):select=>select(useSyncExternalStore(store.subscribe,store.getSnapshot))};
  let dispose;
  try {
    if (svelte) dispose=mountComponent(components[1],host,props).destroy;
    else {
      globalThis.IS_REACT_ACT_ENVIRONMENT=true;
      const root=createRoot(host);
      dispose=()=>act(()=>root.unmount());
      act(()=>root.render(React.createElement(components[0],props)));
    }
    await run(host,props,dispatch,patch=>dispatch(()=>store.set({...store.getSnapshot(),...patch})));
  } finally {await dispose?.();host.remove();}
}

for(const svelte of [false,true]) {
  const platform=svelte?'Svelte':'React';
  it.runIf(process.platform==='win32')(platform+' appearance selects only the persisted preference',async()=>{
    await exercise(svelte,[ReactAppearance,AppearanceRow],{preference:'system'},async(host,props,dispatch,update)=>{
      const buttons=[...host.querySelectorAll('button')];
      const selected=()=>buttons.filter(button=>button.getAttribute('aria-pressed')==='true').map(button=>button.textContent.trim());
      expect(selected()).toEqual(['appearance.system']);
      dispatch(()=>buttons[1].click());
      expect(props.setTheme).toHaveBeenCalledWith('dark');
      expect(selected()).toEqual(['appearance.system']);
      update({preference:'dark'});
      expect(selected()).toEqual(['appearance.dark']);
    });
  });
  it.runIf(process.platform==='win32')(platform+' preserves font roles, IME Enter, normalized commit, keyed reset and step bounds',async()=>{
    const initial={fontFamilies:{text:'',code:'',terminal:''},fontSizes:{text:14,code:11,terminal:13}};
    await exercise(svelte,[ReactFonts,FontSettingsGroup],initial,async(host,props,dispatch,update)=>{
      const expand=host.querySelector('[aria-controls]');
      expect(expand.getAttribute('aria-expanded')).toBe('false');
      expect(host.querySelector('input')).toBeNull();
      dispatch(()=>expand.click());
      expect(document.getElementById(expand.getAttribute('aria-controls'))?.querySelectorAll('input')).toHaveLength(3);
      const field=()=>host.querySelector('input[aria-label="fontFamily.code.title"]');
      const input=field();
      input.focus();input.value='  D2Coding , monospace ';
      const enter=extra=>input.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,...extra}));
      dispatch(()=>enter({isComposing:true}));
      dispatch(()=>enter({keyCode:229}));
      expect(document.activeElement).toBe(input);
      expect(props.setFontFamily).not.toHaveBeenCalled();
      dispatch(()=>enter({}));
      expect(props.setFontFamily).toHaveBeenCalledExactlyOnceWith('code','"D2Coding", monospace');
      update({fontFamilies:{...initial.fontFamilies,code:'"Iosevka"'}});
      expect(field()).not.toBe(input);
      expect(field().value).toBe('"Iosevka"');
      const up=host.querySelector('[aria-label="fontSize.code.increase"]');
      dispatch(()=>up.click());
      expect(props.setFontSize).toHaveBeenCalledExactlyOnceWith('code',12);
      update({fontSizes:{...initial.fontSizes,code:16}});
      expect(up.disabled).toBe(true);
      dispatch(()=>expand.click());
      expect(field()).toBeNull();
    });
  });
}
