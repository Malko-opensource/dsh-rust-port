// Shared step helpers of the W4 parity tests (permission-presets, message-feedback, reference, skill): role/name queries
// over document.body (portaled popups included) and actions run inside the framework's flush.
import {settle} from './client-ui-voice-input-helpers.js';

export const ORIGINAL_CLIENT='../../../../dsh-rust-port-checks/original-841f76d/packages/client/';

const implicit={button:'button,[role="button"]',menuitem:'[role="menuitem"],[role="menuitemradio"],[role="menuitemcheckbox"]',
  checkbox:'input[type="checkbox"],[role="checkbox"]',dialog:'[role="dialog"],dialog',alert:'[role="alert"]',status:'[role="status"]',
  textbox:'textarea,input:not([type]),input[type="text"]',group:'[role="group"]'};
/** Name from content: text, each descendant's own aria-label, aria-hidden subtrees skipped. */
function contentName(node) {
  if(node.nodeType===3) return node.data;
  if(node.nodeType!==1 || node.getAttribute('aria-hidden')==='true') return '';
  const label=node.getAttribute('aria-label');
  if(label!==null) return label;
  return [...node.childNodes].map(contentName).join('');
}
/** Accessible name approximation: aria-label, aria-labelledby, a checkbox's label, else the content name. */
export function nameOf(element) {
  const label=element.getAttribute('aria-label');
  if(label!==null) return label;
  const by=element.getAttribute('aria-labelledby');
  if(by) return by.split(/\s+/).map(id=>document.getElementById(id)?.textContent ?? '').join(' ').trim();
  if(element.matches('input[type="checkbox"]')) {
    const wrap=element.closest('label');
    if(wrap) return wrap.textContent.trim();
    if(element.id) return document.querySelector(`label[for="${element.id}"]`)?.textContent.trim() ?? '';
  }
  return contentName(element).trim();
}
/** All elements of a role whose name matches (string = exact, RegExp = test). */
export function allByRole(role,name) {
  return [...document.body.querySelectorAll(implicit[role] ?? `[role="${role}"]`)].filter(element=>
    name===undefined || (name instanceof RegExp ? name.test(nameOf(element)) : nameOf(element)===name));
}
export function byRole(role,name) {
  const found=allByRole(role,name);
  if(found.length===0) throw new Error(`no ${role} named ${String(name)}`);
  return found[0];
}
/** A step clicking the element `find()` returns. */
export const clickOn=find=>async({dispatch})=>{dispatch(()=>find().click());};
/** A step running `fn` inside the framework's flush. */
export const run=fn=>async({dispatch})=>{dispatch(()=>fn());};
/** A step dispatching a keydown on `find()` (default: document). */
export const keyOn=(key,find=()=>document)=>async({dispatch})=>{
  dispatch(()=>find().dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true,cancelable:true})));
};
/** A step firing pointerdown on the body (outside every popup). */
export const pointerDownOutside=async({dispatch})=>{
  dispatch(()=>{
    const event=new MouseEvent('pointerdown',{bubbles:true,cancelable:true});
    Object.defineProperty(event,'pointerType',{value:'mouse'});
    document.body.dispatchEvent(event);
  });
};
export {settle};
/** A deferred promise. */
export function deferred() {
  let resolve,reject;
  const promise=new Promise((res,rej)=>{resolve=res;reject=rej;});
  return {promise,resolve,reject};
}

/**
 * The kit renames generated ids only in id-reference attributes; CSS anchor names in `style` (Menu's
 * `--dsh-menu-trigger-<id>`) carry generated ids too (React `_r_<n>_`, Svelte `c<n>`). Those tokens are renamed per
 * record by first-seen order (an anchor-name and its position-anchor must still name the same token); the rest of the
 * style is compared as written (same rule as cua-approval-card.test.js).
 */
const styleToken=/_r_[0-9a-z]+_|\bc\d+\b/g;
export function styleIds(records) {
  return records.map(record=>{
    const seen=new Map();
    const walk=node=>{
      if(typeof node==='string'||!node) return node;
      if(Array.isArray(node)) return node.map(walk);
      if(node.tag) {
        const attributes={...node.attributes};
        if(attributes.style!==undefined) attributes.style=attributes.style.replace(styleToken,token=>{
          if(!seen.has(token)) seen.set(token,'<style-id'+seen.size+'>');return seen.get(token);});
        return {...node,attributes,children:node.children.map(walk)};
      }
      return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
    };
    return {...record,root:walk(record.root),portals:walk(record.portals)};
  });
}
/** Compare both frameworks' records after renaming generated style ids; returns [expected, actual]. */
export function sameRecords(expect,[expected,actual]) {
  const e=styleIds(expected),a=styleIds(actual);
  expect(a).toEqual(e);
  return [e,a];
}
/** The element whose own text nodes read `text` (testing-library getByText's default matcher), or undefined. */
export function byText(text) {
  return [...document.body.querySelectorAll('*')].find(node=>
    [...node.childNodes].filter(child=>child.nodeType===3).map(child=>child.data).join('').trim()===text);
}
