import ts from 'typescript';
import {posix} from 'node:path';
import {parse} from 'yaml';
import {externalStoreCalls,externalStoreRead} from './tsx-external-store.mjs';

export const primitiveBase = 'packages/client/ui-primitives/src/client/';
const md = primitiveBase + 'markdown/';
const client = 'app/src/ported/';
const generated = 'app/src/markdown/generated/';
const codeLanguage = 'packages/util/code-language/src/index.ts';
const labelSource = 'packages/client/ui-chat/src/client/markdown-labels.ts';
export const contextMessageSources=['ContextBody','ContextInjectionRow','SystemPromptRow'].map(name=>'packages/client/ui-chat/src/client/chat/'+name+'.tsx');
const members = [
  'cjkFriendlyStrong.ts', 'mathCompatibility.ts', 'windows-path-destinations.ts', 'local-image-syntax.ts',
  'parse.ts', 'incremental.ts', 'highlight.ts', 'diff-fence.ts', 'useViewportHighlighting.ts',
  'katex.tsx', 'render.tsx', 'MarkdownText.tsx', 'CodeBlock.tsx', 'FenceBlocks.tsx',
].map(name=>md+name);
export const markdownSources = [...members,...contextMessageSources, ...['CodeToolbar.tsx','ReadBlock.tsx','SiteGlyph.tsx','LinkIcon.tsx','icons/shared-artwork.tsx'].map(name=>primitiveBase+name),codeLanguage,labelSource];
export const markdownTarget = path=>[md+'incremental.ts',labelSource].includes(path)?'app/src/client-modules/'+path.replace(/\.ts$/,'.js'):generated+(path===codeLanguage?'code-language':posix.basename(path).replace(/\.tsx?$/, ''))+'.js';
const modules = new Map(markdownSources.map(path=>[path,markdownTarget(path)]));
const widgets = new Set(['Tooltip','HoverCard','DraggableImage','ImagePreview','ImageLightbox','FoldToggle']);

export function lockedDependencyTree({packages,snapshots},npmPackages,label,includeOptional=false) {
  const checked=new Set();
  return function verify(name,version,location) {
    const identity=location+' '+version;
    if(checked.has(identity)) return;
    const exact=version?.split('(')[0];
    const actual=npmPackages[location], expected=packages[name+'@'+exact];
    const tarball=expected?.resolution?.tarball;
    const sameVersion=tarball ? exact===tarball && actual?.resolved===tarball : actual?.version===exact;
    if(!exact || !sameVersion || !actual?.integrity || expected?.resolution?.integrity!==actual.integrity)
      throw Error('Unmatched '+label+' dependency '+location+' expected '+name+'@'+version);
    const snapshot=snapshots[name+'@'+version];
    if(!snapshot) throw Error('Missing '+label+' dependency snapshot '+name+'@'+version);
    checked.add(identity);
    const dependencies=includeOptional?{...snapshot.dependencies,...snapshot.optionalDependencies}:snapshot.dependencies;
    for(const [dep,depVersion] of Object.entries(dependencies??{})) {
      let ancestor=location, child;
      while(true) {
        child=posix.join(ancestor,'node_modules',dep);
        if(npmPackages[child] || !ancestor) break;
        const split=ancestor.lastIndexOf('/node_modules/');
        ancestor=split<0?'':ancestor.slice(0,split);
      }
      verify(dep,depVersion,child);
    }
  };
}

const primitiveImporter=primitiveBase.split('/src/')[0];
export function markdownPins(lockText,npmPackages,owner=primitiveImporter) {
  const lock=parse(lockText);
  const importer=lock.importers[owner];
  const versions={...importer.devDependencies,...importer.optionalDependencies,...importer.dependencies};
  const verify=lockedDependencyTree(lock,npmPackages,'Markdown');
  return spec=>{
    const parts=spec.split('/');
    const name=parts[0].startsWith('@')?parts.slice(0,2).join('/'):parts[0];
    verify(name,versions[name]?.version,'node_modules/'+name);
    return spec;
  };
}

