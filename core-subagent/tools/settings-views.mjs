import ts from 'typescript';
import {posix} from 'node:path';

const sourceDir='packages/client/ui-settings-general/src/client/';
const primitiveDir='packages/client/ui-primitives/src/client/';
export const settingsViews = ['GeneralGroup','GeneralSection','chrome','CurrentVersionRow','DesktopUpdateIndicator',
  'DesktopChannelRow','SettingsSectionView','DeveloperToolsRow','SettingsDocumentAction','HostReleasePrompt'].map(s=>sourceDir+s+'.tsx');
const nativeTags=new Set(['div','button','span','section','h2','h3']);
const primitiveTargets=new Map(['Button','Menu','Modal','Switch','Toast','Tooltip'].map(n=>[n,'app/src/primitives/'+n+'.svelte']));
const unwrap=n=>ts.isParenthesizedExpression(n)?unwrap(n.expression):n;
const jsx=n=>ts.isJsxElement(n)||ts.isJsxSelfClosingElement(n)||ts.isJsxFragment(n);
const relative=(parent,p)=>{
  const s=posix.relative(posix.dirname(parent),p);
  return JSON.stringify(s.startsWith('.')?s:'./'+s);
};
function walk(n,visit){visit(n);ts.forEachChild(n,c=>walk(c,visit));}
function contains(n,fn){let found=false;walk(n,c=>{if(fn(c))found=true;});return found;}
function requireView(ok,message){if(!ok)throw Error('Unmapped settings view '+message);}
function textNode(s) {
  // TS's JSX emitter removes indentation and separates non-empty lines with one space.
  const lines=s.replace(/\r\n?/g,'\n').split('\n');
  return lines.map((line,i)=>{
    if (lines.length === 1) return line;
    let part = line.replace(/\t/g,' ');
    if (i > 0) part = part.replace(/^ +/, '');
    if (i < lines.length - 1) part = part.replace(/ +$/, '');
    return part;
  }).filter(Boolean).join(' ');
}

