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
        attrs.push((checkbox?'onchange':'oninput')+'={event => '+helper('controlledEdit')+'(event, '+value(expr)+', () => '+value(bound)+', '+JSON.stringify(checkbox?'checked':'value')+')}');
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
  return {target,code:codeOut,name,dependencies:[...deps]};
}
