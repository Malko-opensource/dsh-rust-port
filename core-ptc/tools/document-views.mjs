import ts from 'typescript';
import {posix} from 'node:path';
import {browserModule} from './browser-declarations.mjs';
import {containsJsx, namedFunction, popupTree, raw, unwrap} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';

export const documentBase = 'packages/client/ui-sidebar-documentpreview/src/client/';
export const documentBuildSource = 'packages/client/ui-sidebar-documentpreview/tsdown.config.ts';
const primitiveBase = 'packages/client/ui-primitives/src/client/';
const out = 'app/src/documents/';
const original = '../ported/' + documentBase;
const modules = '../client-modules/' + documentBase;
const helpers = {
  'useResource': true, 'useContextMenu': true, 'useTabInfo': true, 'useDocumentPreviews': true, 'useStore': true, 'useDocumentPortal':true,'useInteractivePreview':true,
};
const names = {
  'html/HtmlBody.tsx':['HtmlBody','HtmlFrame','BasicHtmlFrame'],
  'office/OfficeBody.tsx':['OfficeBody','OfficeFallbackBody'],
  'office/OfficeFontAction.tsx':['OfficeFontAction'],
  'office/FontNotice.tsx':['FontNotice'],
  'pdf/pdf.tsx':['PdfBody','PdfPage'],
  'pdf/LazyPdfBody.tsx':['LazyPdfBody'],
  'image/ImageBody.tsx':['ImageBody','LoadedImage'],
  'zoom/ZoomViewport.tsx':['ZoomViewport'],
  'code/CodeBody.tsx':['CodeBody'],
  'SummaryPreview.tsx':['SummaryPreview','SummaryTitle'],
  'TextTitle.tsx':['TextTitle'],
  'LoadingIndicator.tsx':['LoadingIndicator'],
  'text/TextBody.tsx':['TextBody'],
  'PreviewFrame.tsx':['PreviewFrame'],
  'TextPreview.tsx':['TextPreview'],
  'markdown/MarkdownBody.tsx':['MarkdownBody','FrontmatterBox'],
  'markdown/frontmatter-fields.tsx':['FrontmatterFields'],
};
export const pathLabelSource = primitiveBase + 'PathLabel.tsx';
const zoomControlsSource=primitiveBase+'ZoomControls.tsx';
const dismissSource=primitiveBase+'useDismissOnOutsidePointer.ts';
export const documentSources = [...Object.keys(names).map(f=>documentBase+f),pathLabelSource,zoomControlsSource,dismissSource,
  ...['index.ts','text/index.ts','markdown/index.ts','image/index.ts','code/index.ts','pdf/index.ts','office/index.ts','html/index.ts','excel/index.ts','text/lines.ts'].map(f=>documentBase+f)];
const primitiveComponents = new Set(['StateDot','FileTypeIcon','Tooltip','Menu','Button']);
const sourcePaths = new Map([
  ['createBasicHtmlDocument',modules+'html/basic-document.js'],['createHtmlDocument',original+'html/bootstrap.ts'],
  ['packHtml',modules+'html/pack.js'],['createReadHtmlRelative',modules+'html/read-relative.js'],
  ['officeFallback',original+'office/fallback.ts'],['observeOutsidePointer','./outside-pointer.js'],
  ['MarkdownText','../markdown/Markdown.svelte'], ['PathLabel','./PathLabel.svelte'],
  ['DraggableImage','../attachments/DraggableImage.svelte'], ['ZoomControls','./ZoomControls.svelte'],
  ['CodeBlock','./CodeBlock.svelte'], ['parseFileAddress','../ported/packages/util/workspace-path/src/index.ts'],
  ['languageForPath','../markdown/generated/code-language.js'], ['bindImagePan',original+'image/pan.ts'],
  ['DEFAULT_ZOOM',modules+'zoom/store.js'], ['FIT_WIDTH',modules+'zoom/types.js'],
  ['DOCUMENT_ZOOM','../ported/'+primitiveBase+'document-zoom.ts'], ['imageMediaType','./image-media.js'],
  ...['pointerAnchor','fitWidthZoom','zoomSurfaceClass','CONTROLS_HIDE_DELAY_MS','CONTROLS_REVEAL_HEIGHT_PX','PINCH_SETTLE_DELAY_MS'].map(id=>[id,'./zoom-geometry.js']),
  ['classifyFileType','../ported/'+primitiveBase+'file-classification.js'],
  ['pathPartsOf','../ported/packages/util/workspace-path/src/index.ts'],
  ['splitFrontmatter',original+'markdown/frontmatter.ts'], ['markdownImageUrl',original+'markdown/path-images.ts'],
  ...['hostFileOf','failureLine','emptyFailureRecourse','matchingDocumentPreviews','binaryDocumentPath','unviewableBinaryPath','PLAIN_BODY_ID','linesOf','loadedPages','lastLineLoaded','scrollToLine','markLine','clearLineMark'].map(name=>{
    const file = {hostFileOf:modules+'rpc.js',failureLine:modules+'failure-line.js',emptyFailureRecourse:modules+'failure-line.js',
      matchingDocumentPreviews:original+'document/registry.ts',binaryDocumentPath:original+'document/registry.ts',
      unviewableBinaryPath:original+'document/unviewable.ts',PLAIN_BODY_ID:'./text-plugin.js'}[name];
    return [name,file??'./lines.js'];
  }),
]);
function must(condition,detail) { if(!condition) throw Error('Unsupported document preview source: '+detail); }

