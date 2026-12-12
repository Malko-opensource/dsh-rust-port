// Write tools/popup-views.mjs output to the generated files (only those files).
import {readFileSync,writeFileSync} from 'node:fs';
const root='/Volumes/Backup/dsh-rust-port/';
const {popupViews,popupSources}=await import(root+'tools/popup-views.mjs');
const files=new Map(popupSources.map(p=>[p,readFileSync(root+'upstream/adapters/'+p,'utf8')]));
for(const [target,source] of popupViews(files)) { if(source!==readFileSync(root+target,'utf8')){writeFileSync(root+target,source);console.log('wrote',target);} }
