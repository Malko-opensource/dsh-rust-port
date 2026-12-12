// Run every popupMarkup caller from the pinned staged inputs (as their node tests do), compare each output with the
// checked-in file, and with --write replace only files that differ. Prints "same", "DIFF" or "NEW" per file.
import {readFileSync,writeFileSync,existsSync,mkdirSync} from "node:fs";
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const root=FACTORY+'/dsh-rust-port/';
const write=process.argv.includes('--write');
const dirs=['adapters','client','tsx-projections','style-types','presentation','gateway-declarations'];
const find=p=>dirs.map(d=>root+'upstream/'+d+'/'+p).find(existsSync);
class Lazy extends Map {
  constructor(buffer=false){super();this.buffer=buffer;}
  get(k){if(!super.has(k)){const f=find(k);if(f)super.set(k,this.buffer?readFileSync(f):readFileSync(f,'utf8'));}return super.get(k);}
  has(k){return super.has(k)||!!find(k);}
}
const text=p=>readFileSync(find(p),'utf8');
const read=p=>readFileSync(root+p,'utf8');
const imp=p=>import(root+p);
const groups={};
const {statisticsFiles}=await imp('tools/statistics.mjs');
groups.statistics=()=>statisticsFiles(new Lazy(true));
const tt=await imp('app/src/trajectory-toolbar/source.mjs');
groups['trajectory-toolbar']=()=>tt.trajectoryToolbarFiles(text(tt.trajectoryToolbarSource));
const tc=await imp('app/src/trajectory-cell/source.mjs');
groups['trajectory-cell']=()=>new Map([...tc.trajectoryCellFiles(text(tc.trajectoryCellSource)),...tc.trajectoryTokenRowsFiles(text(tc.trajectoryTableSource))]);
const {transcriptActionFiles}=await imp('tools/transcript-actions.mjs');
groups['transcript-actions']=()=>transcriptActionFiles(new Lazy());
const {guideMoreMenu,guideBodyPath}=await imp('tools/controlled-slot-menu.mjs');
groups['guide-menu']=()=>new Map([['app/src/GuideMoreMenu.svelte',guideMoreMenu(text(guideBodyPath))]]);
const {settingsRoot,settingsRootPath}=await imp('tools/settings-root.mjs');
groups['settings-root']=()=>settingsRoot(text(settingsRootPath));
const {shellViews}=await imp('tools/shell-views.mjs');
groups.shell=()=>{
  const version=JSON.parse(read('inventory/all-files.json')).revision,badge=read('app/src/shell-views/SidebarRoot.svelte').match(/const version = "([^"]+)"/);
  return shellViews(new Lazy(),{DSH_CLIENT_VERSION:badge[1],DSH_CLIENT_TITLE:undefined,DSH_CLIENT_COMMIT_HASH:version.slice(0,7),DSH_CLIENT_GIT_DIRTY:undefined});
};
const {attachmentViews}=await imp('tools/attachment-views.mjs');
groups.attachments=()=>attachmentViews(new Lazy());
const {documentViews,documentRegistration}=await imp('tools/document-views.mjs');
groups.documents=()=>new Map([...documentViews(new Lazy()),...documentRegistration(new Lazy())]);
const {spreadsheetViews}=await imp('tools/spreadsheet-views.mjs');
groups.spreadsheet=()=>spreadsheetViews(new Lazy());
const {contextMenuViews}=await imp('tools/context-menu-views.mjs');
groups['context-menu']=()=>contextMenuViews(new Lazy());
const {workspaceBrowserViews}=await imp('tools/workspace-browser-views.mjs');
groups['workspace-browser']=()=>workspaceBrowserViews(new Lazy());
const {themeViews}=await imp('tools/theme-views.mjs');
groups.theme=()=>themeViews(new Lazy());
const {rowMarqueeFiles}=await imp('tools/row-marquee.mjs');
groups['row-marquee']=()=>rowMarqueeFiles(new Lazy());
const {popupViews}=await imp('tools/popup-views.mjs');
groups.popup=()=>popupViews(new Lazy());
const only=process.argv.slice(2).filter(a=>!a.startsWith('--'));
for(const [name,run] of Object.entries(groups)){
  if(only.length && !only.includes(name)) continue;
  let out;
  try{out=run();}catch(e){console.log('ERROR',name,e.message.split('\n')[0]);continue;}
  for(const [target,code] of out){
    const file=root+target, body=String(code);
    if(!existsSync(file)){console.log('NEW',name,target);continue;}
    const same=body===readFileSync(file,'utf8');
    console.log(same?'same':'DIFF',name,target,body.includes('primaryClick(')?'(primaryClick)':'');
    if(!same&&write)writeFileSync(file,body);
    if(!same&&process.argv.includes("--stage")){const s=FACTORY+"/dsh-rust-port-checks/prim12/staged/"+target;mkdirSync(s.slice(0,s.lastIndexOf("/")),{recursive:true});writeFileSync(s,body);}
  }
}