export function documentPdfBuild(source){
  const tree=popupTree(documentBuildSource,source);
  const functions=['pdfLicenseFiles','pdfLicenseBanner','pdfAssets'].map(id=>raw(namedFunction(tree,id)));
  return [
    "import {readFileSync,readdirSync} from 'node:fs';",
    "import {createRequire} from 'node:module';",
    "import {dirname,join} from 'node:path';",
    "const require=createRequire(import.meta.url);",
    ...functions,
    "export function documentPdfResources(){",
    "  const target='/client-modules/"+documentBase+"pdf/assets.js';",
    "  return {name:'document-pdf-resources',",
    "    transform(code,id){",
    "      if(!id.split('?')[0].replaceAll('\\\\','/').endsWith(target))return null;",
    "      if(!code.includes('__DSH_PDFJS_ASSETS__'))throw Error('Missing PDF binary asset binding');",
    "      return {code:code.replace('__DSH_PDFJS_ASSETS__',()=>pdfAssets()),map:null};",
    "    },",
    "    generateBundle(){this.emitFile({type:'asset',fileName:'licenses/pdfjs.txt',source:pdfLicenseBanner()});}",
    "  };","}","",
  ].join('\n');
}
const dependency = cb => cb.arguments[1]?.elements?.map(arg=>'void ('+raw(arg)+');').join(' ');
// React creates closures against one render's values. A Svelte prop object is live,
// so freeze the fields referenced by delayed callbacks and their cleanup.
function bindingNames(node, names) {
  if(!node) return;
  if(ts.isIdentifier(node)) names.add(node.text);
  else for(const entry of node.elements??[]) bindingNames(entry.name,names);
}
function captureRender(callback, available) {
  const fields=new Set(), locals=new Set();
  function visit(node) {
    if(ts.isIdentifier(node) && available.has(node.text)){
      const parent=node.parent;
      const property=(ts.isPropertyAccessExpression(parent)||ts.isPropertyAssignment(parent)) && parent.name===node;
      if(!property){
        if(node.text==='props'){
          must(ts.isPropertyAccessExpression(parent) && parent.expression===node,'computed callback props');
          fields.add(parent.name.text);
        }else locals.add(node.text);
      }
    }
    ts.forEachChild(node,visit);
  }
  visit(callback);
  const params=[...locals], args=[...locals];
  if(fields.size){
    params.push('props');
    args.push('{'+[...fields].map(field=>field+':props.'+field).join(', ')+'}');
  }
  if(!params.length)return raw(callback);
  return '(('+params.join(', ')+') => '+raw(callback)+')('+args.join(', ')+')';
}
export {setup as documentComponentSetup};
function setup(statements, owner, props, acceptedHooks = helpers) {
  const lines=[], available=new Set();
  bindingNames(props,available);
  for (const st of statements) {
    if(ts.isVariableStatement(st) && st.declarationList.declarations.length===1) {
      const d=st.declarationList.declarations[0], key=raw(d.name), value=d.initializer;
      const hook=ts.isCallExpression(value)?raw(value.expression):'';
      if(hook==='useMemo'||hook==='useCallback') {
        const deps=dependency(value), cb=value.arguments[0];
        must(deps!==undefined && ts.isArrowFunction(cb),key);
        lines.push('let '+key+' = $derived.by(() => { '+deps+' return '+(hook==='useMemo'?'untrack(() => ('+captureRender(cb,available)+')())':'untrack(() => '+captureRender(cb,available)+')')+'; });');
      } else if(hook==='useId'){
        must(!value.arguments.length,'document element ID');
        lines.push('const '+key+' = $props.id();');
      } else if(hook==='useRef') {
        if(key==='storedScrollTopRef') lines.push('const '+key+' = {get current(){return state?.scrollTop ?? 0;}};');
        else if(owner==='FontNotice' && key==='panel'){
          must(raw(value.arguments[0])==='null','font notice panel ref');
          lines.push('const panel = popupDomRef();');
        }else if(owner==='ZoomViewport' && ['zoomRef','modeRef'].includes(key)){
          // These two refs feed both imperative wheel handling and the declarative toolbar.
          lines.push('let '+key+'Value = $state.raw(untrack(() => '+raw(value.arguments[0])+'));',
            'const '+key+' = {get current(){return '+key+'Value;},set current(next){'+key+'Value=next;}};');
        }else lines.push('const '+key+' = popupRef(untrack(() => '+raw(value.arguments[0])+'));');
      } else if(hook==='useState') {
        must(ts.isArrayBindingPattern(d.name) && d.name.elements.length===2 && value.arguments.length<=1,'state '+key);
        const [binding,setter]=d.name.elements.map(raw);
        const initial=value.arguments[0];
        must(!initial||!ts.isArrowFunction(initial),'state initializer '+key);
        lines.push('let '+binding+' = $state.raw('+(initial?'untrack(() => '+raw(initial)+')':'undefined')+');',
          'function '+setter+'(next){'+binding+'=typeof next==="function"?next('+binding+'):next;}');
      } else if(key==='handoff' && owner==='TextPreview') {
        must(raw(value).includes("renderSlot('sidebar.right.tab.document.actions', fileOwner)"),'action handoff');
      } else {
        must(!containsJsx(value) && (!/^use[A-Z]/.test(hook) || acceptedHooks[hook]),owner+' '+key);
        lines.push('let '+key+' = $derived('+raw(value)+');');
      }
      bindingNames(d.name,available);
    } else if(ts.isExpressionStatement(st) && ts.isCallExpression(st.expression)) {
      const call=st.expression;
      if(raw(call.expression)==='useDismissOnOutsidePointer'){
        const [anchor,open,setOpen,panel]=call.arguments;
        must(call.arguments.length===4 && ts.isArrowFunction(setOpen),'document outside pointer');
        lines.push('$effect(() => observeOutsidePointer('+[anchor,open,setOpen,panel].map(raw).join(', ')+'));');
        continue;
      }
      if(owner==='FontNotice' && raw(call.expression)==='useLayoutEffect'){
        must(raw(call).replace(/\s/g,'')==='useLayoutEffect(()=>{if(!open)return;panel.current?.focus();},[open])','font panel focus');
        // The document portal inserts its children after attaching to the document.
        lines.push('$effect('+raw(call.arguments[0])+');');
        continue;
      }
      must(['useEffect','useLayoutEffect'].includes(raw(call.expression)) && dependency(call)!==undefined,'effect in '+owner);
      // Track each dependency independently, including primitive projections of a changing store.
      const keys=call.arguments[1].elements.map((node,i)=>{
        const key='effectInput'+lines.length+'_'+i;
        lines.push('let '+key+' = $derived('+raw(node)+');');
        return key;
      });
      lines.push('$effect(() => { '+keys.map(key=>'void '+key+';').join(' ')+' return untrack(() => ('+captureRender(call.arguments[0],available)+')()); });');
    } else if(owner==='TextPreview' && raw(st).replace(/\s/g,'')==='storedScrollTopRef.current=state?.scrollTop??0;') {
      continue;
    } else throw Error('Unexpected '+owner+' statement '+raw(st).slice(0,90));
  }
  return lines.join('\n');
}
function component(tree,file,name) {
  let fn;
  if(name==='ZoomControls'){
    const init=tree.statements.flatMap(st=>st.declarationList?.declarations??[]).find(d=>d.name.text===name)?.initializer;
    must(init && ts.isCallExpression(init) && raw(init.expression)==='forwardRef' && ts.isFunctionExpression(init.arguments[0]),'zoom controls ref');
    fn=init.arguments[0];
  }else fn=namedFunction(tree,name);
  const props=raw(fn.parameters[0].name);
  const nativeTags=new Set(['section','h3','ul','li','p','div','canvas','button','span','iframe','pre','dl','dt','dd','svg','path']);
  const excludes=new Set(), imports=new Map(), snippets=new Set(['fallback','banner','tools','handoff','children']);
  const add=(binding,target)=>imports.set(binding,'import '+binding+' from '+JSON.stringify(target)+';');
  const declared=fn.body.statements, final=declared.at(-1);
  must(ts.isReturnStatement(final),'return '+name);
  const extra=[];
  let moduleSetup='';
  let statements=declared.slice(0,-1);
  const lower=(node,render)=>{
    if(name==='PdfBody' && raw(node)==='props.loading')return '{@render props.loading()}';
    if(name==='PdfBody' && raw(node)==='pages'){
      const decl=declared.flatMap(st=>st.declarationList?.declarations??[]).find(d=>d.name.text==='pages');
      must(decl && containsJsx(decl.initializer),'PDF page list');
      return render(decl.initializer);
    }
    if(ts.isCallExpression(node) && raw(node.expression)==='Array.from' && containsJsx(node)){
      const [source,callback]=node.arguments;
      must(ts.isObjectLiteralExpression(source) && source.properties.length===1 && source.properties[0].name?.text==='length' &&
        ts.isArrowFunction(callback) && callback.parameters.length===2,'indexed document list');
      const index=raw(callback.parameters[1].name), element=unwrap(callback.body);
      const key=element.attributes?.properties.find(a=>a.name?.text==='key')?.initializer?.expression;
      must(key && raw(key)===index && raw(callback.parameters[0].name)==='_','indexed document key');
      return '{#each Array.from('+raw(source)+') as _, '+index+' ('+index+')}'+render(element,{key:index})+'{/each}';
    }
    if(raw(node)==='props.children') return '{@render props.children?.()}';
    if(ts.isIdentifier(node) && node.text==='text') return '{text}';
    if(ts.isIdentifier(node) && snippets.has(node.text)) return '{@render '+node.text+'?.()}';
    if(ts.isCallExpression(node) && ['renderSlot','props.renderSlot'].includes(raw(node.expression))) {
      add('ForwardSlot','../ForwardSlot.svelte');
      const options=node.arguments[2];
      if (options && containsJsx(options)) {
        must(ts.isObjectLiteralExpression(options),'slot options');
        const fallback=options.properties.find(p=>p.name?.text==='fallback');
        must(fallback && containsJsx(fallback.initializer),'slot fallback');
        const rest=options.properties.filter(p=>p!==fallback).map(raw);
        return '<ForwardSlot request={renderSlot('+raw(node.arguments[0])+', '+raw(node.arguments[1])+', {'+rest.join(', ')+'})}>{#snippet fallback()}'+render(fallback.initializer)+'{/snippet}</ForwardSlot>';
      }
      return '<ForwardSlot request={'+raw(node)+'}/>';
    }
    if(ts.isBinaryExpression(node) && node.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken &&
      (containsJsx(node.right) || ts.isCallExpression(unwrap(node.right))&&raw(unwrap(node.right).expression)==='renderSlot')) {
      return '{#if '+raw(node.left)+'}'+render(node.right)+'{/if}';
    }
    if(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)&&node.expression.name.text==='map') {
      const cb=node.arguments[0],list=raw(node.expression.expression);
      must(ts.isArrowFunction(cb),'document list');
      const block=ts.isBlock(cb.body)?cb.body.statements:undefined;
      const element=unwrap(block?block.at(-1).expression:cb.body);
      const tag=ts.isJsxElement(element)?element.openingElement:element;
      const key=tag.attributes?.properties.find(a=>a.name?.text==='key')?.initializer?.expression;
      must(key,'document list key');
      const bindings=(block??[]).slice(0,-1).map(stmt=>{
        must(ts.isVariableStatement(stmt)&&stmt.declarationList.declarations.length===1,'document list binding');
        return stmt.declarationList.declarations[0];
      });
      let keyText=raw(key);
      if(bindings.length){
        must(bindings.length===1&&keyText===raw(bindings[0].name),'computed line number');
        keyText=raw(bindings[0].initializer);
      }
      return '{#each '+list+' as '+cb.parameters.map(p=>raw(p.name)).join(', ')+' ('+keyText+')}'+
        bindings.map(d=>'{@const '+raw(d)+'}').join('')+render(element,{key:raw(key)})+'{/each}';
    }
    return undefined;
  };
  if(name==='HtmlFrame' || name==='BasicHtmlFrame'){
    const frame=unwrap(final.expression);
    const attributes=frame.attributes?.properties;
    const sandbox=attributes?.find(a=>a.name?.text==='sandbox')?.initializer;
    const mode=name==='HtmlFrame'?'allow-scripts':'';
    must(frame.tagName?.text==='iframe' && sandbox && ts.isStringLiteral(sandbox) && sandbox.text===mode,'opaque HTML frame sandbox');
  }
  const attrs=(tag,id,a)=>{

    if(name==='TextPreview'&&tag==='PreviewFrame'&&id==='handoff') return '';
  };
  const m=popupMarkup(name,{}, {nativeTags,expression:lower,sourceKeys:true,bubblingFocus:name==='FontNotice',callbackRefs:new Set(['bindBody','attachFrame','attachScrollport']),
    componentRefs:{ZoomControls:'instance',DraggableImage:'prop'},
    componentSpread:new Set(['PreviewFrame','PathLabel','DraggableImage','OfficeFallbackBody']),attributeSnippet:attrs});
  const render=node=>m.render(node);
  let template;
  if(name==='OfficeBody'){
    const fallback=statements.flatMap(st=>st.declarationList?.declarations??[]).find(d=>d.name.text==='fallback');
    const guards=statements.filter(ts.isIfStatement);
    const call=final.expression;
    must(fallback && guards.length===2 && guards.every(st=>!st.elseStatement && st.thenStatement.expression?.text==='fallback'),'Office fallback conditions');
    must(ts.isCallExpression(call) && raw(call.expression)==='props.renderSlot' && call.arguments.length===3,'native Office slot');
    const options=call.arguments[2];
    must(ts.isObjectLiteralExpression(options) && options.properties.some(p=>ts.isShorthandPropertyAssignment(p)&&p.name.text==='fallback'),'native Office fallback');
    const rest=options.properties.filter(p=>p.name?.text!=='fallback').map(raw);
    const request=raw(call.expression)+'('+[...call.arguments.slice(0,2).map(raw),'{'+rest.join(', ')+'}'].join(', ')+')';
    template='{#snippet fallback()}'+render(fallback.initializer)+'{/snippet}\n{#if '+guards.map(st=>'('+raw(st.expression)+')').join(' || ')+'}{@render fallback()}{:else}<ForwardSlot request={'+request+'} {fallback}/>{/if}';
    statements=statements.filter(st=>!guards.includes(st)&&!st.declarationList?.declarations.includes(fallback));
    add('ForwardSlot','../ForwardSlot.svelte');
  }else if(name==='LazyPdfBody'){
    const fallback=statements[0]?.declarationList?.declarations[0];
    const suspense=unwrap(final.expression);
    const inner=suspense.children?.find(ts.isJsxSelfClosingElement);
    const loader=tree.statements.flatMap(st=>st.declarationList?.declarations??[]).find(d=>d.name.text==='LoadedPdfBody');
    must(loader && raw(loader.initializer).replace(/\s/g,'')==="lazy(async()=>({default:(awaitimport('./pdf.tsx')).PdfBody}))" &&
      fallback?.name.text==='loading' && raw(suspense.openingElement).replace(/\s/g,'')==='<Suspensefallback={loading}>' &&
      inner && raw(inner).replace(/\s/g,'')==='<LoadedPdfBody{...props}loading={loading}/>','PDF lazy boundary');
    moduleSetup="let pendingPdf, loadedPdf;\nfunction loadPdf(){return pendingPdf ??= import('./PdfBody.svelte').then(module => loadedPdf=module.default);}";
    extra.push('const cached=loadedPdf;','const pending=cached ? undefined : loadPdf();');
    template='{#snippet loading()}'+render(fallback.initializer)+'{/snippet}\n{#if cached}{@const Body=cached}<Body {...props} {loading}/>{:else}{#await pending}{@render loading()}{:then Body}<Body {...props} {loading}/>{/await}{/if}';
    statements=[];
  }else if(name==='TextPreview'){
    // All three source returns share PreviewFrame. Keep its factories and header mounted across state transitions.
    const branches=statements.filter(ts.isIfStatement);
    must(branches.length===2 && branches.every(b=>ts.isBlock(b.thenStatement)),'preview states');
    const frames=[...branches.map(b=>unwrap(b.thenStatement.statements.at(-1).expression)),unwrap(final.expression)];
    must(frames.every(f=>ts.isJsxElement(f)&&raw(f.openingElement.tagName)==='PreviewFrame'),'persistent frame');
    const [unsupported,loading,ready]=frames;
    const attr=(frame,key)=>frame.openingElement.attributes.properties.find(a=>a.name?.text===key);
    const content=f=>f.children.filter(c=>!ts.isJsxText(c)||c.text.trim()).map(c=>render(c)).join('');
    const status=f=>attr(f,'data-textpreview-state').initializer.text;
    must(frames.map(status).join(',')==='unsupported,loading,text','frame transitions');
    const first=branches[0].thenStatement.statements;
    must(first.length===2&&branches[1].thenStatement.statements.length===1,'preview guard statements');
    statements=statements.filter(st=>!branches.includes(st));
    const modes=raw(branches[0].expression)+' ? "unsupported" : '+raw(branches[1].expression)+' ? "loading" : "text"';
    extra.push('let view = $derived('+modes+');');
    const body=content(ready);
    const docCall="renderSlot('sidebar.right.tab.document'";
    // The selected renderer's missing-occupant fallback is a snippet and stays within the slot boundary.
    const actions='<ForwardSlot request={renderSlot("sidebar.right.tab.document.actions",fileOwner)}/>';
    template='<PreviewFrame {...frame} data-textpreview-state={view} data-textpreview-url={view==="loading"?undefined:tab.contentId} data-document-preview={view==="text"?selected.id:undefined}>\n'+
      '{#snippet handoff()}{#if fileOwner!==undefined}'+actions+'{/if}{/snippet}\n'+
      ['banner','tools'].map(key=>'{#snippet '+key+'()}{#if view==="text"}'+render(attr(ready,key).initializer.expression)+'{/if}{/snippet}').join('\n')+
      '\n{#if view==="unsupported"}{@const '+raw(first[0].declarationList.declarations[0])+'}'+content(unsupported)+'{:else if view==="loading"}'+content(loading)+'{:else}'+body+'{/if}\n</PreviewFrame>';
    must(body.includes('ForwardSlot')&&raw(ready).includes(docCall),'document slot');
    add('PreviewFrame','./PreviewFrame.svelte');add('ForwardSlot','../ForwardSlot.svelte');
  }else if(name==='ZoomControls'){
    const sync=statements.find(ts.isIfStatement);
    const handle=statements.find(st=>ts.isExpressionStatement(st)&&st.expression.expression?.text==='useImperativeHandle');
    const compact=n=>raw(n).replace(/\s/g,'');
    must(sync && compact(sync)==='if(committed!==zoom){setCommitted(zoom);setTransient(undefined);}', 'committed zoom update');
    must(handle && compact(handle)==='useImperativeHandle(ref,()=>({showZoom:setTransient}),[]);','zoom imperative handle');
    const locals=statements.filter(st=>ts.isVariableStatement(st));
    const state=key=>locals.find(st=>raw(st.declarationList.declarations[0].name).startsWith('['+key+','));
    const committed=state('committed'), transient=state('transient');
    must(compact(committed).includes('useState(zoom)')&&compact(transient).includes('useState()'),'zoom control state');
    statements=statements.filter(st=>![sync,handle,committed,transient].includes(st));
    moduleSetup=raw(namedFunction(tree,'steppedZoom'));
    moduleSetup='import {DOCUMENT_ZOOM} from "'+sourcePaths.get('DOCUMENT_ZOOM')+'";\n'+moduleSetup;
    // A writable derived discards the transient override on a new committed scale.
    // Its imperative setter remains available through the Svelte component instance.
    extra.push('let transient = $derived.by(() => { void zoom; return undefined; });','export function showZoom(value){transient=value;}');
    template=render(final.expression);
  }else if(name==='FrontmatterBox'){
    const v=statements[0].declarationList.declarations[0];
    must(raw(v.name)==='verbatim' && raw(final.expression).includes('<Suspense fallback={verbatim}>') &&
      tree.text.includes("import('./frontmatter-fields.tsx')"),'frontmatter lazy boundary');
    const wrapper=unwrap(final.expression);
    const klass=wrapper.openingElement.attributes.properties[0].initializer.expression;
    // React.lazy caches both resolution and rejection for the module lifetime.
    moduleSetup = "let resolvedFields, pendingFields;\nfunction loadFields(){ return pendingFields ??= import('./FrontmatterFields.svelte').then(module => resolvedFields=module.default, () => resolvedFields=null); }";
    extra.push('const initialFields = resolvedFields;', 'const fields = initialFields === undefined ? loadFields() : undefined;');
    template='{#snippet verbatim()}'+render(v.initializer)+'{/snippet}\n<div class={'+raw(klass)+'} data-document-frontmatter>{#if initialFields}{@const Fields=initialFields}<Fields {source} fallback={verbatim}/>{:else if fields}{#await fields}{@render verbatim()}{:then Fields}{#if Fields}<Fields {source} fallback={verbatim}/>{:else}{@render verbatim()}{/if}{/await}{:else}{@render verbatim()}{/if}</div>';
    statements=[];
  }else{
    if(name==='FontNotice')excludes.add('Portal');
    if(name==='PdfBody'){
      statements=statements.filter(st=>!st.declarationList?.declarations.some(d=>d.name.text==='pages'));
      excludes.add('ZoomViewport');
      moduleSetup=['DEFAULT_PDF_VIEW','FIT_WIDTH'].map(id=>{
        const initial=tree.statements.find(st=>st.declarationList?.declarations.some(d=>d.name.text===id));
        must(initial,'PDF initial '+id);
        return raw(initial);
      }).join('\n');
      add('{openPdf}',modules+'pdf/runtime.js');
    }
    if(name==='PdfBody'||name==='PdfPage'){
      extra.push(raw(namedFunction(tree,'failureText')));
      add('{PdfWorkerFailure}',original+'pdf/errors.ts');
      if(name==='PdfPage'){
        add('{renderPdfPage}',modules+'pdf/document.js');
        add('{pdfTextRenderer}',modules+'pdf/text.js');
      }
    }
    const guards=statements.filter(ts.isIfStatement);
    statements=statements.filter(st=>!guards.includes(st));
    template=render(final.expression);
    for(const guard of guards.reverse()){
      const branch=guard.thenStatement;
      const result=ts.isBlock(branch)?branch.statements.at(-1):branch;
      const locals=ts.isBlock(branch)?branch.statements.slice(0,-1).map(st=>{
        must(ts.isVariableStatement(st) && (st.declarationList.flags & ts.NodeFlags.Const)!==0 && st.declarationList.declarations.length===1,'guard local');
        return '{@const '+raw(st.declarationList.declarations[0])+'}';
      }).join(''):'';
      must(!guard.elseStatement,'component guard');
      if(ts.isThrowStatement(result)){
        must(name==='CodeBody' && raw(guard.expression)==='file === undefined','throwing file address guard');
        const expression=raw(result.expression);
        extra.push('function invalidAddress(){throw '+expression+';}');
        template='{#if '+raw(guard.expression)+'}{invalidAddress()}{:else}'+template+'{/if}';
      }else{
        must(ts.isReturnStatement(result),'component return guard');
        template='{#if '+raw(guard.expression)+'}'+locals+render(result.expression)+'{:else}'+template+'{/if}';
      }
    }
  }
  if(name==='ZoomViewport'){
    must(template.startsWith('<section ') && template.includes('onpointermove={handlePointerMove}'),'viewport hover region');
    // Pointer movement only reveals controls. Keyboard users reach the same toolbar through focus.
    template='<!-- svelte-ignore a11y_no_static_element_interactions (Pointer movement tracks proximity to the floating controls.) -->\n'+template;
  }
  if(name==='PreviewFrame'){
    for(const tag of ['NavigatorSeat','NavigatorToggleSeat']){
      const decl=tree.statements.flatMap(st=>st.declarationList?.declarations??[]).find(d=>d.name.text===tag);
      const nested=decl?.initializer?.arguments?.[0];
      must(nested&&ts.isFunctionExpression(nested),'navigator '+tag);
      const last=nested.body.statements.at(-1);
      must(ts.isReturnStatement(last)&&raw(last.expression.expression)==='renderFactorySlot','navigator factory');
      if(tag==='NavigatorSeat'){
        const [tab,onOpen]=nested.body.statements;
        extra.push(setup([tab,onOpen],tag,nested.parameters[0].name));
      }
      const originalTag='<'+tag+' useTabInfo={useTabInfo} renderFactorySlot={renderFactorySlot}></'+tag+'>';
      must(template.includes(originalTag),tag);
      template=template.replace(originalTag,'<FactoryOutlet request={'+raw(last.expression)+'}/>');
      excludes.add(tag);
    }
    add('FactoryOutlet','../FactoryOutlet.svelte');
  }
  for(const tag of m.imports){
    if(excludes.has(tag))continue;
    if(primitiveComponents.has(tag))add(tag,'../primitives/'+tag+'.svelte');
    else if(/^Icon\w+Regular$/.test(tag))add('{'+tag+'}','../ported/'+primitiveBase+'icons/index.ts');
    else if(sourcePaths.has(tag))add(tag,sourcePaths.get(tag));
    else if(Object.values(names).flat().includes(tag))add(tag,'./'+tag+'.svelte');
    else throw Error('Unknown document component '+tag);
  }
  if(name==='FrontmatterFields') {
    extra.unshift(...['parseFields','nodeText'].map(id=>raw(namedFunction(tree,id))));
    add('{isMap,isNode,isScalar,parseDocument}','yaml');
  }
  const body=setup(statements,name,fn.parameters[0].name)+'\n'+extra.join('\n');
  const used=body+'\n'+template;
  for(const [binding,target] of sourcePaths){
    if((binding==='zoomSurfaceClass' && (name==='PdfBody'||name==='PdfPage')) || (binding==='FIT_WIDTH' && name==='PdfBody'))continue;
    if(!/^[a-z]/.test(binding)&&!/^[_A-Z]+$/.test(binding))continue;
    if(new RegExp('\\b'+binding+'\\b').test(used) && !(name==='ZoomControls'&&binding==='DOCUMENT_ZOOM'))add('{'+binding+'}',target);
  }
  for(const st of tree.statements.filter(ts.isImportDeclaration)){
    const spec=st.moduleSpecifier.text;
    const id=st.importClause?.name?.text;
    if(id && spec.endsWith('.css') && new RegExp('\\b'+id+'\\.').test(used)){
      const path=posix.join(posix.dirname(file),spec);
      add(id,'../ported/'+path);
    }
  }
  for(const [id,path] of [['clsx','clsx'],['untrack','svelte'],['popupRef','../primitives/popup-dom.svelte.js'],['popupDomRef','../primitives/popup-dom.svelte.js'],
    ['nativeControlProps','../primitives/control-dom.js'],['controlRef','../primitives/control-dom.js']]){
    if(new RegExp('\\b'+id+'\\(').test(used))add(id==='clsx'?id:'{'+id+'}',path);
  }
  if(m.helpers.has('primaryClick'))add('{primaryClick}','../primitives/control-dom.js');
  const reexports=tree.statements.filter(st=>ts.isExportDeclaration(st)&&st.moduleSpecifier);
  let moduleScript=moduleSetup?'<script module>\n'+moduleSetup+'\n</script>\n':'';
  if(name==='ImageBody') moduleScript='<script module>\nexport {imageMediaType} from "./image-media.js";\n</script>\n';
  if(name==='ZoomViewport') moduleScript='<script module>\nexport {fitWidthZoom,zoomSurfaceClass} from "./zoom-geometry.js";\n</script>\n';
  if(reexports.length){
    must(name==='TextPreview' && reexports.every(st=>st.moduleSpecifier.text==='./text/lines.ts' && ts.isNamedExports(st.exportClause)), 'view reexports');
    moduleScript='<script module>\n'+reexports.map(st=>'export '+raw(st.exportClause)+' from "./lines.js";').join('\n')+'\n</script>\n';
  }
  return moduleScript+'<script>\n'+[...imports.values()].join('\n')+'\nlet '+props+' = $props();\n'+body+'\n</script>\n\n'+template+'\n';
}

