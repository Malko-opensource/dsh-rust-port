import ts from 'typescript';
import {popupBody,popupTree,namedFunction,raw,unwrap,containsJsx} from './popup-hooks.mjs';

const base='apps/desktop/';
const component=base+'src/client/WelcomePage.tsx', entry=base+'src/client/welcome.tsx';
const html=base+'renderer/welcome.html', styles=base+'renderer/welcome.css';
const material=base+'renderer/assets/window-material.css', brand=base+'renderer/assets/welcome-brand.svg';
const suite=base+'tests/welcome-renderer.client.spec.tsx', out='app/src/welcome/';
const apiSource=base+'src/welcome-api.ts', localeSource=base+'src/locale.ts', eventSource='packages/client/product-analytics/src/events.ts';
const expectations=['en','zh-CN'].flatMap(locale=>['','-api-key','-expired','-timeout','-waiting']
  .map(phase=>base+'tests/expected/welcome/'+locale+phase+'.expected.txt'));
export const desktopWelcomeUiSources=[component,entry,html,styles,material,brand,suite,apiSource,localeSource,eventSource,...expectations];

function substitute(text,from,to) {
  if (text.split(from).length!==2) throw Error('Unreviewed Welcome source near '+from.slice(0,64));
  return text.replace(from,()=>to);
}
function projectMarkup(original,depth=0) {
  const node=unwrap(original);
  if(ts.isJsxFragment(node))return node.children.map(child=>projectMarkup(child,depth)).filter(Boolean).join('\n');
  if(ts.isJsxText(node))return node.text.trim()?node.text:'';
  if(ts.isJsxExpression(node))return node.expression?projectMarkup(node.expression,depth):'';
  if(ts.isBinaryExpression(node)&&node.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken && containsJsx(node.right))
    return '{#if '+raw(node.left)+'}'+projectMarkup(node.right,depth)+'{/if}';
  if(!ts.isJsxElement(node)&&!ts.isJsxSelfClosingElement(node)) {
    if (containsJsx(node)) throw Error('Unreviewed Welcome JSX '+raw(node));
    return '{'+raw(node)+'}';
  }
  const opening=ts.isJsxElement(node)?node.openingElement:node, tag=raw(opening.tagName);
  const native=/^[a-z]/.test(tag);
  if (!native && !['Toast','StateDot'].includes(tag)) throw Error('Unreviewed Welcome component '+tag);
  const attrs=opening.attributes.properties.map(attr=>{
    if(!ts.isJsxAttribute(attr))throw Error('Unreviewed Welcome attribute spread');
    const name=raw(attr.name), value=attr.initializer;
    if(name==='ref')return 'bind:this={'+raw(value.expression)+'.current}';
    if(tag==='img' && name==='src'){
      if(!ts.isStringLiteral(value)||value.text!=='assets/welcome-brand.svg')throw Error('Unreviewed welcome brand');
      return 'src={brand}';
    }
    const spelling={className:'class',htmlFor:'for',autoComplete:'autocomplete',autoCapitalize:'autocapitalize',spellCheck:'spellcheck',
      noValidate:'novalidate',onSubmit:'onsubmit',onChange:'oninput',onClick:'onclick'};
    const attribute=native?(spelling[name]??name):name;
    if(!value)return attribute;
    return attribute+'='+(ts.isStringLiteral(value)?JSON.stringify(value.text):'{'+raw(value.expression)+'}');
  });
  const start='<'+[tag,...attrs].join(' ');
  if(['img','input'].includes(tag))return start+' />';
  const children=ts.isJsxElement(node)?node.children.map(child=>projectMarkup(child,depth+1)).filter(Boolean):[];
  let content=children.join('');
  if(children.length && ['main','form','header','section','div'].includes(tag)) {
    const indent='  '.repeat(depth);
    content='\n'+children.map(child=>indent+'  '+child).join('\n')+'\n'+indent;
  }
  return start+'>'+content+'</'+tag+'>';
}
function welcomeView(source) {
  const fn=namedFunction(popupTree(component,source),'Welcome');
  const statements=fn.body.statements, functions=statements.filter(ts.isFunctionDeclaration);
  const messages=statements[0].declarationList?.declarations[0];
  if (!messages || messages.initializer?.getText()!=='api' || messages.name.elements?.[0]?.propertyName?.text!=='messages') throw Error('Unreviewed Welcome API binding');
  const skeleton={name:fn.name,body:{statements:statements.filter(node=>!ts.isFunctionDeclaration(node))}};
  const script=popupBody(skeleton,{bindings:{[raw(messages.name)]:()=> 'let m = $derived(api.messages);'}});
  const result=statements.at(-1);
  if (!ts.isReturnStatement(result)) throw Error('Missing Welcome render');
  return ['<script>','import {untrack} from "svelte";','import {popupRef} from "../primitives/popup-dom.svelte.js";',
    'import Toast from "../primitives/Toast.svelte";','import StateDot from "../primitives/StateDot.svelte";',
    'import brand from "./assets/welcome-brand.svg?no-inline";','let {api} = $props();',
    script,...functions.map(raw),'</script>',projectMarkup(result.expression),''].join('\n');
}

