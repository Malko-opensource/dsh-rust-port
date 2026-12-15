import ts from 'typescript';
import {popupTree} from './popup-hooks.mjs';

const src = 'packages/experimental/client-ui-stats/src/client/';
const imports = {
  './stats-aggregate.ts':'./stats-aggregate.js',
  './stats-usage.ts':'../client-modules/'+src+'stats-usage.js',
  './stats-totals.ts':'../client-modules/'+src+'stats-totals.js',
  './stats.module.css':'../ported/'+src+'stats.module.css',
  './StatsTable.tsx':'./table.js',
  './SegmentedControl.module.css':'../ported/packages/client/ui-primitives/src/client/SegmentedControl.module.css',
  clsx:'clsx',
};
export const segmentSource = 'packages/client/ui-primitives/src/client/SegmentedControl.tsx';
const raw = n => n.getText();
const isCall = (node, name) => ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === name;
function elementTree(expr) {
  const options = {target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.React,
    jsxFactory:'element',jsxFragmentFactory:'Fragment',removeComments:true};
  const js = ts.transpileModule('function draw(){return '+raw(expr)+';}',{fileName:'draw.tsx',compilerOptions:options}).outputText;
  return raw(ts.createSourceFile('draw.js',js,options.target,true,ts.ScriptKind.JS).statements.find(ts.isFunctionDeclaration).body.statements[0].expression);
}
// Convert state and ref allocation once per Svelte instance. Each commit effect
// compares its original explicit dependencies; cleanup captures the old values.
export function statisticsView(path, bytes, name) {
  const tree = popupTree(path,bytes);
  const lines = ['<script>','import {untrack} from "svelte";','import Nodes from "../markdown/Nodes.svelte";',
    'import {element,Fragment,svelteControl} from "../markdown/elements.svelte.js";'];
  let fn;
  const fail = node => {throw Error('Unmapped Statistics lifecycle '+name+' '+raw(node).slice(0,110));};
  for (const st of tree.statements) {
    if (ts.isImportDeclaration(st)) {
      const spec = st.moduleSpecifier.text;
      if (spec === 'react') continue;
      if (spec === '@deepseek-ai/dsh-client-ui-primitives/client') {
        if (st.importClause?.namedBindings?.elements.map(e=>e.name.text).join() !== 'SegmentedControl,Switch') fail(st);
        lines.push('import Segments from "./SegmentedControl.svelte";','import Toggle from "../primitives/Switch.svelte";',
          'const SegmentedControl=svelteControl(Segments), Switch=svelteControl(Toggle);');
      } else {
        if (!Object.hasOwn(imports,spec)) fail(st);
        lines.push('import '+raw(st.importClause)+' from '+JSON.stringify(imports[spec])+';');
      }
    } else if (ts.isFunctionDeclaration(st) && st.name?.text===name) fn=st;
    else if (ts.isFunctionDeclaration(st) || ts.isVariableStatement(st)) lines.push(raw(st));
    else fail(st);
  }
  if (!fn || fn.parameters.length!==1) throw Error('Missing '+name);
  const stmts = [...fn.body.statements];
  const param = fn.parameters[0].name;
  if (ts.isObjectBindingPattern(param)) lines.push('let '+raw(param)+'=$props();');
  else {
    const first = stmts.shift()?.declarationList?.declarations?.[0];
    if (!first || !ts.isObjectBindingPattern(first.name) || raw(first.initializer)!==raw(param)) fail(fn);
    lines.push('let '+raw(first.name)+'=$props();');
  }
  let effectId = 0;
  for (let i=0;i<stmts.length;i++) {
    const st=stmts[i];
    if (ts.isVariableStatement(st) && st.declarationList.declarations.length===1) {
      const d=st.declarationList.declarations[0], init=d.initializer;
      if (!init) fail(st);
      if (isCall(init,'useState')) {
        const [state,setter] = d.name.elements ?? [];
        if (!state || !setter || init.arguments.length!==1) fail(st);
        const arg=init.arguments[0];
        lines.push('let '+raw(state)+'=$state.raw(untrack(()=>'+(ts.isArrowFunction(arg)?'('+raw(arg)+')()':raw(arg))+'));',
          'const '+raw(setter)+'=next=>{'+raw(state)+'=typeof next==="function"?next('+raw(state)+'):next;};');
      } else if (isCall(init,'useRef') && init.arguments.length===1) {
        lines.push('const '+raw(d.name)+'={current:untrack(()=>'+raw(init.arguments[0])+')};');
      } else if (d.name.text==='turnDeltas') {
        const fill=stmts[++i];
        if (!ts.isIfStatement(fill)||raw(fill.expression)!=='view.showContextDelta'||!ts.isNewExpression(init)||raw(init.expression)!=='Map') fail(st);
        lines.push('const turnDeltas=$derived.by(()=>{'+raw(st)+raw(fill)+'return turnDeltas;});');
      } else if (ts.isArrowFunction(init)) lines.push(raw(st));
      else lines.push('const '+raw(d.name)+'=$derived('+raw(init)+');');
    } else if (ts.isExpressionStatement(st)) {
      const call=st.expression;
      if (isCall(call,'adoptRemembered') && call.arguments.map(raw).join()==='adopted,view,setView,preferences') {
        lines.push('$effect.pre(()=>{ const stored=preferences,current=view; untrack(()=>adoptRemembered(adopted,current,setView,stored)); });');
      } else if (isCall(call,'useEffect') || isCall(call,'useLayoutEffect')) {
        const [effect, deps] = call.arguments;
        if (!ts.isArrowFunction(effect) || effect.parameters.length || deps && !ts.isArrayLiteralExpression(deps)) fail(st);
        const read=[], parameters=[], args=[];
        if (!deps) {
          if (!isCall(call,'useLayoutEffect')) fail(st);
          read.push('void rendered;');
        } else for (const dep of deps.elements) {
          if (!(ts.isIdentifier(dep) || ts.isPropertyAccessExpression(dep))) fail(dep);
          const key='_dependency'+effectId++;
          lines.push('const '+key+'=$derived('+raw(dep)+');');
          args.push(key); parameters.push(ts.isIdentifier(dep)?raw(dep):'_unused'+effectId);
        }
        lines.push('$effect(()=>{'+read.join('')+'const values=['+args.join(',')+'];return untrack(()=>(('+
          parameters.join(',')+')=>('+raw(effect)+')())(...values));});');
      } else fail(st);
    } else if (ts.isReturnStatement(st) && st.expression && i===stmts.length-1) {
      lines.push('const rendered=$derived('+elementTree(st.expression)+');');
    } else fail(st);
  }
  const js=lines.slice(1).join('\n');
  if (/\buse(?:LayoutEffect|Effect|State|Ref)\s*\(|<\/script/i.test(js)) throw Error('Untranslated Statistics view expression');
  return lines.join('\n')+'\n</script>\n<Nodes node={rendered} />\n';
}