export function documentViews(sources){
  const result=new Map();
  const dismiss=namedFunction(popupTree(dismissSource,sources.get(dismissSource)),'useDismissOnOutsidePointer');
  const call=dismiss.body.statements[0]?.expression;
  must(dismiss.body.statements.length===1 && call && raw(call.expression)==='useEffect' &&
    raw(call.arguments[1]).replace(/\s/g,'')==='[root,open,setOpen,portal]','outside pointer effect');
  result.set(out+'outside-pointer.js','export function observeOutsidePointer('+dismiss.parameters.map(p=>raw(p.name)).join(', ')+') '+raw(call.arguments[0].body)+'\n');
  for(const [file,components] of [...Object.entries(names).map(([f,n])=>[documentBase+f,n]),[pathLabelSource,['PathLabel']],[zoomControlsSource,['ZoomControls']]]){
    const tree=popupTree(file,sources.get(file));
    for(const name of components)result.set(out+name+'.svelte',component(tree,file,name));
  }
  const image=popupTree('ImageBody.tsx',sources.get(documentBase+'image/ImageBody.tsx'));
  const viewport=popupTree('ZoomViewport.tsx',sources.get(documentBase+'zoom/ZoomViewport.tsx'));
  const declarations=(tree,names)=>names.map(id=>{
    const st=tree.statements.find(st=>st.name?.text===id||st.declarationList?.declarations.some(d=>d.name.text===id));
    must(st, id);
    return 'export '+raw(st).replace(/^export /,'');
  }).join('\n');
  result.set(out+'image-media.js',declarations(image,['IMAGE_MEDIA_TYPES','imageMediaType'])+'\n');
  result.set(out+'zoom-geometry.js','import css from "'+original+'zoom/ZoomViewport.module.css";\n'+
    declarations(viewport,['PINCH_SETTLE_DELAY_MS','CONTROLS_HIDE_DELAY_MS','CONTROLS_REVEAL_HEIGHT_PX','pointerAnchor','fitWidthZoom','zoomSurfaceClass'])+'\n');
  result.set(out+'CodeBlock.svelte','<script>\nimport Mounted from "../markdown/Mounted.svelte";\nimport {CodeBlock} from "../markdown/generated/CodeBlock.js";\nlet props=$props();\n</script>\n<Mounted factory={CodeBlock} {props}/>\n');
  return result;
}