function patchRanges(source, changes) {
  for(const {start,end,value} of changes.sort((a,b)=>b.start-a.start)) source=source.slice(0,start)+value+source.slice(end);
  return source;
}
const options={target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.React,jsxFactory:'element',jsxFragmentFactory:'Fragment',removeComments:true};
const helpers='../elements.svelte.js';
const hookNames=new Set(['useMemo','useCallback','useState','useRef','useId','useSyncExternalStore','useViewportHighlighting','useMarkdownDelegate']);
function lowerMounted(fn,tree,isStore,externalFactory,provideId=false) {
  const param=fn.parameters[0]?.name.getText(tree);
  if(!param || fn.parameters.length!==1 || !fn.body || !ts.isBlock(fn.body)) throw Error('Unsupported Markdown component signature');
  const initial=[], changes=[];
  const ids=new Set();
  function names(n){if(ts.isIdentifier(n))ids.add(n.text);ts.forEachChild(n,names);}
  names(fn);
  let instanceId='instanceId',usesId=false;
  while(ids.has(instanceId))instanceId+='_';
  let seq=0,hasSubscription=false,subscriptions='subscriptionFrame';
  while(ids.has(subscriptions))subscriptions+='_';
  function visit(node) {
    if(ts.isCallExpression(node) && ts.isIdentifier(node.expression) && (hookNames.has(node.expression.text)||isStore(node))) {
      const decl=node.parent;
      if(!ts.isVariableDeclaration(decl) || decl.parent.parent.parent!==fn.body) throw Error('Nested Markdown hook '+node.expression.text);
      const args=node.arguments.map(arg=>arg.getText(tree)), hook=node.expression.text;
      let cell;do{cell='seat'+seq++;}while(ids.has(cell));
      let value;
      if(hook==='useState' && args.length===1) {
        initial.push('const '+cell+' = stateCell('+args[0]+');');
        value=cell+'.read()';
      } else if(hook==='useId' && !args.length) {
        const id=decl.name;
        const original=tree.statements.some(st=>ts.isImportDeclaration(st)&&st.moduleSpecifier.text==='react'&&
          st.importClause?.namedBindings?.elements?.some(b=>!b.isTypeOnly&&!b.propertyName&&b.name.text==='useId'));
        if(!original||!provideId||usesId||!ts.isIdentifier(id))throw Error('Unsupported mounted useId');
        let declaration=false,reference=false;
        function opaque(n){
          if(n!==id&&ts.isIdentifier(n)&&n.text===id.text){
            const expression=n.parent,attr=expression.parent;
            if(!ts.isJsxExpression(expression)||!ts.isJsxAttribute(attr)||attr.initializer!==expression||
              !['id','aria-controls'].includes(attr.name.text))throw Error('Nonopaque mounted useId');
            if(attr.name.text==='id')declaration=true;else reference=true;
          }
          ts.forEachChild(n,opaque);
        }
        opaque(fn.body);
        if(!declaration||!reference)throw Error('Unpaired mounted useId');
        usesId=true;value=instanceId;
      } else if(hook==='useRef' && args.length===1) {
        initial.push('const '+cell+' = {current: '+args[0]+'};');
        value=cell;
      } else if((hook==='useMemo' || hook==='useCallback') && args.length===2 && ts.isArrayLiteralExpression(node.arguments[1])) {
        initial.push('const '+cell+' = memoCell();');
        value=cell+'('+args[1]+', '+(hook==='useCallback'?'() => ':'')+args[0]+')';
      } else if(isStore(node)) {
        hasSubscription=true;
        initial.push('const '+cell+' = '+externalFactory+'();');
        value=externalStoreRead(node,tree,cell,subscriptions);
      } else if(hook==='useViewportHighlighting' && args.length===2) {
        initial.push('const '+cell+' = viewportReader();');
        value=cell+'('+args.join(', ')+')';
      } else if(hook==='useMarkdownDelegate' && !args.length) {
        value='readDelegate()';
      } else throw Error('Unsupported Markdown hook '+node.getText(tree));
      changes.push({start:node.getStart(tree)-fn.body.getStart(tree),end:node.end-fn.body.getStart(tree),value});
      return;
    }
    ts.forEachChild(node,visit);
  }
  visit(fn.body);
  // Reference initializers may read the initial destructured props. A new
  // render reads fresh props, while refs, signals and memo caches stay mounted.
  const body=patchRanges(fn.body.getText(tree),changes);
  const frame=hasSubscription?', '+subscriptions:'';
  return 'mounted(('+param+', readDelegate'+(usesId?', '+instanceId:'')+') => { '+initial.join('\n')+' return ('+param+frame+') => '+body+'; }'+(hasSubscription?', true':'')+')';
}

