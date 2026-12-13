import ts from 'typescript';
import {posix} from 'node:path';

const primitives='packages/client/ui-primitives/src/client/';
const model='packages/client/ui-settings-models/src/client/ModelInputTypes.tsx';
export const controlSources=new Map(['Button','Checkbox','Switch','InspectButton','Tag','Pill','Input','SearchField','RiskConfirmation','SegmentedTabs','UserMessageBubble'].map(name=>[primitives+name+'.tsx','app/src/primitives/'+name+'.svelte']));
controlSources.set(model,'app/src/ported/'+model.replace(/\.tsx$/,'.svelte'));
export const controlIndex=primitives+'index.ts';
export const controlIndexTarget='app/src/ported/'+controlIndex;
const componentTargets=new Map([...controlSources,[primitives+'Modal.tsx','app/src/primitives/Modal.svelte']]);
const relative=(target,dependency)=>{
  const ref=posix.relative(posix.dirname(target),dependency);
  return ref.startsWith('.')?ref:'./'+ref;
};
const tags=new Set(['button','div','fieldset','input','label','legend','p','span']);
const moveEvent={onClick:'onclick',onKeyDown:'onkeydown'};
const unwrap=n=>ts.isParenthesizedExpression(n)?unwrap(n.expression):n;
const isJsx=n=>ts.isJsxElement(n)||ts.isJsxFragment(n)||ts.isJsxSelfClosingElement(n);
function requireForm(ok,subject){if(!ok) throw Error('Unsupported control component '+subject);}

// Package imports must follow the pinned public export, including its owner.
export function controlPublicExports(source) {
  const file=ts.createSourceFile(controlIndex,source,ts.ScriptTarget.Latest,true);
  requireForm(!file.parseDiagnostics.length,'public index');
  const readBlock=primitives+'ReadBlock.tsx';
  const targets=new Map([...controlSources,[readBlock,'app/src/markdown/ReadBlock.svelte']]);
  const owners=new Map(), lines=[];
  for(const statement of file.statements) {
    if(!ts.isExportDeclaration(statement) || !statement.moduleSpecifier || !statement.exportClause ||
        !ts.isNamedExports(statement.exportClause)) continue;
    const owner=posix.join(primitives,statement.moduleSpecifier.text);
    if(!targets.has(owner)) continue;
    const specifier=JSON.stringify(relative(controlIndexTarget,targets.get(owner)));
    for(const entry of statement.exportClause.elements) {
      const name=entry.name.text, local=(entry.propertyName??entry.name).text;
      if(statement.isTypeOnly || entry.isTypeOnly) {
        lines.push('export type { '+local+(local===name?'':' as '+name)+' } from '+specifier+';');
      } else if(owner===readBlock && local==='DEFAULT_READ_MAX_LINES') {
        lines.push('export { '+local+(local===name?'':' as '+name)+' } from '+specifier+';');
      } else {
        requireForm(local===posix.basename(owner,'.tsx') && !owners.has(name),'public export '+name);
        owners.set(name,owner);
        lines.push('export { default as '+name+' } from '+specifier+';');
      }
    }
  }
  return {owners,targets,code:lines.join('\n')+'\n'};
}

