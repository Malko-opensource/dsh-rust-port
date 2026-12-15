import ts from 'typescript';
import {posix} from 'node:path';
import {popupBody,popupTree,namedFunction,raw} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';

const ui='packages/client/', attachments=ui+'ui-attachment/src/', drag=ui+'ui-file-drag/src/client/';
const primitive=ui+'ui-primitives/src/client/', folder='app/src/attachments/';
const fnSources={
  MessageImage:attachments+'MessageImage.tsx', ImageGallery:attachments+'MessageImage.tsx',
  MessageImages:attachments+'client/MessageImages.tsx', MessageImagesContent:attachments+'client/MessageImages.tsx',
  AttachmentRail:attachments+'AttachmentRail.tsx', ComposerAttachments:attachments+'client/ComposerAttachments.tsx',
  FileCard:attachments+'FileCard.tsx',DropOverlay:attachments+'DropOverlay.tsx',
  FileDragFeedback:drag+'feedback.tsx', DraggableImage:primitive+'DraggableImage.tsx',
};
export const contextTriggerPath=ui+'ui-context-menu/src/client/trigger.ts';
const contextTriggerTarget='app/src/client-modules/'+contextTriggerPath.replace(/\.ts$/,'.js');
export const dragHookPath=primitive+'image-drag.ts';
export const outputBlockPath=ui+'ui-chat/src/client/chat/AssistantMarkdown.tsx';
export const transferNamePath='packages/util/file-drag/src/index.ts';
const componentTarget=name=>name==='MessageImage'?'app/src/MessageImage.svelte':folder+name+'.svelte';
export const attachmentSources=[...new Set([...Object.values(fnSources),dragHookPath,outputBlockPath,contextTriggerPath])];
export const attachmentTargets=path=>[...Object.entries(fnSources).filter(([,p])=>p===path).map(([n])=>componentTarget(n)),
  ...(path===contextTriggerPath?[contextTriggerTarget]:[]),...(path===dragHookPath?[folder+'image-gestures.svelte.js']:[]),...(path===outputBlockPath?[folder+'output-blocks.js']:[])];
const tags=new Set(['div','span','button','img','svg','g','defs','clipPath','rect','circle','path']);
function must(ok,description){if(!ok)throw Error('Unsupported attachment source: '+description);return ok;}
const rel=(from,to)=>{const r=posix.relative(posix.dirname(from),to);return r.startsWith('.')?r:'./'+r;};
const callName=node=>ts.isCallExpression(node)?node.expression.getText():undefined;
function setup(fn,options={}) {
  const guards=fn.body.statements.filter(ts.isIfStatement);
  for(const g of guards)must(ts.isReturnStatement(g.thenStatement)&&!g.elseStatement,'component return');
  const withoutGuards={name:fn.name,body:{statements:fn.body.statements.filter(s=>!guards.includes(s))}};
  return popupBody(withoutGuards,options);
}
function callbackBlock(statements,render) {
  const [first,...rest]=statements;
  if(ts.isReturnStatement(first)){must(!rest.length,'trailing callback statements');return render(first.expression);}
  if(ts.isVariableStatement(first)){
    must(first.declarationList.flags&ts.NodeFlags.Const && first.declarationList.declarations.length===1,'callback const');
    return '{@const '+raw(first.declarationList.declarations[0])+'}'+callbackBlock(rest,render);
  }
  must(ts.isIfStatement(first)&&!first.elseStatement&&ts.isBlock(first.thenStatement),'callback branch');
  return '{#if '+raw(first.expression)+'}'+callbackBlock([...first.thenStatement.statements],render)+'{:else}'+callbackBlock(rest,render)+'{/if}';
}

