import ts from 'typescript';

export function requirePopup(ok,description) {
  if (!ok) throw Error('Unmapped popup conversion: '+description);
}
export function popupTree(name,source) {
  const options={jsx:ts.JsxEmit.Preserve,target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,removeComments:true};
  const js=ts.transpileModule(source.toString(),{fileName:name,compilerOptions:options}).outputText;
  const tree=ts.createSourceFile(name,js,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  requirePopup(!tree.parseDiagnostics.length,name);
  return tree;
}
export const raw=n=>n.getText();
export const unwrap=n=>ts.isParenthesizedExpression(n)?unwrap(n.expression):n;
export function containsJsx(node) {
  return ts.isJsxElement(node)||ts.isJsxSelfClosingElement(node)||ts.isJsxFragment(node)||ts.forEachChild(node,containsJsx);
}
export function namedFunction(tree,name) {
  const fn=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===name);
  requirePopup(fn,name);
  return fn;
}
const refBox=initial=>'popupRef('+initial+')';

export function popupBody(fn,{skip=[],bindings={},inHook=false,beforeReturn,selectors=[],callbackDeps=[],effectRefs={}}={}) {
  let depIndex=0;
  const statements=fn.body.statements, lines=[], replaced=new Set(), skipped=new Set();
  const mirrors=new Map();
  for(const stmt of statements) {
    const expr=stmt.expression;
    if(ts.isExpressionStatement(stmt)&&ts.isBinaryExpression(expr)&&expr.operatorToken.kind===ts.SyntaxKind.EqualsToken
        &&ts.isPropertyAccessExpression(expr.left)&&expr.left.name.text==='current') {
      mirrors.set(raw(expr.left.expression),raw(expr.right));
    }
  }
  for (const stmt of statements) {
    if(ts.isReturnStatement(stmt))continue;
    if(ts.isExpressionStatement(stmt)) {
      const expr=stmt.expression;
      if(ts.isBinaryExpression(expr)&&ts.isPropertyAccessExpression(expr.left)&&mirrors.has(raw(expr.left.expression)))continue;
      requirePopup(ts.isCallExpression(expr)&&['useEffect','useLayoutEffect'].includes(raw(expr.expression)),raw(stmt).slice(0,80));
      const [callback,deps]=expr.arguments;
      requirePopup(ts.isArrowFunction(callback)&&(!deps||ts.isArrayLiteralExpression(deps)),raw(expr.expression));
      if(deps) {
        // Each derived operand compares by identity before its effect is scheduled.
        const names=deps.elements.map(node=>{
          const name='hookInput'+depIndex++;
          lines.push('let '+name+' = $derived('+raw(node)+');');
          return name;
        });
        const effectBody=raw(callback);
        for(const [ref,dependencies] of Object.entries(effectRefs)) if(dependencies.some(dep=>effectBody.includes(dep)))names.push(ref+'.current');
        // Refs can attach after a portaled children's component effects are scheduled.
        if(effectBody.includes('const measureRow ='))names.push('panelRef.current','listRef.current');
        else if(effectBody.includes('focusWithoutRing(first)'))names.push('listRef.current');
        else if(effectBody.includes('searchRef.current?.focus(')&&effectBody.includes('skipAutoFocusOnTouch'))names.push('searchRef.current');
        else if(effectBody.includes('openedByTouch.current = touchModality()'))names.push('rootRef.current');
        lines.push('$effect(() => { '+names.map(n=>'void '+n+';').join(' ')+' return untrack('+raw(callback)+'); });');
      } else {
        // A mutable external ref can change without a new ref object. Resample on DOM moves.
        requirePopup(raw(callback).includes("getPropertyValue('anchor-name')"),'effect without dependencies');
        lines.push('observeExternalAnchor(() => [open, portal, anchorRef, anchorName, externalAnchor, returnFocus], '+raw(callback)+');');
      }
      continue;
    }
    requirePopup(ts.isVariableStatement(stmt)&&stmt.declarationList.declarations.length===1,'statement in '+fn.name.text);
    const decl=stmt.declarationList.declarations[0],name=raw(decl.name),init=decl.initializer;
    if(skip.includes(name)){skipped.add(name);continue;}
    if(Object.hasOwn(bindings,name)){lines.push(bindings[name](init));replaced.add(name);continue;}
    requirePopup(init&&!containsJsx(init),name);
    const hook=ts.isCallExpression(init)&&raw(init.expression);
    if(hook==='useRef') {
      requirePopup(init.arguments.length===1,name);
      const value=raw(init.arguments[0]);
      if(mirrors.has(name)) {
        requirePopup(mirrors.get(name)===value,'ref mirror '+name);
        lines.push('const '+name+' = {get current(){return '+value+';}};');
      } else if(['rootRef','listRef','searchRowsRef','viewportRef','searchFieldRef','searchRef','panelRef'].includes(name)){
        requirePopup(value==='null','DOM ref initializer '+name);
        lines.push('const '+name+' = popupDomRef();');
      } else lines.push('const '+name+' = '+refBox(value)+';');
    } else if(hook==='useState') {
      requirePopup(ts.isArrayBindingPattern(decl.name)&&decl.name.elements.length===2&&init.arguments.length<=1,name);
      const [state,set]=decl.name.elements.map(raw);
      const arg=init.arguments[0];
      let value=arg?raw(arg):'undefined';
      if(arg&&ts.isArrowFunction(arg))value='('+value+')()';
      lines.push('let '+state+' = $state.raw('+value+');','function '+set+'(next) { '+state+' = typeof next==="function" ? next('+state+') : next; }');
    } else if(hook==='useId') {
      requirePopup(!inHook&&!init.arguments.length,name);
      lines.push('const '+name+' = $props.id();');
    } else if(hook==='useCallback'||hook==='useMemo') {
      const [cb,deps]=init.arguments;
      requirePopup(ts.isArrowFunction(cb)&&ts.isArrayLiteralExpression(deps),name);
      if(hook==='useCallback') {
        requirePopup(deps.elements.every(n=>raw(n)==='cancel'||callbackDeps.includes(raw(n))),'callback deps '+name);
        lines.push('const '+name+' = '+raw(cb)+';');
      } else lines.push('let '+name+' = $derived.by('+raw(cb)+');');
    } else if(hook==='useMenuSubmenu') {
      const options=init.arguments[0];
      requirePopup(ts.isObjectLiteralExpression(options),'submenu options');
      lines.push('const '+name+' = useMenuSubmenu(() => ('+raw(options)+'), menuId);');
    } else if(hook==='usePointerGrace') {
      lines.push('const '+name+' = usePointerGrace(() => ('+raw(init.arguments[0])+')());');
    } else {
      requirePopup(!hook||!/^use[A-Z]/.test(hook)||selectors.includes(hook),'hook '+hook);
      lines.push(ts.isArrowFunction(init)?'const '+name+' = '+raw(init)+';':'let '+name+' = $derived('+raw(init)+');');
    }
  }
  requirePopup(replaced.size===Object.keys(bindings).length&&skipped.size===skip.length,'missing bindings in '+fn.name.text);
  if(beforeReturn)lines.push(beforeReturn);
  return lines.join('\n');
}