// Compile only the named and resolved UI graph. TypeScript erases casts and
// generics, while JSX, ordered props, callback bodies and import owners survive.
export function controlComponent(path,source,styles,iconNames,publicOwners) {
  const target=controlSources.get(path), deps=new Set(), imports=[], helpers=new Set();
  const exportedTypes=[];
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  requireForm(target && !tree.parseDiagnostics.length,path);
  for(const d of tree.statements) if((ts.isTypeAliasDeclaration(d)||ts.isInterfaceDeclaration(d)) && d.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)) {
    let type=d.getText(tree).replace(/\bReactNode\b/g,'ControlContent');
    if(path.endsWith('/UserMessageBubble.tsx') && d.name.text==='UserMessageBubbleProps') {
      requireForm(ts.isTypeAliasDeclaration(d) && ts.isTypeReferenceNode(d.type) &&
        d.type.typeName.getText(tree)==='ComponentPropsWithoutRef' && d.type.typeArguments?.length===1 &&
        ts.isLiteralTypeNode(d.type.typeArguments[0]) && d.type.typeArguments[0].literal.text==='div','native div props');
      type="export type UserMessageBubbleProps = Omit<import('svelte/elements').HTMLAttributes<HTMLDivElement>, 'children'> & { className?: string; children?: ControlContent };";
    }
    exportedTypes.push(type);
  }
  const plain=ts.transpileModule(source,{fileName:path,compilerOptions:{jsx:ts.JsxEmit.Preserve,
    target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,verbatimModuleSyntax:true,removeComments:true}}).outputText;
  const file=ts.createSourceFile(path,plain,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const code=n=>n.getText(file), components=new Map();
  let fn,forwardName;
  for(const d of file.statements) {
    if(ts.isImportDeclaration(d)){
      const spec=d.moduleSpecifier.text,clause=d.importClause;
      requireForm(clause,'side-effect import '+spec);
      if(spec==='clsx' && clause.name && !clause.namedBindings){imports.push(code(d));continue;}
      if(spec==='react' && !clause.name && ts.isNamedImports(clause.namedBindings) &&
        clause.namedBindings.elements.every(e=>(e.propertyName??e.name).text==='forwardRef')){
        forwardName=clause.namedBindings.elements[0]?.name.text;continue;
      }
      if(clause.name && !clause.namedBindings && spec.endsWith('.module.css')){
        const abs=posix.join(posix.dirname(path),spec);
        requireForm(styles.has(abs),'missing stylesheet '+abs);deps.add(abs);
        imports.push('import '+clause.name.text+' from '+JSON.stringify(relative(target,'app/src/ported/'+abs))+';');continue;
      }
      requireForm(!clause.name && clause.namedBindings && ts.isNamedImports(clause.namedBindings),'import '+spec);
      for(const e of clause.namedBindings.elements){
        const local=e.name.text, name=(e.propertyName??e.name).text;
        if(spec==='./icons/index.tsx' && iconNames.has(name)){
          imports.push('import { '+name+(local===name?'':' as '+local)+' } from '+JSON.stringify(relative(target,'app/src/ported/'+primitives+'icons/index.ts'))+';');
          deps.add(primitives+'icons/index.tsx');components.set(local,name);continue;
        }
        const external=spec==='@deepseek-ai/dsh-client-ui-primitives/client';
        const abs=external?publicOwners.get(name):spec.startsWith('.')?posix.join(posix.dirname(path),spec):null;
        requireForm(componentTargets.has(abs) && (external || posix.basename(abs,'.tsx')===name),'component import '+spec+' '+name);
        const binding=external?'{ '+name+(local===name?'':' as '+local)+' }':local;
        imports.push('import '+binding+' from '+JSON.stringify(relative(target,external?controlIndexTarget:componentTargets.get(abs)))+';');
        if(external) deps.add(controlIndex);
        components.set(local,name);deps.add(abs);
      }
    } else {
      requireForm(!fn && d.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword),'module declaration '+code(d).slice(0,40));
      if(ts.isFunctionDeclaration(d)){fn=d;continue;}
      requireForm(ts.isVariableStatement(d) && d.declarationList.declarations.length===1,'forward declaration');
      const binding=d.declarationList.declarations[0], init=binding.initializer;
      requireForm(ts.isCallExpression(init) && forwardName && init.expression.text===forwardName && init.arguments.length===1 &&
        ts.isFunctionExpression(init.arguments[0]) && init.arguments[0].name?.text===binding.name.text,'forwardRef');
      fn=init.arguments[0];
    }
  }
  const name=fn?.name?.text;
  requireForm(name===posix.basename(path,'.tsx') && fn.body && ts.isObjectBindingPattern(fn.parameters[0].name),'component signature');
  const forward=fn.parameters[1]?.name.text;
  requireForm(fn.parameters.length===(forwardName?2:1) && (!forwardName||forward==='ref'),'ref signature');
  const fields=[], signals=[], late=[], moduleTypes=[];
  let rest;
  for(const field of fn.parameters[0].name.elements){
    requireForm(ts.isIdentifier(field.name) && !field.propertyName,'binding');
    const id=field.name.text;
    if(field.dotDotDotToken) {rest=id;continue;}
    fields.push(code(field));
  }
  if(forward){fields.push('ref','attach','element = $bindable()');}
  if(name==='UserMessageBubble') fields.push('children');
  if(rest) fields.push('...'+rest);
  function helper(name){helpers.add(name);return name;}
  const stripped=n=>code(unwrap(n));
  function value(n) {
    const raw=stripped(n);
    requireForm(!/<\/script/i.test(raw) && !isJsx(unwrap(n)), 'embedded markup');
    return raw;
  }
  function content(expr){
    helpers.add('content');
    return '{@render controlContent('+value(expr)+')}';
  }
  function child(n){
    if(ts.isJsxText(n)){
      requireForm(!n.text.trim(),'literal JSX text');
      return /[\r\n]/.test(n.text)?'':n.text;
    }
    if(ts.isJsxExpression(n)) return n.expression?render(n.expression):'';
    return render(n);
  }
  function render(node) {
    const n=unwrap(node);
    if(ts.isJsxFragment(n)) return n.children.map(child).join('');
    if(ts.isBinaryExpression(n) && n.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken && isJsx(unwrap(n.right))) {
      // Numeric zero on the left is visible React content. Only lower a
      // comparison whose false result React omits.
      const guard=unwrap(n.left);
      requireForm(ts.isBinaryExpression(guard) && [ts.SyntaxKind.EqualsEqualsToken,ts.SyntaxKind.EqualsEqualsEqualsToken,
        ts.SyntaxKind.ExclamationEqualsToken,ts.SyntaxKind.ExclamationEqualsEqualsToken].includes(guard.operatorToken.kind),'JSX visibility condition');
      return '{#if '+value(guard)+'}'+render(n.right)+'{/if}';
    }
    if(ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) && n.expression.name.text==='map'){
      const cb=n.arguments[0];
      requireForm(n.arguments.length===1 && ts.isArrowFunction(cb) && cb.parameters.every(p=>ts.isIdentifier(p.name)),'map callback');
      const item=unwrap(cb.body);
      const element=ts.isJsxElement(item)?item.openingElement:item;
      requireForm(ts.isJsxOpeningElement(element)||ts.isJsxSelfClosingElement(element),'list body');
      const key=element.attributes.properties.find(a=>a.name?.text==='key')?.initializer?.expression;
      requireForm(key,'missing list identity');
      return '{#each '+value(n.expression.expression)+' as '+cb.parameters.map(p=>p.name.text).join(', ')+' ('+value(key)+')}'+elementMarkup(item,key)+'{/each}';
    }
    if(!isJsx(n)){
      if(['children','icon','item.label'].includes(code(n)))return content(n);
      return '{'+value(n)+'}';
    }
    return elementMarkup(n);
  }
  function elementMarkup(n,listKey) {
    const el=ts.isJsxElement(n)?n.openingElement:n,tag=code(el.tagName),native=tags.has(tag);
    requireForm(native||components.has(tag),'element '+tag);
    const attrs=[], named=[], input=el.attributes.properties;
    const prop=id=>input.find(a=>a.name?.text===id)?.initializer;
    let spreadChildren=false;
    for(const a of input){
      if(ts.isJsxSpreadAttribute(a)){
        requireForm(native && ts.isIdentifier(a.expression) && a.expression.text===rest,'spread');
        attrs.push('{...'+helper('nativeControlProps')+'('+rest+')}');
        if(name==='UserMessageBubble')spreadChildren=true;
        continue;
      }
      const id=a.name.text, init=a.initializer;
      requireForm(id && (!init||ts.isStringLiteral(init)||ts.isJsxExpression(init) && init.expression),'attribute');
      const expr=init && ts.isJsxExpression(init)?unwrap(init.expression):undefined;
      if(id==='key'){requireForm(expr===listKey,'unbound key');continue;}
      if(id==='ref'){
        requireForm(native && expr && ts.isIdentifier(expr),'element ref');
        attrs.push('{@attach '+helper('controlRef')+'('+value(expr)+')}');
        if(expr.text===forward){attrs.push('bind:this={element}','{@attach '+helper('controlAction')+'(attach)}');}
        continue;
      }
      if(expr && isJsx(expr)){
        requireForm(!native && id==='footer','element-valued attribute');
        named.push('{#snippet '+id+'()}'+render(expr)+'{/snippet}');continue;
      }
      if(native && id==='style'){
        requireForm(expr && ts.isObjectLiteralExpression(expr),'inline style');
        for(const item of expr.properties) {
          requireForm(ts.isPropertyAssignment(item) && ts.isIdentifier(item.name),'style assignment');
          attrs.push('style:'+item.name.text.replace(/[A-Z]/g,l=>'-'+l.toLowerCase())+'={'+value(item.initializer)+'}');
        }
        continue;
      }
      if(tag==='input' && id==='checked' && prop('type')?.text==='checkbox'){
        attrs.push('use:'+helper('initialCheckboxDefault')+'={'+value(expr)+'}');
      }
      if(tag==='input' && id==='value' && prop('type')?.text==='text'){
        attrs.push('defaultValue={'+value(expr)+'}');
      }
      if(native && id==='autoFocus'){
        attrs.push('use:'+helper('controlAutofocus')+'={'+value(expr)+'}');continue;
      }
      if(native && id==='onChange'){
        const checkbox=prop('type')?.text==='checkbox', bound=prop(checkbox?'checked':'value')?.expression;
        requireForm(tag==='input' && bound && expr && ts.isArrowFunction(expr),'controlled change');
        if(checkbox){
          // React reports a checkbox change from the click (ChangeEventPlugin), after the click handlers and before
          // the browser's default action can be cancelled, so an ancestor's preventDefault() does not hide it. The
          // handler's event.target becomes the input read at click time.
          const [param]=expr.parameters;
          requireForm(expr.parameters.length===1 && ts.isIdentifier(param.name) && !['tracker','track','onclick','input'].some(id=>fields.some(field=>field.split(/[\s=:]/)[0]===id)),'checkbox change handler');
          const handler=value(expr), head='('+param.name.text+') => ', own=new RegExp('\\b'+param.name.text+'\\b','g');
          requireForm(handler.startsWith(head),'checkbox change parameter');
          const read=handler.slice(head.length).replace(new RegExp('\\b'+param.name.text+'\\.target\\b','g'),'input');
          requireForm(!own.test(read),'checkbox change reads only event.target');
          signals.push("// React reports the change on click (see checkedTracker), so an ancestor's preventDefault() does not hide it.",
            'let tracker;',
            'function track(input) { tracker = '+helper('checkedTracker')+'(input); return () => { tracker.release(); tracker = undefined; }; }',
            'function onclick(event) {','  if (!tracker?.changed()) return;','  const input = event.currentTarget;',
            '  '+helper('afterClickHandlers')+'(event, () => '+helper('controlledEdit')+'({ currentTarget: input }, () => '+read+', () => '+value(bound)+', "checked"));','}');
          attrs.push('{@attach track}','{onclick}');
          continue;
        }
        attrs.push((checkbox?'onchange':'oninput')+'={event => '+helper('controlledEdit')+'(event, '+value(expr)+', () => '+value(bound)+', '+JSON.stringify(checkbox?'checked':'value')+')}');
        continue;
      }
      if(native && id==='onClick' && expr){
        // React runs no onClick for a secondary-button click or on a disabled control (control-dom.js primaryClick).
        attrs.push('onclick={'+helper('primaryClick')+'('+value(expr)+')}');
        continue;
      }
      const attr = native ? ({className:'class',tabIndex:'tabindex',...moveEvent}[id]??id) : id;
      requireForm(!native || !/^on[A-Z]/.test(attr),'DOM event '+attr);
      let rendered=!init?'{true}':expr?'{'+value(expr)+'}':JSON.stringify(init.text);
      attrs.push(attr+'='+rendered);
    }
    let body=ts.isJsxElement(n)?n.children.map(child).join(''):'';
    if(spreadChildren) {
      helpers.add('content');
      body+='{@render controlContent(children)}';
    }
    if(tag==='input') {requireForm(!body,'void children');return '<input '+attrs.join(' ')+' />';}
    const prefix='<'+tag+(attrs.length?' '+attrs.join(' '):'');
    return prefix+'>'+named.join('')+body+'</'+tag+'>';
  }
  function returns(statements){
    const pending=[...statements];const statement=pending.shift();
    requireForm(statement,'return');
    if(ts.isReturnStatement(statement) && !pending.length)return render(statement.expression);
    if(ts.isIfStatement(statement) && !statement.elseStatement){
      const inside=ts.isBlock(statement.thenStatement)?statement.thenStatement.statements:[statement.thenStatement];
      return '{#if '+value(statement.expression)+'}'+returns(inside)+'{:else}'+returns(pending)+'{/if}';
    }
    throw Error('Unsupported control component return flow');
  }
  const body=[...fn.body.statements];
  while(body.length && ts.isVariableStatement(body[0])){
    const d=body.shift().declarationList;
    requireForm((d.flags&ts.NodeFlags.Const) && d.declarations.length===1,'computed declaration');
    const item=d.declarations[0];requireForm(ts.isIdentifier(item.name) && item.initializer,'local');
    signals.push('const '+item.name.text+' = '+(ts.isArrowFunction(item.initializer)?value(item.initializer):'$derived('+value(item.initializer)+')')+';');
  }
  const markup=returns(body);
  if(helpers.delete('content')) late.push('{#snippet controlContent(node)}{#if typeof node === "function"}{@render node()}{:else if Array.isArray(node)}{#each node as part}{@render controlContent(part)}{/each}{:else if typeof node === "string" || typeof node === "number" || typeof node === "bigint"}{node}{/if}{/snippet}');
  if(helpers.size)imports.push('import { '+[...helpers].sort().join(', ')+' } from '+JSON.stringify(relative(target,'app/src/primitives/control-dom.js'))+';');
  if(exportedTypes.some(t=>t.includes('ControlContent')))moduleTypes.push("type ControlContent = import('svelte').Snippet | string | number | bigint | boolean | null | undefined | readonly ControlContent[];");
  moduleTypes.push(...exportedTypes);
  const codeOut=[...(moduleTypes.length?['<script module lang="ts">',...moduleTypes,'</script>']:[]),
    '<script'+(moduleTypes.length?' lang="ts"':'')+'>',...imports,'let { '+fields.join(', ')+' } = $props();',...signals,'</script>',...late,markup,''].join('\n');
  return {target,code:target===inputTarget?inputSemantics(codeOut):codeOut,name,dependencies:[...deps]};
}

