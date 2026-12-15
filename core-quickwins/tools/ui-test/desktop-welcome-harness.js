import {flushSync,mount,unmount,tick} from 'svelte';

const mounted = new Set();

export function render(Component,props) {
  const target=document.createElement('div');
  document.body.append(target);
  const instance=flushSync(()=>mount(Component,{target,props}));
  function destroy() {
    if (!mounted.delete(destroy)) return;
    flushSync(()=>{ void unmount(instance); });
    target.remove();
  }
  mounted.add(destroy);
  return {unmount:destroy};
}

export function cleanup() {
  for (const destroy of mounted) destroy();
}
export function act(action) {
  const result=flushSync(action);
  if (result && typeof result.then==='function') return result.then(()=>tick());
  return result;
}
export const fireEvent={
  click:element=>act(()=>element.click()),
  submit:element=>act(()=>element.dispatchEvent(new Event('submit',{bubbles:true,cancelable:true}))),
  change(element,{target}) {
    act(()=>{
      element.value=target.value;
      element.dispatchEvent(new Event('input',{bubbles:true}));
    });
  },
};
export const screen={
  queryByRole(role) {
    return [...document.querySelectorAll('[role]')].find(element=>
      element.getAttribute('role')===role && !element.closest('[hidden],[aria-hidden="true"]')) ?? null;
  },
  getByRole(role) {
    const element=this.queryByRole(role);
    if (!element) throw Error('Missing visible '+role);
    return element;
  },
};