export function popupHookModule(sources,base) {
  const grace=popupTree('pointer-grace.ts',sources.get(base+'pointer-grace.ts'));
  const sub=popupTree('useMenuSubmenu.ts',sources.get(base+'useMenuSubmenu.ts'));
  const gr=namedFunction(grace,'usePointerGrace'),su=namedFunction(sub,'useMenuSubmenu');
  const constant=grace.statements.find(n=>ts.isVariableStatement(n)&&n.declarationList.declarations[0].name.text==='POINTER_GRACE_MS');
  requirePopup(constant,'grace delay');
  let graceBody=popupBody(gr,{bindings:{closeRef:init=>{requirePopup(raw(init)==='useRef(close)','close ref');return 'const closeRef = {get current(){return close;}};';}},inHook:true});
  const bindOptions=raw(su.body.statements[0].declarationList.declarations[0].name);
  const subBody=popupBody(su,{inHook:true,bindings:{
    [bindOptions]:init=>{requirePopup(raw(init)==='options','submenu options');return 'let '+bindOptions+' = $derived(options());';},
    // React mints a second useId here; Svelte derives it from the menu's one $props.id() as `<id>x1`.
    anchorId:init=>{requirePopup(raw(init).startsWith('useId().replace('),'submenu ID');return 'const anchorId = '+raw(init).replace('useId()',"(menuId + 'x1')")+';';},
    active:init=>{requirePopup(raw(init)==='document.activeElement','pre-commit focus');return 'let active = $derived.by(() => { void open; void items; void footer; void expanded; void needsPage; return document.activeElement; });';},
    collapseFrom:init=>{
      const expr=raw(init);
      requirePopup(expr.includes('event.target.closest('),'submenu focus target');
      return 'const collapseFrom = '+expr.replace('event.target.closest(', '(event.target instanceof Element ? event.target : event.target?.parentElement)?.closest(').replace('row === null','row == null')+';';
    },
  },beforeReturn:'$effect.pre(() => { void restoreInvalidatedFocus; void backWasFocused; });'});
  const result=su.body.statements.at(-1).expression;
  requirePopup(ts.isObjectLiteralExpression(result),'submenu result');
  const accessors=result.properties.map(p=>{
    if(ts.isShorthandPropertyAssignment(p))return 'get '+raw(p.name)+'(){return '+raw(p.name)+';}';
    requirePopup(ts.isPropertyAssignment(p)&&ts.isArrowFunction(p.initializer),'submenu method');
    return raw(p);
  });
  return 'import {untrack} from "svelte";\nimport {submenuNeedsPage} from "./ported/'+base+'menu-submenu-position.ts";\n'
    +'import {menuPopupSelector} from "./primitives/modal-layer.ts";\nimport {popupRef,popupDomRef} from "./primitives/popup-dom.svelte.js";\n'
    +raw(constant)+'\n'+raw(namedFunction(sub,'menuHoverAllowed'))+'\nexport function usePointerGrace(close){\n'
    +graceBody+'\n'+raw(gr.body.statements.at(-1))+'\n}\nexport function useMenuSubmenu(options,menuId){\n'
    +subBody+'\nreturn {'+accessors.join(',\n')+'};\n}\n';
}
