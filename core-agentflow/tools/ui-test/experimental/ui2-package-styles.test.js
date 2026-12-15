// The style replays of ui-message-feedback (styles.client.spec.ts) and ui-skill (skill-row-styles.client.spec.ts), and
// ui-tool's tool-row-styles, read their stylesheets from the pinned checkout, so they cannot see a product CSS change.
// This makes the evidence executable: every stylesheet the product ports of these packages import
// (app/src/ported/packages/client/<package>/src/**) is byte-identical to the pinned original at the same path, and
// every pinned stylesheet of these packages has its product copy.
import {ORIGINAL_ROOT,PORT_ROOT} from '../../sibling-repos.mjs';
import {expect,it} from 'vitest';
import {readFileSync,readdirSync,existsSync} from 'node:fs';
import {join,relative} from 'node:path';

const PRODUCT=PORT_ROOT+'/app/src/ported/';
const ORIGINAL=process.env.DSH_ORIGINAL_ROOT ?? ORIGINAL_ROOT;
const PACKAGES=['ui-tool','ui-input-trigger','ui-commands','ui-model-selection','ui-permission-presets','ui-message-feedback',
  'ui-reference','ui-skill'];
const sheets=root=>!existsSync(root)?[]:readdirSync(root,{recursive:true}).map(String).filter(name=>name.endsWith('.css')).sort();

it.each(PACKAGES)('%s: product stylesheets match the pinned original byte for byte',name=>{
  const src=`packages/client/${name}/src/`;
  const original=sheets(join(ORIGINAL,src)),product=sheets(join(PRODUCT,src));
  expect(product).toEqual(original);
  for(const sheet of original) {
    const path=relative('.',join(src,sheet));
    expect(readFileSync(join(PRODUCT,path)).equals(readFileSync(join(ORIGINAL,path))),path).toBe(true);
  }
});