export function documentRegistration(sources) {
  const path=documentBase+'index.ts';
  const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const imports={};
  const renderers=new Set();
  const bindings={
    '../defaults.ts':'./preview-defaults.js','./office/index.ts':'./office-plugin.js',
    './SummaryPreview.tsx':'./components.js','./TextTitle.tsx':'./components.js','./TextPreview.tsx':'./components.js',
    './locales.ts':original+'locales.ts','./document/registry.ts':original+'document/registry.ts',
    './image/index.ts':'./image-plugin.js','./code/index.ts':'./code-plugin.js',
    './pdf/index.ts':'./pdf-plugin.js','./excel/index.ts':'./excel-plugin.js','./html/index.ts':'./html-plugin.js',
    './text/index.ts':'./text-plugin.js','./markdown/index.ts':'./markdown-plugin.js',
  };
  for(const name of ['definition','face','rpc','store','document/contract'])bindings['./'+name+'.ts']=modules+name+'.js';
  for(const st of tree.statements.filter(ts.isImportDeclaration)){
    if(st.importClause?.isTypeOnly) continue;
    const spec=st.moduleSpecifier.text;
    const local=st.importClause?.namedBindings?.elements?.[0]?.name.text;
    must(bindings[spec],'plugin import '+spec);
    imports[spec]=bindings[spec];
    if(spec.endsWith('/index.ts') && st.importClause?.namedBindings?.elements?.some(e=>(e.propertyName??e.name).text==='apply'))renderers.add(local);
  }
  const calls=namedFunction(tree,'apply').body.statements
    .filter(st=>ts.isExpressionStatement(st) && ts.isCallExpression(st.expression))
    .map(st=>st.expression.expression.getText(tree));
  for(const renderer of renderers)must(calls.filter(call=>call===renderer).length===1,'document renderer registration '+renderer);
  const barrel=['SummaryPreview','SummaryTitle','TextPreview','TextTitle','MarkdownBody','TextBody','ImageBody','CodeBody','HtmlBody'];
  const result=new Map([[out+'components.js',barrel.map(name=>'export {default as '+name+'} from "./'+name+'.svelte";').join('\n')+'\n'],
    [out+'plugin.js',browserModule(tree,{target:out+'plugin.js',imports})]]);
  const bodies={
    html:{'./HtmlBody.tsx':'./components.js','./locales.ts':modules+'html/locales.js','../rpc.ts':modules+'rpc.js'},
    excel:{'./LazyExcelBody.tsx':'./excel-components.js','./locales.ts':modules+'excel/locales.js'},
    office:{
      '../document/tab-lifetime.ts':modules+'document/tab-lifetime.js','../failure-line.ts':modules+'failure-line.js',
      '../document/contract.ts':modules+'document/contract.js','./locales.ts':original+'office/locales.ts',
      './cache.ts':modules+'office/cache.js','../pdf/index.ts':'./pdf-plugin.js','../pdf/LazyPdfBody.tsx':'./pdf-components.js',
      './OfficeBody.tsx':'./office-components.js','./OfficeFontAction.tsx':'./office-components.js',
      './fallback.ts':original+'office/fallback.ts','./face.ts':modules+'office/face.js','./store.ts':modules+'office/store.js',
    },
    pdf:{'./LazyPdfBody.tsx':'./pdf-components.js','../zoom/ZoomViewport.tsx':'./pdf-components.js',
      '../document/tab-lifetime.ts':modules+'document/tab-lifetime.js','./store.ts':modules+'pdf/store.js','./locales.ts':modules+'pdf/locales.js'},
    text:{'./TextBody.tsx':'./components.js'},
    markdown:{'./MarkdownBody.tsx':'./components.js','./locales.ts':modules+'markdown/locales.js'},
    image:{'./ImageBody.tsx':'./components.js','./locales.ts':modules+'image/locales.js',
      '../document/tab-lifetime.ts':modules+'document/tab-lifetime.js','../zoom/store.ts':modules+'zoom/store.js'},
    code:{'./CodeBody.tsx':'./components.js','./locales.ts':modules+'code/locales.js',
      '@deepseek-ai/dsh-client-ui-primitives/client':'../markdown/generated/code-language.js'},
  };
  result.set(out+'excel-components.js','export {default as LazyExcelBody} from "./LazyExcelBody.svelte";\n');
  result.set(out+'office-components.js','export {default as OfficeBody} from "./OfficeBody.svelte";\nexport {default as OfficeFontAction} from "./OfficeFontAction.svelte";\n');
  result.set(out+'pdf-components.js','export {default as LazyPdfBody} from "./LazyPdfBody.svelte";\nexport {default as ZoomViewport,zoomSurfaceClass} from "./ZoomViewport.svelte";\n');
  for(const [name,imports] of Object.entries(bodies)){
    const file=documentBase+name+'/index.ts';
    const from=ts.createSourceFile(file,sources.get(file).toString(),ts.ScriptTarget.Latest,true);
    const target=out+name+'-plugin.js';
    result.set(target,browserModule(from,{target,imports}));
  }
  return result;
}
