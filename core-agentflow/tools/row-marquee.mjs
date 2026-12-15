import ts from 'typescript';
import {browserDeclarations} from './browser-declarations.mjs';
import {popupTree,popupBody,namedFunction} from './popup-hooks.mjs';
import {popupMarkup,renderValue} from './popup-markup.mjs';

const dir='app/src/primitives/';
const primitive='packages/client/ui-primitives/src/client/Marquee.tsx';
const rows='packages/client/ui-workspace/src/client/rows/Rows.tsx';
export const rowMarqueeSources=[primitive,rows];
export const rowMarqueeTargets=path=>(path===primitive?['marquee.svelte.js','MarqueeText.svelte','MarqueeText.svelte.d.ts','marquee.js','marquee.d.ts']:path===rows?['MarqueeRow.svelte']:[]).map(name=>dir+name);
const assert=(value,why)=>{if(!value)throw Error('Unsupported marquee '+why);};
function eachNode(root,read) {
  read(root);
  ts.forEachChild(root,n=>eachNode(n,read));
}
function linkedProps(tree,control) {
  const entry=namedFunction(tree,'SessionNodeItem');
  const found=[];
  eachNode(entry,n=>{
    if (ts.isVariableDeclaration(n) && n.initializer && ts.isCallExpression(n.initializer)
      && n.initializer.expression.getText(tree)==='useHoverMarquee') found.push(n);
  });
  assert(found.length===1,'session hook owner');
  const owner=found[0], [ref, opts]=owner.initializer.arguments;
  assert(ts.isIdentifier(ref) && ts.isObjectLiteralExpression(opts) && opts.properties.length===1 &&
    ts.isPropertyAssignment(opts.properties[0]) && opts.properties[0].name.getText()==='hold' &&
    opts.properties[0].initializer.getText()==='menuOpen','menu hold and text ref');
  let row,forwarded;
  eachNode(entry,n=>{
    if(!ts.isJsxOpeningElement(n))return;
    const attrs=n.attributes.properties;
    if(n.tagName.getText()===control && attrs.some(p=>ts.isJsxAttribute(p)&&p.name.getText()==='ref'&&p.initializer?.expression?.getText()===ref.text))forwarded=n;
    const handlers=attrs.filter(p=>ts.isJsxAttribute(p)&&p.initializer?.expression &&
      ts.isPropertyAccessExpression(p.initializer.expression)&&p.initializer.expression.expression.getText()===owner.name.getText());
    if(!handlers.length)return;
    assert(!row && n.tagName.getText()==='div' && handlers.length===2 &&
      handlers.every(p=>p.name.getText()===p.initializer.expression.name.text) &&
      handlers.map(p=>p.name.getText()).join()==='onPointerEnter,onPointerLeave','row pointer handlers');
    row=n;
  });
  assert(row&&forwarded&&forwarded.pos>row.end&&forwarded.end<row.parent.end,'row text owner');
  return '<script>\n  import {useHoverMarquee} from "./marquee.svelte.js";\n  import {nativeControlProps} from "./control-dom.js";\n'+
    '  let {children,hold=false}=$props();\n  const ref={current:null};\n  const handlers=nativeControlProps(useHoverMarquee(ref,{get hold(){return hold;}}));\n'+
    '</script>\n{@render children(ref,handlers)}\n';
}
export function rowMarqueeFiles(sources) {
  const raw=sources.get(primitive).toString();
  const tree=popupTree(primitive,raw),typed=ts.createSourceFile(primitive,raw,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const pieces=tree.statements.filter(s=>ts.isImportDeclaration(s));
  const react=pieces.find(s=>s.moduleSpecifier.text==='react');
  assert(react?.importClause.namedBindings.elements.map(b=>b.getText(tree)).join()==='forwardRef,useCallback,useEffect,useMemo,useRef','React bindings');
  const css=pieces.find(s=>s.importClause?.name?.text==='css'),clsx=pieces.find(s=>s.importClause?.name?.text==='clsx');
  assert(css?.moduleSpecifier.text==='./Marquee.module.css' && clsx?.moduleSpecifier.text==='clsx','styles and class owner');
  const valueNames=[];
  for(const st of tree.statements){
    if(ts.isImportDeclaration(st)){assert([css,clsx,react].includes(st),'unowned runtime import');continue;}
    if(ts.isFunctionDeclaration(st))valueNames.push(st.name?.text);
    else if(ts.isVariableStatement(st)&&st.declarationList.flags&ts.NodeFlags.Const&&st.declarationList.declarations.length===1)
      valueNames.push(st.declarationList.declarations[0].name.text);
    else assert(false,'module initialization');
  }
  assert(valueNames.join()==='MIN_REVEAL_PX,PX_PER_MS,travel,rest,useHoverMarquee,MarqueeText','module values');
  assert(typed.statements.filter(s=>s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword))
    .map(s=>s.name?.text??s.declarationList?.declarations[0]?.name.text).join()===
    'HoverMarquee,HoverMarqueeOptions,useHoverMarquee,MarqueeTextProps,MarqueeText','export surface');
  const hook=namedFunction(tree,'useHoverMarquee'), last=hook.body.statements.at(-1);
  const arg=hook.parameters[1], binding=arg?.name.elements?.[0];
  assert(hook.parameters[0].name.text==='text' && arg.name.elements.length===1 && binding.name.text==='hold' &&
    binding.initializer?.kind===ts.SyntaxKind.FalseKeyword && arg.initializer?.getText()==='{}','hook arguments');
  const memo=last.expression;
  assert(ts.isReturnStatement(last)&&ts.isCallExpression(memo)&&memo.expression.getText()==='useMemo' &&
    ts.isArrowFunction(memo.arguments[0]) && memo.arguments[1]?.getText()==='[sync]','stable pointer callbacks');
  const body=popupBody(hook,{inHook:true,callbackDeps:['text']});
  const helpers=browserDeclarations(typed,{declarations:['MIN_REVEAL_PX','PX_PER_MS','travel','rest'],exports:[]});
  const hookJs='import {untrack} from "svelte";\nimport {popupRef} from "./popup-dom.svelte.js";\n'+helpers+
    '\nexport function useHoverMarquee(text,options={}) {\nconst hold=$derived.by(()=>{const {hold=false}=options;return hold;});\n'+body+
    '\nreturn ('+memo.arguments[0].getText()+')();\n}\n';
  const declarations=tree.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]);
  const wrapper=declarations.find(d=>d.name.text==='MarqueeText')?.initializer;
  assert(wrapper&&ts.isCallExpression(wrapper)&&wrapper.expression.getText()==='forwardRef'&&wrapper.arguments.length===1,'forwarded component');
  const fn=wrapper.arguments[0];
  assert(ts.isFunctionExpression(fn) && fn.parameters.length===2 && fn.name?.text==='MarqueeText' &&
    fn.parameters[0].name.elements?.map(b=>b.getText()).join()==='className,children,...attributes' &&
    fn.parameters[1].name.text==='ref' && fn.body.statements.length===1 && ts.isReturnStatement(fn.body.statements[0]),'forwarded span props');
  const markup=popupMarkup('MarqueeText',{}, {nativeTags:new Set(['span']),callbackRefs:new Set(['ref'])});
  const html=markup.render(fn.body.statements[0].expression);
  assert(!markup.imports.size,'span content');
  // A Tooltip anchor: React clones the element with its ref; the port passes its anchor action as attach={attach}.
  const refAttach='{@attach controlRef(ref)}';
  assert(html.split(refAttach).length===2,'outer span ref');
  const anchored=html.replace(refAttach,refAttach+' {@attach controlAction(attach)}');
  const svelte='<script>\nimport clsx from "clsx";\nimport css from "../ported/packages/client/ui-primitives/src/client/Marquee.module.css";\n'+
    'import {controlAction,controlRef,nativeControlProps'+(markup.helpers.has('primaryClick')?',primaryClick':'')+'} from "./control-dom.js";\n'+
    '// attach: an action on the outer span, as Button takes it (a Tooltip anchor: React clones the element with its ref).\n'+
    'let {className,children,ref,attach,...attributes}=$props();\n</script>\n'+renderValue+'\n'+anchored+'\n';
  const interfaces=typed.statements.filter(ts.isInterfaceDeclaration).map(s=>s.getText(typed)).join('\n');
  const alias=typed.statements.find(ts.isTypeAliasDeclaration);
  const signature=typed.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text==='useHoverMarquee');
  assert(alias?.name.text==='MarqueeTextProps' && alias.type.getText()==='HTMLAttributes<HTMLSpanElement>' &&
    signature.parameters[0].type.getText()==='RefObject<HTMLElement | null>' && signature.parameters[1].type.getText()==='HoverMarqueeOptions' &&
    signature.type.getText()==='HoverMarquee','public source types');
  const componentTypes='import type {Component,Snippet} from "svelte";\nimport type {HTMLAttributes} from "svelte/elements";\n'+
    'import type {Action} from "svelte/action";\n'+
    'type Content=Snippet|string|number|bigint|boolean|null|undefined|Iterable<Content>|PromiseLike<Content>;\n'+
    'export type MarqueeTextProps=Omit<HTMLAttributes<HTMLSpanElement>,"children"> & {className?:string;children?:Content;ref?:{current:HTMLSpanElement|null}|((element:HTMLSpanElement|null)=>void|(()=>void));\n'+
    '  /** An action applied to the outer span: a Tooltip passes its anchor action here (attach={attach}). */\n'+
    '  attach?:Action<HTMLSpanElement>};\n'+
    'declare const component:Component<MarqueeTextProps>;\nexport default component;\n';
  const facade='export {default as MarqueeText} from "./MarqueeText.svelte";\n';
  const rowTree=popupTree(rows,sources.get(rows));
  const contents=[hookJs,svelte,componentTypes,facade+'export {useHoverMarquee} from "./marquee.svelte.js";\n',
    facade+'export type {MarqueeTextProps} from "./MarqueeText.svelte";\n'+interfaces+
    '\nexport declare function useHoverMarquee(text:{readonly current:HTMLElement|null},options?:HoverMarqueeOptions):HoverMarquee;\n',
    linkedProps(rowTree,'MarqueeText')];
  return new Map(rowMarqueeSources.flatMap(rowMarqueeTargets).map((p,i)=>[p,contents[i]]));
}
