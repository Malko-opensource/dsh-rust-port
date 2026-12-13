import React, {act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {expect, it} from 'vitest';
import {TrajectoryToolbar as Original} from '../../../upstream/adapters/packages/client/ui-trajectory/src/client/TrajectoryToolbar.tsx';
import {mountComponent} from '../../../tools/ui-test/mount.svelte.js';
import {en, zh} from '../client-modules/packages/client/ui-trajectory/src/client/locales.js';
import {TrajectoryToolbar} from './index.js';

function controls(container) {
  const toolbar = container.querySelector('[role=toolbar]');
  const input = toolbar.querySelector('input');
  return {
    label:toolbar.getAttribute('aria-label'),
    buttons:[...toolbar.querySelectorAll('button')].map(button => ({
      label:button.getAttribute('aria-label'), title:button.title, pressed:button.getAttribute('aria-pressed'),
      checked:button.getAttribute('aria-checked'), hidden:button.hidden, role:button.getAttribute('role'), text:button.textContent,
    })),
    input:[input.type,input.value,input.placeholder,input.getAttribute('aria-label')],
    icon:toolbar.querySelector('[data-icon] use').getAttribute('href'),
    clock:toolbar.querySelector('button svg path').getAttribute('d'),
  };
}

it.runIf(process.platform === 'win32')('the complete toolbar matches the original selectors, localized updates and controlled input events', async () => {
  const a = document.body.appendChild(document.createElement('div'));
  const b = document.body.appendChild(document.createElement('div'));
  const env = globalThis.IS_REACT_ACT_ENVIRONMENT;
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const react = createRoot(a);
  let view;
  const events = [[],[]];
  let props = {actualDuration:false, actualTime:false, allTurnsCollapsed:false, allAssistantsCollapsed:false,
    allSubCallsCollapsed:false, searchQuery:'initial', t:key => en[key]};
  let generation = 1;
  const names = ['onActualDurationChange','onActualTimeChange','onToggleAllTurns','onToggleAllAssistants',
    'onToggleAllSubCalls','onSearchQueryChange'];
  function forSide(i) {
    const revision = generation;
    return {...props,...Object.fromEntries(names.map(name => [name,(...values) => {
      events[i].push([revision,name,...values.map(value => value?.currentTarget
        ? {type:value.type, target:value.currentTarget.tagName} : value)]);
    }]))};
  }
  function render() {
    act(() => react.render(React.createElement(Original,forSide(0))));
    if (view) view.update(forSide(1)); else view = mountComponent(TrajectoryToolbar,b,forSide(1));
  }
  function both(fn) {act(() => fn(a));flushSync(() => fn(b));}
  function input(value,type) {
    both(root => {
      const field = root.querySelector('input');
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(field,value);
      field.dispatchEvent(new Event(type,{bubbles:true}));
    });
  }
  try {
    render();
    expect(controls(b)).toEqual(controls(a));
    both(root => { for (const button of root.querySelectorAll('button')) button.click(); });
    expect(events[1]).toEqual(events[0]);
    expect(events[1].map(call => call[1])).toEqual(names.slice(0,5));
    input('unaccepted','input');
    expect(events[1].at(-1)).toEqual([1,'onSearchQueryChange','unaccepted']);
    expect(events[1]).toEqual(events[0]);
    expect(controls(b).input[1]).toBe('initial');
    expect(controls(b)).toEqual(controls(a));
    props = {actualDuration:true,actualTime:true,allTurnsCollapsed:true,allAssistantsCollapsed:true,
      allSubCallsCollapsed:true,searchQuery:'changed',t:key => zh[key]};
    generation++;
    render();
    expect(controls(b)).toEqual(controls(a));
    both(root => { for (const button of root.querySelectorAll('button')) button.click(); });
    input('another','change');
    expect(events[1]).toEqual(events[0]);
    expect(events[1].at(-1)).toEqual([2,'onSearchQueryChange','another']);
    expect(controls(b)).toEqual(controls(a));
  } finally {
    act(() => react.unmount());await view?.destroy();a.remove();b.remove();
    globalThis.IS_REACT_ACT_ENVIRONMENT=env;
  }
});