// The primitive Input carries React's input semantics that its JSX leaves to react-dom: onChange per edit with a
// React-shaped event and controlled-value write-back, click-time change detection and controlled restore for
// checkbox/radio (radio groups included), and a secondary click that skips onClick but keeps change detection.
// The generated markup is checked piece by piece before the semantics are placed around it.
const inputTarget='app/src/primitives/Input.svelte';
const inputSemanticsScript=["// React onChange semantics. On a text-like input it fires on every edit (native input), with a React-shaped event","// whose type is 'change', and on a change event whose value React's value tracker has not seen (valueTracker: the last","// value reported or written through the element, as with testing-library's fireEvent.change or some autofill), so an","// edit and the change on blur report once. Known difference: an input event whose value the tracker has seen still","// reports (React skips it), as ported consumers write the value through the element before dispatching input.","// After the owner's handler, a controlled value it did not take is written back (number","// inputs compare loosely, so \"1.0\" stays while the value is 1) and the value attribute mirrors the control, as","// React's value-attribute syncing does. A checkbox/radio reports on click (React's ChangeEventPlugin), so a click","// whose default an onClick handler prevents still reports the toggled state; a controlled one then returns to","// `checked`. A file input keeps the native change event.","// Svelte-named listeners from already ported consumers (oninput, onchange, onclick) keep the native event and run first.","const kind = $derived(String(rest.type ?? 'text').toLowerCase());","const checkable = $derived(kind === 'checkbox' || kind === 'radio');","const textLike = $derived(!checkable && kind !== 'file');","const native = $derived(nativeControlProps(rest));","function oninput(event) {","  rest.oninput?.(event);","  onInput?.(event);","  if (textLike) reportValue(event, true);","}","let valueChanged = () => true;","function reportValue(event, edit) {","  const input = event.currentTarget;","  if (!valueChanged() && !edit) return;","  // As React's restoreStateIfNeeded, the controlled value returns even when the handler throws.","  try { onChange?.(reactChangeEvent(event)); } finally { restoreValue(input); }","}","function restoreValue(input) {","  if (rest.value === undefined) return;","  flushSync();","  const value = rest.value;","  const kept = kind === 'number' ? !((value === 0 && input.value === '') || input.value != value) : input.value === String(value ?? '');","  if (!kept) input.value = String(value ?? '');","  if (input.getAttribute('value') !== input.value) input.setAttribute('value', input.value);","}","function onchange(event) {","  rest.onchange?.(event);","  if (kind === 'file') onChange?.(reactChangeEvent(event));","  else if (textLike) reportValue(event, false);","}","let checkedChanged = () => false;","function onclick(event) {","  // React detects the toggle (its value tracker) before any onClick runs, then delivers click before change.","  const toggled = checkable && checkedChanged();","  // A secondary-button click runs no onClick in React, but its change detection and restore still run.","  if (!secondaryClick(event)) native.onclick?.(event);","  if (!toggled) return;","  const input = event.currentTarget;","  const change = reactChangeEvent(event);","  afterClickHandlers(event, () => {","    try { onChange?.(change); } finally {","      flushSync();","      restoreChecked(input);","    }","  });","}","// React's restoreControlledState, from the props: the clicked control returns to its checked prop and name, and for a","// radio with a name prop (an empty one included) so does every Input radio of that name in the same form; then each","// one's tracker takes its current state. Known difference: a same-name peer that is not an Input is skipped (React","// restores React-rendered plain inputs and throws for unmanaged ones); no pinned product caller renders a radio Input.","function restoreChecked(input) {","  controls.get(input)?.restore();","  const name = rest.name;","  if (rest.type !== 'radio' || name == null) return;","  let root = input;","  while (root.parentNode) root = root.parentNode;","  const group = [...root.querySelectorAll('input[name=\"' + String(name).replace(/\\n|\"|\\\\/g, ch => '\\\\' + ch.charCodeAt(0).toString(16) + ' ') + '\"][type=\"radio\"]')]","    .filter(node => node.form === input.form);","  for (const node of group) if (node !== input) controls.get(node)?.restore();","  for (const node of group) controls.get(node)?.sync();","}","function trackChecked(input) {","  // React's initInput sets live and default checkedness from the first checked ?? defaultChecked before it tracks the","  // control: a form reset keeps it, and a later uncontrolled defaultChecked changes only the reset default.","  const initial = untrack(() => rest.checked ?? rest.defaultChecked);","  const value = typeof initial !== 'function' && typeof initial !== 'symbol' && Boolean(initial);","  input.checked = value;","  input.defaultChecked = value;","  const tracker = checkedTracker(input);","  checkedChanged = tracker.changed;","  controls.set(input, {","    restore() {","      // React's updateInput writes the name prop back (or removes the attribute) and a controlled checked state.","      const name = rest.name;","      if (name != null && typeof name !== 'function' && typeof name !== 'symbol' && typeof name !== 'boolean') { if (input.name !== String(name)) input.name = String(name); }","      else if (input.hasAttribute('name')) input.removeAttribute('name');","      if (rest.checked != null) input.checked = Boolean(rest.checked);","    },","    sync() { tracker.changed(); },","  });","  const values = valueTracker(input);","  valueChanged = values.changed;","  return () => { controls.delete(input); tracker.release(); checkedChanged = () => false; values.release(); valueChanged = () => true; };","}"].join('\n');
function inputSemantics(code){
  const steps=[
    ['<script>\n','<script module>\n// The mounted Input controls by element, for React\'s radio-group restore.\nconst controls = new WeakMap();\n</script>\n<script>\n'],
    ['import css from "../ported/packages/client/ui-primitives/src/client/Input.module.css";\n',
      'import css from "../ported/packages/client/ui-primitives/src/client/Input.module.css";\nimport { flushSync, untrack } from \'svelte\';\n'],
    ['import { controlAction, controlRef, nativeControlProps } from "./control-dom.js";\n',
      'import { afterClickHandlers, checkedTracker, controlAction, controlRef, nativeControlProps, reactChangeEvent, secondaryClick, valueTracker } from "./control-dom.js";\n'],
    ['let { icon, className, ref, attach, element = $bindable(), ...rest } = $props();\n',
      'let { icon, className, ref, attach, element = $bindable(), onChange, onInput, ...rest } = $props();\n'+inputSemanticsScript+'\n'],
    // The whole markup: the semantics own the input's change, input and click listeners and its value, so the adapter's
    // native input must carry no attribute (type, value, a handler) other than the ref, the class and the spread.
    ['\n<span class={clsx(css.wrap, className)}>{#if icon != null}<span class={css.icon}>{@render controlContent(icon)}</span>{/if}<input {@attach controlRef(ref)} bind:this={element} {@attach controlAction(attach)} class={css.input} {...nativeControlProps(rest)} /></span>\n',
      '\n<span class={clsx(css.wrap, className)}>{#if icon != null}<span class={css.icon}>{@render controlContent(icon)}</span>{/if}<input {@attach controlRef(ref)} bind:this={element} {@attach controlAction(attach)} {@attach trackChecked} class={css.input} {...nativeControlProps(rest)} defaultValue={rest.value === undefined ? rest.defaultValue : rest.value} {oninput} {onchange} {onclick} /></span>\n'],
  ];
  requireForm(code.startsWith('<script>\n'),'Input script');
  requireForm(code.split('<input').length===2 && code.split('$props()').length===2,'Input element');
  for(const [from,to] of steps){
    requireForm(code.split(from).length===2,'Input markup');
    code=code.replace(from,()=>to);
  }
  return code;
}