function component(name,source) {
  const path=fnSources[name],target=componentTarget(name),tree=popupTree(path,source);
  const imports=[],lines=[];
  const imp=(items,dest)=>imports.push('import '+items+' from '+JSON.stringify(dest.startsWith('app/')?rel(target,dest):dest)+';');
  const fn=name==='DraggableImage'?tree.statements.find(s=>ts.isVariableStatement(s)&&s.declarationList.declarations[0].name.getText()==='DraggableImage').declarationList.declarations[0].initializer.arguments[0]:namedFunction(tree,name);
  const props=raw(fn.parameters[0].name);
  const cbDeps=[];
  for(const st of fn.body.statements){
    const init=st.declarationList?.declarations[0]?.initializer;
    if(init && callName(init)==='useCallback'){
      const deps=init.arguments[1];must(ts.isArrayLiteralExpression(deps),'callback dependencies');cbDeps.push(...deps.elements.map(raw));
    }
  }
  const options={callbackDeps:cbDeps,selectors:['useContextMenu','useDocumentPortal','useFailure']};
  let early=fn.body.statements.filter(ts.isIfStatement);
  if(name==='MessageImagesContent'){
    imp('{messageImageLabels}',folder+'labels.js');
  }else if(name==='MessageImage'){
    imp('{singleFit,dimensionsOf}','app/src/ported/'+attachments+'image-dimensions.js');
    // The lazy peek initializes once, independently of later loader changes.
    options.bindings={'[loaded, setLoaded]':init=>{
      must(callName(init)==='useState'&&ts.isArrowFunction(init.arguments[0]),'image cache peek');
      return 'let loaded=$state.raw(untrack('+raw(init.arguments[0])+')); function setLoaded(next){loaded=next;}';
    }};
  }else if(name==='AttachmentRail'){
    imp('clsx','clsx');
    lines.push(raw(tree.statements.find(s=>s.declarationList?.declarations[0]?.name.getText()==='WHEEL_LINE_PX')),raw(namedFunction(tree,'pageBehavior')));
    options.bindings={railRef:init=>{must(raw(init)==='useRef(null)','rail ref');return 'const railRef=popupDomRef();';}};
    options.effectRefs={railRef:['railRef.current']};
  }else if(name==='ComposerAttachments'){
    imp('{attachmentRailLabels,dropOverlayLabels,fileCardLabels,lightboxLabels}',folder+'labels.js');
    imp('{installDocumentDropEvents}',folder+'drop-events.js');
  }else if(name==='FileCard'){
    imp('{fileExtension}','app/src/ported/'+primitive+'file-classification.js');
    imp('{fileSizeText}','app/src/ported/'+primitive+'file-size.ts');
  }else if(name==='DraggableImage'){
    imp('{imageGestures}',folder+'image-gestures.svelte.js');
    options.bindings={drag:init=>{
      must(callName(init)==='useImageDrag'&&init.arguments.map(raw).join(',')==='fileDrag,src,name,original,resourceAddress','image gesture args');
      return 'const drag=imageGestures(()=>({fileDrag,src,name,original,resourceAddress}));';
    }};
  }
  const hookBody=setup(fn,options);
  if(hookBody.includes('untrack('))imp('{untrack}','svelte');
  const refs=['popupRef','popupDomRef'].filter(k=>hookBody.includes(k+'('));
  if(refs.length)imp('{'+refs.join(',')+'}','app/src/primitives/popup-dom.svelte.js');
  const declared=new Set(fn.parameters[0].name.elements?.map(e=>e.name.text)??[]);
  const calls={
    renderItem:n=>'{@render renderItem('+n.arguments.map(raw).join(',')+')}',
    renderFactorySlot:n=>'<FactoryOutlet request={'+raw(n)+'}/>',
  };
  const markup=popupMarkup(name,calls,{sourceKeys:true,nativeTags:tags,componentSpread:new Set(['FileCard']),callbackRefs:new Set(['ref']),
    attributeSnippet(tag,id,a,render) {
      if(tag!=='AttachmentRail'||id!=='renderItem')return;
      const cb=a.initializer.expression;
      must(ts.isArrowFunction(cb)&&cb.parameters.length===1&&ts.isBlock(cb.body),'rail item renderer');
      return '{#snippet renderItem('+raw(cb.parameters[0].name)+')}'+callbackBlock([...cb.body.statements],render)+'{/snippet}';
    },
  });
  const last=fn.body.statements.at(-1);must(ts.isReturnStatement(last),'component output '+name);
  let render=markup.render(last.expression);
  for(const guard of early.reverse())render='{#if '+raw(guard.expression)+'}'+markup.render(guard.thenStatement.expression)+'{:else}'+render+'{/if}';
  for(const tag of markup.imports){
    if(declared.has(tag)||tag==='Portal')continue;
    if(tag.startsWith('Upload')&&tag.endsWith('Illustration')){
      const expr=tree.statements.find(s=>s.declarationList?.declarations[0]?.name.getText()===tag)?.declarationList.declarations[0].initializer;
      must(ts.isArrowFunction(expr)&&!expr.parameters.length,'upload artwork');
      imp('{'+tag+'}','app/src/projected-ui/'+path.replace(/\.tsx$/,'')+'/mounted.js');continue;
    }
    if(fnSources[tag])imp(tag,componentTarget(tag));
    else if(/^Icon\w+(Regular|Medium)$/.test(tag))imp('{'+tag+'}','app/src/ported/'+primitive+'icons/index.ts');
    else if(['ImageLightbox','Toast','Tooltip','FileTypeIcon'].includes(tag))imp(tag,'app/src/primitives/'+tag+'.svelte');
    else throw Error('Unknown attachment component '+tag);
  }
  if(name==='MessageImages')imp('FactoryOutlet','app/src/FactoryOutlet.svelte');
  if(render.includes('nativeControlProps('))imp('{nativeControlProps}','app/src/primitives/control-dom.js');
  if(render.includes('controlRef('))imp('{controlRef}','app/src/primitives/control-dom.js');
  if(markup.helpers.has('primaryClick'))imp('{primaryClick}','app/src/primitives/control-dom.js');
  const css=tree.statements.find(s=>ts.isImportDeclaration(s)&&s.importClause?.name?.text==='css');
  if(css)imp('css','app/src/ported/'+posix.join(posix.dirname(path),css.moduleSpecifier.text));
  const bindings=name==='DraggableImage'?props.replace('...props','ref, ...props'):props;
  return '<script>\n'+[...new Set(imports)].join('\n')+'\nlet '+bindings+'=$props();\n'+lines.join('\n')+'\n'+hookBody+'\n</script>\n'+render.trim()+'\n';
}

