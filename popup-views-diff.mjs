// Compare each tools/popup-views.mjs output with the file on disk (no writes).
import {readFileSync} from 'node:fs';
const root='/Volumes/Backup/dsh-rust-port/';
const {popupViews,popupSources}=await import(root+'tools/popup-views.mjs');
const files=new Map(popupSources.map(p=>[p,readFileSync(root+'upstream/adapters/'+p,'utf8')]));
for(const [target,source] of popupViews(files)) console.log(source===readFileSync(root+target,'utf8')?'same':'DIFF',target);