export function settingsViewModule(path,source,{styles,icons,version}) {
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  requireView(!tree.parseDiagnostics.length,path);
  const plain=ts.transpileModule(source,{fileName:path,compilerOptions:{jsx:ts.JsxEmit.Preserve,target:ts.ScriptTarget.ES2022,
    module:ts.ModuleKind.ESNext,verbatimModuleSyntax:true,removeComments:true}}).outputText;
  const file=ts.createSourceFile(path,plain,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const name=posix.basename(path,'.tsx'),dir='app/src/settings-views/'+name;
  const expressions=n=>n.getText(file);
  const components=new Map(), imports=new Map(), helpers=[], hooks=new Set(), output=new Map();
  const localFns=file.statements.filter(n=>ts.isFunctionDeclaration(n)&&/^[A-Z]/.test(n.name?.text));
  for(const fn of localFns)components.set(fn.name.text,dir+'/'+fn.name.text+'.svelte');
  for(const n of file.statements){
    if(localFns.includes(n))continue;
    if(ts.isImportDeclaration(n)){
      const spec=n.moduleSpecifier.text,clause=n.importClause;
      requireView(clause,spec);
      if(spec.endsWith('.module.css')){
        const css=posix.join(posix.dirname(path),spec);requireView(clause.name&&styles.has(css),css);
        imports.set(clause.name.text,{path:'app/src/ported/'+css});continue;
      }
      if(spec==='clsx'){imports.set(clause.name.text,{bare:spec});continue;}
      requireView(clause.namedBindings&&ts.isNamedImports(clause.namedBindings),spec);
      for(const e of clause.namedBindings.elements){
        const local=e.name.text,original=(e.propertyName??e.name).text;
        if(spec==='react'){requireView(['useState','useId','useEffect'].includes(original)&&local===original,original);hooks.add(local);continue;}
        requireView(spec==='@deepseek-ai/dsh-client-ui-primitives/client',spec);
        if(icons.has(original)){components.set(local,'icon');imports.set(local,{path:'app/src/ported/'+primitiveDir+'icons/index.ts',original});}
        else{requireView(primitiveTargets.has(original),original);components.set(local,primitiveTargets.get(original));}
      }
      continue;
    }
    requireView((ts.isVariableStatement(n)||ts.isFunctionDeclaration(n))&&!contains(n,jsx)
      &&!n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword),'module declaration '+expressions(n).slice(0,45));
    helpers.push(n);
  }
  const hasPublicTypes=tree.statements.some(n=>(ts.isTypeAliasDeclaration(n)||ts.isInterfaceDeclaration(n)) && n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword));
  const exported=localFns.filter(n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword));
  requireView(exported.length,'missing exports '+path);
  const facade=dir+'/index.js';
  output.set(facade,exported.map(f=>'export { default as '+f.name.text+' } from "./'+f.name.text+'.svelte";').join('\n')+'\n');

  for(const fn of localFns){
    const target=components.get(fn.name.text),body=fn.body.statements,needed=new Set(),lines=[],guards=[];
    const identifiers=new Set();walk(fn,n=>{if(ts.isIdentifier(n))identifiers.add(n.text)});
    const common=helpers.filter(n=>{const id=n.name?.text??n.declarationList.declarations[0].name.text;return identifiers.has(id);});
    const bodyText=fn.getText(file)+'\n'+common.map(expressions).join('\n');
    const importsFor=[];
    for(const [id,entry] of imports){
      if(!new RegExp('\\b'+id+'\\b').test(bodyText))continue;
      const binding=entry.original?'{ '+entry.original+(entry.original!==id?' as '+id:'')+' }':id;
      importsFor.push('import '+binding+' from '+(entry.bare?JSON.stringify(entry.bare):relative(target,entry.path))+';');
    }
    for(const [id,p] of components){
      if(id!==fn.name.text&&p!=='icon'&&identifiers.has(id))importsFor.push('import '+id+' from '+relative(target,p)+';');
    }
    const params=fn.parameters;
    requireView(params.length===1&&ts.isObjectBindingPattern(params[0].name),'props of '+fn.name.text);
    const useSnippets=[];
    function value(n){
      const v=unwrap(n);requireView(!contains(v,jsx),'nested JSX in expression '+expressions(v).slice(0,80));
      if(expressions(v)==='process.env.DSH_CLIENT_VERSION')return version===undefined?'undefined':JSON.stringify(version);
      requireView(!contains(v,z=>ts.isIdentifier(z)&&z.text==='process')&&!/<\/script/i.test(expressions(v)),'browser expression '+expressions(v));
      return expressions(v);
    }
    function prop(a){
      const v=a.initializer;
      if(!v)return 'true';
      return ts.isStringLiteral(v)?JSON.stringify(v.text):value(v.expression);
    }
    function children(n){
      if(ts.isJsxText(n)){const text=textNode(n.text);return text?'{'+JSON.stringify(text)+'}':'';}
      if(ts.isJsxExpression(n))return n.expression?render(n.expression):'';
      return render(n);
    }
    function render(node,opt={}){
      const n=unwrap(node);
      if(ts.isJsxFragment(n))return n.children.map(children).join('');
      if(n.kind===ts.SyntaxKind.NullKeyword)return '';
      if(ts.isConditionalExpression(n))return '{#if '+value(n.condition)+'}'+render(n.whenTrue)+'{:else}'+render(n.whenFalse)+'{/if}';
      if(ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken&&(jsx(unwrap(n.right))||contains(n.right,jsx))){
        // Logical AND can yield numeric zero. Capture the guard once just as React does.
        const id='conditional'+useSnippets.length;useSnippets.push(id);
        return '{#snippet '+id+'(left)}{#if left}'+render(n.right)+'{:else if typeof left==="number" || typeof left==="bigint"}{left}{/if}{/snippet}{@render '+id+'('+value(n.left)+')}';
      }
      if(ts.isCallExpression(n)&&n.expression.getText(file)==='renderSlot'){
        needed.add('ForwardSlot');return '<ForwardSlot slot={'+value(n)+'}/>';
      }
      if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)&&n.expression.name.text==='map'){
        const cb=n.arguments[0];requireView(n.arguments.length===1&&ts.isArrowFunction(cb)&&cb.parameters.length===1&&ts.isIdentifier(cb.parameters[0].name),'list callback');
        const block=ts.isBlock(cb.body)?Array.from(cb.body.statements):[];
        const result=block.length?block.pop().expression:cb.body,item=unwrap(result);
        const el=ts.isJsxElement(item)?item.openingElement:item;
        requireView((ts.isJsxOpeningElement(el)||ts.isJsxSelfClosingElement(el))&&el.attributes.properties.some(a=>a.name?.text==='key'),'missing list key');
        const key=el.attributes.properties.find(a=>a.name?.text==='key');
        return '{#each '+value(n.expression.expression)+' as '+cb.parameters[0].name.text+' ('+prop(key)+')}'+block.map(b=>{
          requireView(ts.isVariableStatement(b)&&b.declarationList.declarations.length===1,'list local');
          const decl=b.declarationList.declarations[0];return '{@const '+expressions(decl.name)+' = '+value(decl.initializer)+'}';
        }).join('')+render(item,{listKey:key})+'{/each}';
      }
      if(!jsx(n))return '{'+value(n)+'}';
      const el=ts.isJsxElement(n)?n.openingElement:n,tag=el.tagName.getText(file),native=nativeTags.has(tag);
      requireView(native||components.has(tag),'tag '+tag);
      const attrs=[],snippets=[],events=[],outside=[];
      let componentKey;
      for(const a of el.attributes.properties){
        if(ts.isJsxSpreadAttribute(a)) {
          requireView(!native,'native spread');
          function spread(node) {
            const v=unwrap(node);
            if(!contains(v,jsx)) return value(v);
            if(ts.isConditionalExpression(v)) return '('+value(v.condition)+' ? '+spread(v.whenTrue)+' : '+spread(v.whenFalse)+')';
            requireView(ts.isObjectLiteralExpression(v),'spread with JSX');
            return '{'+v.properties.map(p=>{
              requireView(ts.isPropertyAssignment(p)&&ts.isIdentifier(p.name),'spread property');
              if(!contains(p.initializer,jsx))return p.name.text+': '+value(p.initializer);
              const id='propSnippet'+useSnippets.length; useSnippets.push(id);
              outside.push('{#snippet '+id+'()}'+render(p.initializer)+'{/snippet}');
              return p.name.text+': '+id;
            }).join(', ')+'}';
          }
          attrs.push('{...'+spread(a.expression)+'}');continue;
        }
        requireView(ts.isJsxAttribute(a),'attribute '+tag);
        const id=a.name.text;
        if(native && /^on[A-Z]/.test(id)) requireView(['onClick','onFocus'].includes(id),'native event '+id);
        if(id==='key'){if(a!==opt.listKey){requireView(!native,'unbound native key');componentKey=prop(a);}continue;}
        if(a.initializer&&ts.isJsxExpression(a.initializer)&&jsx(unwrap(a.initializer.expression))){
          requireView(!native,'element-valued native attribute');snippets.push('{#snippet '+id+'()}'+render(a.initializer.expression)+'{/snippet}');continue;
        }
        const renamed=native?({className:'class',tabIndex:'tabindex',onClick:'onclick',onFocus:'onfocus'}[id]??id):id;
        const val=prop(a);
        if(opt.anchor&&/^on[a-z]/.test(renamed)){events.push(renamed+':'+val);continue;}
        attrs.push(renamed+'={'+val+'}');
      }
      if(opt.anchor)attrs.push('use:attach','{...anchorEvents({'+events.join(',')+'})}');
      let inside='';
      if(tag==='Tooltip'){
        const kids=n.children.filter(c=>!ts.isJsxText(c)||c.text.trim());
        requireView(kids.length===1&&(ts.isJsxElement(kids[0])||ts.isJsxSelfClosingElement(kids[0])),'tooltip child');
        inside='{#snippet children(attach,anchorEvents)}'+render(kids[0],{anchor:true})+'{/snippet}';
      } else if(ts.isJsxElement(n)) inside=n.children.map(children).join('');
      const element='<'+[tag,...attrs].join(' ')+'>'+snippets.join('')+inside+'</'+tag+'>';
      return outside.join('')+(componentKey?'{#key '+componentKey+'}'+element+'{/key}':element);
    }
    let markup;
    for(const stmt of body){
      if(ts.isIfStatement(stmt)&&!stmt.elseStatement&&ts.isReturnStatement(stmt.thenStatement)&&stmt.thenStatement.expression?.kind===ts.SyntaxKind.NullKeyword){
        guards.push(value(stmt.expression));continue;
      }
      if(ts.isReturnStatement(stmt)&&stmt===body.at(-1)){markup=render(stmt.expression);continue;}
      if(ts.isExpressionStatement(stmt)&&ts.isCallExpression(stmt.expression)&&stmt.expression.expression.getText(file)==='useEffect'){
        const [cb,deps]=stmt.expression.arguments;
        requireView(hooks.has('useEffect')&&ts.isArrowFunction(cb)&&ts.isArrayLiteralExpression(deps)&&!guards.length,'effect ordering');
        needed.add('untrack');
        lines.push('$effect(() => { '+deps.elements.map(e=>value(e)+';').join(' ')+' return untrack('+value(cb)+'); });');continue;
      }
      requireView(ts.isVariableStatement(stmt)&&stmt.declarationList.declarations.length===1,'statement '+expressions(stmt).slice(0,55));
      const decl=stmt.declarationList.declarations[0],init=decl.initializer,bind=decl.name;
      if(ts.isCallExpression(init)&&init.expression.getText(file)==='useState'){
        requireView(hooks.has('useState')&&ts.isArrayBindingPattern(bind)&&bind.elements.length===2&&init.arguments.length===1&&!guards.length,'state hook');
        requireView(bind.elements.every(e=>ts.isBindingElement(e)&&ts.isIdentifier(e.name)&&!e.initializer&&!e.dotDotDotToken)
          && [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword,ts.SyntaxKind.NumericLiteral,ts.SyntaxKind.StringLiteral].includes(init.arguments[0].kind),'state initializer');
        const [v,set]=bind.elements.map(e=>e.name.text);
        lines.push('let '+v+' = $state.raw('+value(init.arguments[0])+');',
          'function '+set+'(next) { '+v+' = typeof next === "function" ? next('+v+') : next; }');continue;
      }
      if(ts.isCallExpression(init)&&init.expression.getText(file)==='useId'){
        requireView(hooks.has('useId')&&!init.arguments.length&&!guards.length,'id hook');
        lines.push('const '+bind.text+' = $props.id();');continue;
      }
      lines.push('let '+expressions(bind)+' = $derived('+value(init)+');');
    }
    requireView(markup!==undefined,'missing final return');
    if(needed.has('ForwardSlot'))importsFor.push('import ForwardSlot from '+relative(target,'app/src/ForwardSlot.svelte')+';');
    if(needed.has('untrack'))importsFor.push('import {untrack} from "svelte";');
    // Module constants and pure functions have module lifetime. A Svelte instance owns its hooks.
    const moduleScript=common.length?'<script module>\n'+common.map(expressions).join('\n')+'\n</script>\n':'';
    output.set(target,moduleScript+'<script>\n'+importsFor.join('\n')+'\nlet '+expressions(params[0].name)+' = $props();\n'+lines.join('\n')+'\n</script>\n'+
      guards.map(g=>'{#if !('+g+')}').join('')+markup+'{/if}'.repeat(guards.length)+'\n');
  }
  return {output,facade,hasPublicTypes,exports:exported.map(f=>f.name.text)};
}

