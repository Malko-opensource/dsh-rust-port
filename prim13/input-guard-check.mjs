// inputSemantics() must reject any Input.tsx whose native <input> differs from the shape it rewrites.
import {readFileSync} from 'node:fs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const root=FACTORY+'/dsh-rust-port/';
const gen=process.argv[2]??root+'tools/control-components.mjs';
const {controlComponent,controlIndex,controlPublicExports}=await import(gen);
const read=p=>readFileSync(root+p,'utf8');
const manifest=JSON.parse(read('upstream/translated.json'));
const icons=new Set(manifest.iconModules.flatMap(m=>m.components.map(i=>i.name)));
const styles=new Set(manifest.styles.map(e=>e.path));
const {owners}=controlPublicExports(read('upstream/adapters/'+controlIndex));
const row=manifest.controlComponents.find(r=>r.target==='app/src/primitives/Input.svelte');
const source=read(row.source), original='<input ref={ref} className={css.input} {...rest} />';
const variants={
  original:source,
  'type before ref':source.replace(original,'<input type="checkbox" ref={ref} className={css.input} {...rest} />'),
  'onChange after spread':source.replace(original,'<input ref={ref} className={css.input} {...rest} onChange={() => {}} />'),
  'value after class':source.replace(original,'<input ref={ref} className={css.input} value="" {...rest} />'),
  'second input':source.replace(original,original+'<input ref={ref} className={css.input} {...rest} />'),
};
let bad=0;
for(const [name,code] of Object.entries(variants)){
  if(name!=='original' && code===source) throw new Error('variant not applied: '+name);
  let result;
  try {controlComponent(row.path,code,styles,icons,owners);result='accepted';} catch(error) {result='rejected';}
  const want=name==='original'?'accepted':'rejected';
  if(result!==want) bad++;
  console.log((result===want?'ok  ':'BAD ')+name+': '+result);
}
process.exitCode=bad?1:0;