function welcomeEntry(source) {
  let text=source.toString();
  for (const file of ['design-platform.css','gradient-shadow-text.css']) text=substitute(text,
    "'@deepseek-ai/dsh-client-ui-theme/src/styles/"+file+"'","'../ported/packages/client/ui-theme/src/styles/"+file+"'");
  text=substitute(text,"import { createRoot } from 'react-dom/client'","import { mount, unmount, flushSync } from 'svelte'");
  text=substitute(text,"import { flushSync } from 'react-dom'", "import '../shell/shell-theme.js'");
  text=substitute(text,"import { Welcome } from './WelcomePage.tsx'", "import Welcome from './WelcomePage.svelte'\nimport './welcome.css'\nimport '../welcome-window.css'");
  text=substitute(text,"import type { WelcomeApi } from '../welcome-api.ts'",'');
  text=substitute(text,"'desktop welcome: missing React root'","'desktop welcome: missing root'");
  text=substitute(text,"const root = createRoot(container)\nflushSync(() => { root.render(<Welcome api={window.dshWelcome} />) })\nwindow.addEventListener('pagehide', () => { root.unmount() }, { once: true })",`const root = flushSync(() => mount(Welcome,{target:container,props:{api:window.dshWelcome}}))
let retired = false
function retire() {
  if (retired) return
  retired = true
  window.removeEventListener('pagehide',retire)
  return unmount(root)
}
window.addEventListener('pagehide',retire,{once:true})
if (import.meta.hot) import.meta.hot.dispose(retire)`);
  return ts.transpileModule(text,{fileName:entry,compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,removeComments:true}}).outputText;
}
function welcomeHtml(source) {
  let page=source.toString();
  page=substitute(page,"font-src 'self'; img-src 'self';", "font-src 'self'; img-src 'self'; connect-src ipc: http://ipc.localhost;");
  page=substitute(page,'href="../lib/welcome/brand-font.css"','href="/src/ported/packages/client/ui-theme/src/styles/brand-font.css"');
  page=substitute(page,'    <link rel="stylesheet" href="../lib/welcome/welcome.css">\n    <link rel="stylesheet" href="welcome.css">\n','');
  page=substitute(page,'<script src="../lib/welcome/welcome.js" defer></script>','<script type="module" src="/src/welcome/welcome.js"></script>');
  return substitute(page,'    <script src="shell-theme.js"></script>\n','');
}
function welcomeRegression(source) {
  let text=source.toString();
  text=substitute(text,"import { act, cleanup, fireEvent, render, screen } from '@testing-library/react'",
    "import {act,cleanup,fireEvent,render,screen} from './desktop-welcome-harness.js'\nimport brand from '../../app/src/welcome/assets/welcome-brand.svg?no-inline'");
  text=substitute(text,"import { Welcome } from '../src/client/WelcomePage.tsx'","import Welcome from '../../app/src/welcome/WelcomePage.svelte'");
  text=substitute(text,"import { afterEach, describe, expect, it, vi } from 'vitest'","import {afterEach,describe,expect,it as spec,vi} from 'vitest'\nconst it=spec.runIf(process.platform==='win32')");
  text=substitute(text,"from '../src/locale.ts'","from '../../upstream/adapters/apps/desktop/src/locale.ts'");
  text=substitute(text,"'../renderer/welcome.html'","'../../app/welcome.html'");
  text=substitute(text,'render(<Welcome api={api} />)','render(Welcome,{api})');
  text=substitute(text,"toBe('assets/welcome-brand.svg')","toBe(brand)");
  return ts.transpileModule(text,{fileName:suite,compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
}
function welcomeTypes(sources) {
  const tree=p=>ts.createSourceFile(p,sources.get(p).toString(),ts.ScriptTarget.Latest,true);
  const get=(doc,name)=>{
    const node=doc.statements.find(node=>node.name?.text===name);
    if (!node) throw Error('Missing Welcome declaration '+name);
    return node;
  };
  const api=tree(apiSource),locale=tree(localeSource),events=tree(eventSource);
  const eventNames=get(api,'WelcomeEventName').type.types.map(node=>node.literal.text);
  const eventMap=get(events,'ProductEventMap').members.filter(member=>eventNames.includes(member.name.text));
  if(eventMap.length!==eventNames.length) throw Error('Incomplete Welcome event types');
  const en=locale.statements.filter(ts.isVariableStatement).flatMap(statement=>[...statement.declarationList.declarations])
    .find(declaration=>declaration.name.text==='en')?.initializer?.expression;
  const message=get(locale,'DesktopMessages').getText(locale);
  if(!en||!ts.isObjectLiteralExpression(en)||!message.includes('[Key in keyof typeof en]: string'))throw Error('Unreviewed Welcome locale keys');
  const keys=en.properties.map(property=>{
    if(!ts.isPropertyAssignment(property)||!ts.isIdentifier(property.name))throw Error('Unreviewed English dictionary field');
    return JSON.stringify(property.name.text);
  });
  const declarations=[
    "import type {AccountView,SignInAttemptId} from '../gateway/declarations/packages/account/deepseek-account/src/types.js';",
    message.replace('keyof typeof en',keys.join(' | ')),
    get(locale,'DesktopLocale').getText(locale),'interface ProductEventMap {',...eventMap.map(member=>member.getText(events)),'}',
    ...['WelcomeSaveResult','WelcomeNotice','WelcomeEventName','WelcomeOperations','WelcomeApi'].map(name=>get(api,name).getText(api)),
  ].join('\n');
  function emit(path,body) {
    const result=ts.transpileDeclaration(body,{fileName:path,reportDiagnostics:true,compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}});
    if(result.diagnostics?.length)throw Error('Unresolved Welcome declaration '+path);
    return result.outputText;
  }
  const win=tree(entry).statements.find(ts.isModuleDeclaration);
  if(win?.name.text!=='global'||!win.getText().includes('dshWelcome: WelcomeApi'))throw Error('Missing isolated Welcome API');
  const props=get(tree(component),'Welcome').parameters[0].type.getText();
  return [
    [out+'types.d.ts',emit(apiSource,declarations)],
    [out+'welcome.d.ts',emit(entry,"import type {WelcomeApi} from './types.js'\n"+win.getText())],
    [out+'WelcomePage.svelte.d.ts',"import type {Component} from 'svelte';\nimport type {WelcomeApi} from './types.js';\ndeclare const Welcome: Component<"+props+">;\nexport default Welcome;\n"],
  ];
}
export function desktopWelcomeUiFiles(sources) {
  const get=path=>sources.get(path);
  return new Map([
    ...welcomeTypes(sources),
    [out+'WelcomePage.svelte',welcomeView(get(component))],[out+'welcome.js',welcomeEntry(get(entry))],['app/welcome.html',welcomeHtml(get(html))],
    [out+'welcome.css',get(styles).toString()],[out+'assets/window-material.css',get(material).toString()],[out+'assets/welcome-brand.svg',get(brand).toString()],
    ['tools/ui-test/desktop-welcome-renderer.test.js',welcomeRegression(get(suite))],
    ...expectations.map(path=>['tools/ui-test/expected/welcome/'+path.split('/').at(-1),get(path).toString()]),
  ]);
}