// This target owns the whole-header toggle used by a settled transcript row.
// Other DisclosureRow modes require their own presentation and input handling.
function checkDisclosureCalls(tree,binding) {
  const names=new Set(['className','icon','chevronClassName','title','collapsedContent','keepContentWhenOpen',
    'open','expandable','expandOnRowClick','onToggle']);
  let count=0;
  function visit(node) {
    if(ts.isIdentifier(node)&&node.text===binding){
      const owner=node.parent;
      if(ts.isImportSpecifier(owner)||ts.isJsxClosingElement(owner))return;
      if(!ts.isJsxOpeningElement(owner)||owner.tagName!==node)throw Error('Unsupported disclosure reference '+binding);
      const props=owner.attributes.properties;
      if(props.some(p=>!ts.isJsxAttribute(p)||!names.has(p.name.text))||
          !['expandOnRowClick','keepContentWhenOpen'].every(k=>props.some(p=>p.name.text===k&&!p.initializer)))
        throw Error('Unsupported disclosure mode '+binding);
      count++;
    }
    ts.forEachChild(node,visit);
  }
  visit(tree);
  if(!count)throw Error('Missing disclosure mount '+binding);
}

export function markdownView(path,raw,checkPin) {
  if(!modules.has(path)) throw Error('Unknown Markdown input '+path);
  return lowerMarkdownView(path,raw,checkPin);
}

