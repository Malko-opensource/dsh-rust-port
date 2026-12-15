// Checks of the shared parity harness itself (parity.js): what it renames, and what it must keep as written.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/parity-harness.test.js
import {describe,expect,it} from 'vitest';
import {normalize,stableIds} from './parity.js';

const tree=attributes=>({tag:attributes.tag ?? 'div',attributes:Object.fromEntries(Object.entries(attributes).filter(([k])=>k!=='tag')),children:[]});
const renamed=(...attributes)=>stableIds({root:attributes.map(tree)}).root.map(node=>node.attributes);

describe('stableIds',()=>{
  it('renames generated ids and their references alike in both frameworks',()=>{
    expect(renamed({id:'_r_1_-message','aria-describedby':'_r_1_-message'})).toEqual(renamed({id:'c900001-message','aria-describedby':'c900001-message'}));
    expect(renamed({tag:'input',type:'radio',name:'_r_cr_'})).toEqual(renamed({tag:'input',type:'radio',name:'c900002'}));
    expect(renamed({style:'position-anchor: --t-_r_10_',fill:'url(#a-_r_2_)'}))
      .toEqual(renamed({style:'position-anchor: --t-c900002',fill:'url(#a-c900003)'}));
    // A custom property handing on an anchor name that the snapshot declares.
    expect(renamed({style:'anchor-name: --p-_r_4_'},{style:'--dsh-submenu-parent: --p-_r_4_'}))
      .toEqual(renamed({style:'anchor-name: --p-c900004'},{style:'--dsh-submenu-parent: --p-c900004'}));
  });
  it('keeps literal names, values, paths, and CSS URLs that only look like generated ids',()=>{
    expect(renamed({name:'field-c900123'})).not.toEqual(renamed({name:'field-c900456'}));
    // A whole-token name of a text field, and a custom property whose dashed value no anchor declares.
    expect(renamed({tag:'input',type:'text',name:'c900123'})).not.toEqual(renamed({tag:'input',type:'text',name:'c900456'}));
    expect(renamed({style:'--app-theme: --palette-c900123'})).not.toEqual(renamed({style:'--app-theme: --palette-c900456'}));
    // A custom property that is no anchor carrier keeps its value, even where it names an anchor the snapshot declares.
    expect(renamed({style:'anchor-name: --palette-c900123; --app-theme: --palette-c900123'}))
      .not.toEqual(renamed({style:'anchor-name: --palette-c900456; --app-theme: --palette-c900456'}));
    expect(renamed({':value':'src/c900123.ts'})).not.toEqual(renamed({':value':'src/c900456.ts'}));
    expect(renamed({style:'background: url(/img/--c900123.png)'})).not.toEqual(renamed({style:'background: url(/img/--c900456.png)'}));
    expect(renamed({href:'/c900123'})).not.toEqual(renamed({href:'/c900456'}));
  });
});

describe('normalize',()=>{
  it('compares the live value and the reset default of a field apart',()=>{
    const field=document.createElement('textarea');
    field.defaultValue='Mine';
    field.value='Mine 2';
    expect(normalize(field).attributes).toMatchObject({':value':'Mine 2',':defaultValue':'Mine'});
    const box=document.createElement('input');
    box.type='checkbox';
    box.defaultChecked=true;
    box.checked=false;
    expect(normalize(box).attributes).toMatchObject({':checked':'false',':defaultChecked':'true'});
  });
});