function gestures(source) {
  const fn=namedFunction(popupTree(dragHookPath,source),'useImageDrag');
  const callbackDeps=['src','actions','source','release','prepare','resourceAddress','original','intent'];
  const body=setup(fn,{callbackDeps});
  const returned=fn.body.statements.at(-1);
  must(ts.isReturnStatement(returned)&&ts.isObjectLiteralExpression(returned.expression),'image gestures');
  return "import {untrack} from 'svelte';\nimport {popupRef} from '../primitives/popup-dom.svelte.js';\n"+
    'export function imageGestures(read){\nlet {fileDrag:actions,src,name,original,resourceAddress}=$derived(read());\n'+body+'\nreturn '+raw(returned.expression)+';\n}\n';
}

function outputBlocks(source) {
  const tree=popupTree(outputBlockPath,source);
  const cases=[];
  function walk(n){if(ts.isCaseClause(n)&&n.expression.text==='image')cases.push(n);ts.forEachChild(n,walk);}
  walk(tree);
  must(cases.length===1&&ts.isBlock(cases[0].statements[0]),'assistant image group');
  const [start,group,loop,append,stop]=cases[0].statements[0].statements;
  must(raw(start)==='const start = i;'&&raw(group)==='const group = [block];'&&ts.isWhileStatement(loop)&&ts.isBreakStatement(stop),'consecutive group');
  const call=[];
  function slot(n){if(ts.isCallExpression(n)&&raw(n.expression)==='renderSlot')call.push(n);ts.forEachChild(n,slot);}
  slot(append);
  must(call.length===1&&call[0].arguments[0].text==='conversation.chat.message.images'&&raw(loop).includes('next.kind'),'assistant images slot');
  return 'export function outputBlocks(blocks,loadImage){\nconst rows=[];\nfor(let i=0;i<blocks.length;i++){\nconst block=blocks[i];\nif(block.type!=="image"){rows.push({key:i,block});continue;}\n'+
    [start,group,loop].map(raw).join('\n').replace('next.kind','next.type')+'\nrows.push({key:start,images:'+raw(call[0].arguments[1])+'});\n}\nreturn rows;\n}\n';
}
export function attachmentViews(sources) {
  const out=new Map();
  const trigger=popupTree(contextTriggerPath,sources.get(contextTriggerPath));
  const substitutions=[];
  function nativeKeyEvent(n) {
    if(ts.isPropertyAccessExpression(n)&&n.name.text==='nativeEvent') {
      must(raw(n)==='event.nativeEvent'&&n.parent.name?.text==='isComposing','native composition check');
      substitutions.push(n);
    }
    ts.forEachChild(n,nativeKeyEvent);
  }
  nativeKeyEvent(trigger);
  must(substitutions.length===1,'one native composition event');
  const n=substitutions[0];
  out.set(contextTriggerTarget,trigger.text.slice(0,n.getStart(trigger))+'(event.nativeEvent ?? event)'+trigger.text.slice(n.end));

  for(const [name,path] of Object.entries(fnSources))out.set(componentTarget(name),component(name,sources.get(path)));
  out.set(folder+'image-gestures.svelte.js',gestures(sources.get(dragHookPath)));
  out.set(folder+'output-blocks.js',outputBlocks(sources.get(outputBlockPath)));
  return out;
}