// The caller supplies the lexically closed declarations of a mixed input.
export function lowerMarkdownView(path,raw,checkPin,{provideId=false,values=new Map(),controls=new Map()}={}) {
  const source=String(raw), kind=path.endsWith('.tsx')?ts.ScriptKind.TSX:ts.ScriptKind.TS;
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true,kind);
  if(tree.parseDiagnostics.length) throw Error('Invalid Markdown source '+path);
  const changes=[];
  const isStore=externalStoreCalls(tree);
  function hasStore(node){return ts.isCallExpression(node)&&isStore(node)||ts.forEachChild(node,hasStore);}
  let factoryName='externalSnapshot';
  while(source.includes(factoryName))factoryName+='_';
  const add=(node,value)=>changes.push({start:node.getStart(tree),end:node.end,value});
  const relative=target=>{const rel=posix.relative(generated,target);return rel.startsWith('.')?rel:'./'+rel;};
  const lookup=spec=>{
    if(!spec.startsWith('.')) return checkPin(spec);
    const key=posix.join(posix.dirname(path),spec);
    if(modules.has(key)) return relative(modules.get(key));
    if(values.has(key))return relative(values.get(key));
    if(key===primitiveBase+'FileTypeIcon.tsx') return relative(client+primitiveBase+'file-classification.js');
    if(key===primitiveBase+'code-highlighting.ts') return relative(markdownTarget(codeLanguage));
    if(key===primitiveBase+'icons/index.tsx') return relative(client+primitiveBase+'icons/artwork.ts');
    if(/\.module\.css$/.test(spec) || [md+'copy-tex.ts',md+'file-link.ts',primitiveBase+'code-file-types.ts',primitiveBase+'clipboard.ts'].includes(key)) return relative(client+key);
    throw Error('Unknown Markdown import '+path+' '+spec);
  };
  for(const stmt of tree.statements) {
    if(ts.isImportDeclaration(stmt)) {
      const spec=stmt.moduleSpecifier.text, clause=stmt.importClause;
      if(clause?.isTypeOnly || spec==='react' || spec.endsWith('/MarkdownDelegate.tsx')) {add(stmt,'');continue;}
      const names=clause?.namedBindings;
      if(names && ts.isNamedImports(names) && names.elements.every(e=>e.isTypeOnly)) {add(stmt,'');continue;}
      if(spec.startsWith('.') && posix.join(posix.dirname(path),spec)===md+'useViewportHighlighting.ts') {
        add(stmt,"import {viewportReader} from './useViewportHighlighting.js';");continue;
      }
      if(path===primitiveBase+'CodeToolbar.tsx' && spec==='./icons/index.tsx') {
        add(stmt,'const {'+names.elements.map(e=>e.name.text).join(',')+'} = widgetNames;');continue;
      }
      if(controls.has(spec)&&names&&ts.isNamedImports(names)){
        const bindings=names.elements.filter(e=>!e.isTypeOnly),owner=controls.get(spec);
        if(clause.name||!bindings.length||bindings.some(e=>!owner.names.has((e.propertyName??e.name).text)))throw Error('Unproven Svelte control '+path);
        let prefix='MountedControl_';
        while(source.includes(prefix))prefix+='_';
        add(stmt,'import { '+bindings.map(e=>(e.propertyName??e.name).text+' as '+prefix+e.name.text).join(', ')+' } from '+
          JSON.stringify(relative(owner.target))+';\n'+bindings.map(e=>'const '+e.name.text+' = svelteControl('+prefix+e.name.text+');').join('\n'));
        continue;
      }
      if(spec==='@deepseek-ai/dsh-client-ui-primitives/client' && names && ts.isNamedImports(names)){
        const bindings=names.elements.filter(e=>!e.isTypeOnly);
        const supported=new Set(['StateDot','JsonBlock','DisclosureRow','IconBrowseOutlineRegular','IconContextInjectionOutlineRegular','ReferenceIconRegular']);
        if(!bindings.length||bindings.some(e=>!supported.has((e.propertyName??e.name).text)))
          throw Error('Unmapped presentation control '+path);
        for(const e of bindings)if((e.propertyName??e.name).text==='DisclosureRow')checkDisclosureCalls(tree,e.name.text);
        add(stmt,bindings.map(e=>'const '+e.name.text+' = widgetNames.'+(e.propertyName??e.name).text+';').join('\n'));
        continue;
      }
      if(names && ts.isNamedImports(names) && names.elements.length===1 && widgets.has(names.elements[0].name.text)) {
        add(stmt,'const '+names.elements[0].name.text+' = widgetNames.'+names.elements[0].name.text+';');continue;
      }
      add(stmt.moduleSpecifier,JSON.stringify(lookup(spec)));
    } else if(path===md+'useViewportHighlighting.ts' && ts.isFunctionDeclaration(stmt) && stmt.name?.text==='useViewportHighlighting') {
      add(stmt,'export function viewportReader() { return observeOnce(supportsHighlighting, (el, activate) => highlightViewport.observe(el, activate)); }');
    } else if(ts.isFunctionDeclaration(stmt) && stmt.body && (hasStore(stmt.body)||/\buse(?:MarkdownDelegate|Ref|State|Id|ViewportHighlighting|Memo|Callback)\s*(?:<|\()/.test(stmt.body.getText(tree)))) {
      const prefix=stmt.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)?'export ':'';
      add(stmt,prefix+'const '+stmt.name.text+' = '+lowerMounted(stmt,tree,isStore,factoryName,provideId)+';');
    } else if(path===md+'MarkdownText.tsx' && ts.isVariableStatement(stmt) && stmt.declarationList.declarations[0].name.getText(tree)==='MarkdownText') {
      const fn=stmt.declarationList.declarations[0].initializer?.arguments?.[0];
      if(!fn || !ts.isFunctionExpression(fn)) throw Error('Missing MarkdownText render');
      const lowered=lowerMounted(fn,tree,isStore,factoryName);
      if(!lowered.includes('event.nativeEvent, event.currentTarget')) throw Error('Unknown Markdown copy event');
      add(stmt,'export const MarkdownText = '+lowered.replace('event.nativeEvent, event.currentTarget','event, event.currentTarget')+';');
    } else if(ts.isVariableStatement(stmt)&&stmt.declarationList.declarations.length===1){
      const decl=stmt.declarationList.declarations[0],init=decl.initializer;
      const memo=tree.statements.find(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text==='react')?.importClause?.namedBindings;
      const binding=memo?.elements?.find(e=>!e.isTypeOnly&&(e.propertyName??e.name).text==='memo');
      if(!binding||!init||!ts.isCallExpression(init)||init.expression.text!==binding.name.text)continue;
      const fn=init.arguments[0];
      if(init.arguments.length!==1||!fn||!ts.isFunctionExpression(fn)||fn.name?.text!==decl.name.text||fn.parameters.length!==1||
        fn.body.statements.length!==1||!ts.isReturnStatement(fn.body.statements[0]))throw Error('Unproven memo wrapper '+path);
      const result=fn.body.statements[0].expression;
      if(!result||!ts.isJsxSelfClosingElement(result)||result.attributes.properties.some(a=>!ts.isJsxAttribute(a)||
        !a.initializer||!ts.isJsxExpression(a.initializer)||!a.initializer.expression||
        !/^[a-zA-Z_$][\w$]*(?:\.[a-zA-Z_$][\w$]*)*(?: === true)?$/.test(a.initializer.expression.getText(tree))))
        throw Error('Unproven memo child props '+path);
      const prefix=stmt.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)?'export ':'';
      add(stmt,prefix+fn.getText(tree));
    }
  }
  const transpiled=ts.transpileModule(patchRanges(source,changes),{compilerOptions:options,fileName:path,reportDiagnostics:true});
  if(transpiled.diagnostics?.some(d=>d.category===ts.DiagnosticCategory.Error)) throw Error('Invalid lowered Markdown module '+path);
  let js=transpiled.outputText;
  if(path===md+'render.tsx') {
    // A missing file route in the packaged renderer can yield an owned byte
    // source. Existing URL and explicit path-image owners keep their precedence.
    const start=js.indexOf('const MarkdownFileLink = mounted(');
    const end=js.indexOf('const anchor =',start);
    const original='const src = resolved === undefined ? undefined : freshImageUrl(resolved, load);';
    const beforeAnchor=js.slice(start,end);
    if(start<0 || end<start || !beforeAnchor.includes('const resolved = preview?.resolve(file.path);') ||
      !beforeAnchor.includes(original)) throw Error('Changed Markdown file hover source');
    js='import {sessionHoverSource} from "../session-image-hover.js";\n'+js.slice(0,start)+
      beforeAnchor.replace(original,'const src = resolved === undefined ? sessionHoverSource(preview, file.path) : freshImageUrl(resolved, load);')+
      js.slice(end);
    const inline='const src = resolved === undefined ? imageSource(destination, pathImages, load) : freshImageUrl(resolved, load);';
    const props='{ src, alt, destination, preview }';
    const loaded=js.indexOf('const LoadedMarkdownImage = mounted(');
    const next=js.indexOf('function referenceSuffix(',loaded);
    const body=js.slice(loaded,next);
    const drag='element(DraggableImage, { fileDrag: preview.fileDrag, ...imageProps,';
    const decodeError='onError: () => { setFailed(true); }';
    if(!js.includes(inline) || loaded<0 || next<loaded || body.split(props).length!==3 ||
      !body.includes(drag) || !body.includes(decodeError)) throw Error('Changed inline Markdown image boundary');
    js=js.slice(0,loaded).replace(inline,'const src = resolved === undefined ? imageSource(destination, pathImages, load) ?? '+
      '(file !== undefined && pathImages === undefined ? sessionHoverSource(fileImages, file.path) : undefined) : freshImageUrl(resolved, load);')+
      body.replaceAll(props,'{ src, alt, destination, preview, original, onSourceError }').replace(drag,drag+' original,')
        .replace(decodeError,'onError: () => { setFailed(true); onSourceError?.(); }')+js.slice(next);
  }
  // Only the value returned by the pinned Shiki highlighter enters this seat.
  if(path===md+'CodeBlock.tsx') {
    const sink='element("div", { dangerouslySetInnerHTML: { __html: html } })';
    if(!js.includes(sink) || !js.includes('highlightToHtml(trimmed, lang)')) throw Error('Changed highlighter HTML contract');
    js=js.replace(sink,'highlightedCode(html)');
  }
  const parsed=ts.createSourceFile('view.js',js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  function check(node) {
    if(ts.isCallExpression(node) && node.expression.kind===ts.SyntaxKind.ImportKeyword) {
      const spec=node.arguments[0];
      if(!ts.isStringLiteral(spec) || !spec.text.startsWith('@shikijs/langs/')) throw Error('Unexpected lazy Markdown dependency');
      checkPin(spec.text);
    }
    if(ts.isCallExpression(node) && ts.isIdentifier(node.expression) && (hookNames.has(node.expression.text) || ['useEffect','useLayoutEffect'].includes(node.expression.text))) throw Error('Unlowered Markdown hook '+node.expression.text);
    if(ts.isIdentifier(node) && node.text==='dangerouslySetInnerHTML') throw Error('Unrecognized raw HTML source');
    ts.forEachChild(node,check);
  }
  check(parsed);
  const names=['element','Fragment','createElement','mounted','memoCell','stateCell','observeOnce','highlightedCode','widgetNames','svelteControl'].filter(name=>new RegExp('\\b'+name+'\\b').test(js));
  return (hasStore(tree)?'import {externalSnapshot'+(factoryName==='externalSnapshot'?'':' as '+factoryName)+'} from "../../external-snapshot.svelte.js";\n':'')
    +(names.length?'import { '+names.join(', ')+' } from '+JSON.stringify(helpers)+';\n':'')+js;
}


export const corpusPath='packages/client/ui-primitives/tests/markdown-dom-parity.client.spec.tsx';
export function markdownCorpus(raw) {
  const tree=ts.createSourceFile(corpusPath,String(raw),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const wanted=new Set(['serialize','serializeChildren','CORPUS']);
  const parts=[];
  for(const node of tree.statements) {
    const name=ts.isFunctionDeclaration(node)?node.name?.text:
      ts.isVariableStatement(node)?node.declarationList.declarations[0]?.name?.getText(tree):undefined;
    if(wanted.delete(name)) parts.push(node.getText(tree));
  }
  if(wanted.size) throw Error('Missing upstream Markdown DOM fixture declarations');
  return ts.transpileModule(parts.join('\n')+'\nexport {serialize,CORPUS};',{compilerOptions:options}).outputText;
}
