import ts from 'typescript';
import {posix} from 'node:path';
import {popupTree,namedFunction,raw,requirePopup,unwrap} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';
import {mountedPartCall} from './product-view-part-call.mjs';

const primitives='@deepseek-ai/dsh-client-ui-primitives/client';
const base='app/src/';
export const guideBodyPath='packages/client/ui-sidebar-right/src/client/tabs/guide/GuideBody.tsx';

function relative(target,owner){
  const path=posix.relative(posix.dirname(target),owner);
  return path.startsWith('.')?path:'./'+path;
}

export function controlledSlotMenu(tree,{path,target,name,components=[],part}) {
  const fn=namedFunction(tree,name);
  const check=(ok,why)=>requirePopup(ok,name+' '+why);
  const args=fn.parameters[0]?.name;
  check(fn.parameters.length===1&&ts.isObjectBindingPattern(args)&&args.elements.every(e=>
    ts.isIdentifier(e.name)&&!e.initializer&&!e.dotDotDotToken&&!e.propertyName),'destructured owner props');
  const props=new Set(args.elements.map(e=>e.name.text));
  const declared=s=>ts.isVariableStatement(s)&&(s.declarationList.flags&ts.NodeFlags.Const)&&
    s.declarationList.declarations.length===1&&s.declarationList.declarations[0];
  check(fn.body.statements.length===3,'state, close callback and return');
  const [state,close,last]=fn.body.statements;
  const binding=declared(state),dismiss=declared(close);
  const init=binding?.initializer,cb=dismiss?.initializer;
  check(binding&&ts.isArrayBindingPattern(binding.name)&&binding.name.elements.length===2&&
    binding.name.elements.every(e=>ts.isBindingElement(e)&&ts.isIdentifier(e.name)&&!e.initializer&&!e.dotDotDotToken)&&
    ts.isCallExpression(init)&&ts.isIdentifier(init.expression)&&init.arguments.length===1&&
    init.arguments[0].kind===ts.SyntaxKind.FalseKeyword,'boolean state');
  const [flag,set]=binding.name.elements.map(e=>e.name.text);
  const imports=new Map(),script=new Set();
  for(const row of tree.statements.filter(ts.isImportDeclaration)){
    const spec=row.moduleSpecifier.text,clause=row.importClause;
    if(clause?.name)imports.set(clause.name.text,[spec,'default']);
    for(const e of clause?.namedBindings?.elements??[])imports.set(e.name.text,[spec,(e.propertyName??e.name).text]);
  }
  const isImport=(id,spec,original)=>imports.get(id)?.[0]===spec&&imports.get(id)[1]===original&&!props.has(id);
  check(isImport(init.expression.text,'react','useState'),'React state binding');
  const setterCall=(e)=>e&&ts.isCallExpression(e)&&!e.questionDotToken&&e.expression.text===set&&e.arguments.length===1;
  const exprBody=e=>ts.isBlock(e.body)&&e.body.statements.length===1&&ts.isExpressionStatement(e.body.statements[0])
    ? e.body.statements[0].expression:e.body;
  check(dismiss&&ts.isIdentifier(dismiss.name)&&ts.isArrowFunction(cb)&&!cb.modifiers?.length&&!cb.parameters.length&&
    setterCall(exprBody(cb))&&exprBody(cb).arguments[0].kind===ts.SyntaxKind.FalseKeyword,'dismiss callback');
  const closeName=dismiss.name.text;
  check(ts.isReturnStatement(last)&&last.expression,'menu return');
  const menu=unwrap(last.expression);
  check(ts.isJsxElement(menu)&&isImport(raw(menu.openingElement.tagName),primitives,'Menu'),'controlled Menu owner');
  const prop=(el,key)=>el.attributes.properties.find(a=>ts.isJsxAttribute(a)&&a.name.text===key)?.initializer?.expression;
  check(prop(menu.openingElement,'open')?.text===flag&&prop(menu.openingElement,'onClose')?.text===closeName,'Menu open/close ownership');
  const children=menu.children.filter(k=>!ts.isJsxText(k)||k.text.trim());
  const slot=children.length===1&&ts.isJsxExpression(children[0])&&children[0].expression;
  check(slot&&ts.isCallExpression(slot)&&!slot.questionDotToken&&props.has(slot.expression.text)&&
    slot.arguments.length===2&&ts.isStringLiteral(slot.arguments[0])&&ts.isObjectLiteralExpression(slot.arguments[1])&&
    slot.arguments[1].properties.every(p=>ts.isShorthandPropertyAssignment(p)&&(props.has(p.name.text)||p.name.text===closeName)),
    'declarative slot request');
  const sourceCss=tree.statements.filter(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text.endsWith('.module.css')&&s.importClause?.name);
  check(sourceCss.length===1,'stylesheet owner');
  const css=sourceCss[0].importClause.name.text;
  check(![...props,flag,set,closeName,'ForwardSlot'].includes(css),'stylesheet binding');
  const from=(id,owner)=>script.add('import '+id+' from '+JSON.stringify(owner)+';');
  from(css,relative(target,base+'ported/'+posix.join(posix.dirname(path),sourceCss[0].moduleSpecifier.text)));
  from('ForwardSlot',relative(target,base+'ForwardSlot.svelte'));
  const owners=[
    {from:primitives,export:'Menu',target:base+'primitives/Menu.svelte'},
    {from:primitives,export:'Tooltip',target:base+'primitives/Tooltip.svelte'},...components];
  const anchor=prop(menu.openingElement,'anchor');
  check(anchor,'menu anchor');
  let toggles=0;
  function inspect(n){
    if(ts.isJsxSpreadAttribute(n))check(false,'spread attribute');
    if(ts.isJsxAttribute(n)){
      check(!['ref','key','style','dangerouslySetInnerHTML'].includes(n.name.text),'unsupported attribute '+n.name.text);
      if(n.name.text.startsWith('on')&&n.name.text!=='onClose'){
        const click=n.initializer?.expression;
        check(n.name.text==='onClick'&&n.parent.parent.tagName.text==='button'&&ts.isArrowFunction(click)&&
          !click.modifiers?.length&&!click.parameters.length&&ts.isBlock(click.body),'button click handler');
        const steps=click.body.statements;
        check(steps.length>0&&steps.every(ts.isExpressionStatement),'button click sequence');
        for(const step of steps.slice(0,-1)){
          const e=step.expression;
          check(ts.isCallExpression(e)&&props.has(e.expression.text)&&e.arguments.every(v=>ts.isObjectLiteralExpression(v)&&
            v.properties.every(p=>ts.isPropertyAssignment(p)&&ts.isStringLiteral(p.initializer))),'owner click callback');
        }
        const e=steps.at(-1).expression,update=setterCall(e)&&e.arguments[0];
        check(update&&ts.isArrowFunction(update)&&!update.modifiers?.length&&update.parameters.length===1&&
          ts.isIdentifier(update.parameters[0].name)&&!update.parameters[0].initializer&&
          ts.isPrefixUnaryExpression(update.body)&&update.body.operator===ts.SyntaxKind.ExclamationToken&&
          update.body.operand.text===update.parameters[0].name.text,'functional boolean toggle');
        toggles++; return;
      }
    }
    if(ts.isJsxExpression(n)&&n.expression===slot)return;
    if(ts.isCallExpression(n))check(isImport(n.expression.text,'clsx','default'),'unproven render call');
    if(ts.isArrowFunction(n)||ts.isFunctionExpression(n)||ts.isNewExpression(n)||ts.isPostfixUnaryExpression(n)||
      ts.isPrefixUnaryExpression(n)||ts.isAwaitExpression(n)||ts.isDeleteExpression(n))check(false,'unproven render operation');
    if(ts.isBinaryExpression(n))check(n.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken,'render operator');
    if(ts.isPropertyAccessExpression(n))check(n.expression.text===css,'stylesheet member');
    if(ts.isElementAccessExpression(n))check(false,'computed member');
    if(ts.isJsxOpeningElement(n)||ts.isJsxSelfClosingElement(n)){
      const tag=n.tagName.getText();
      check(tag==='button'||tag==='span'||owners.some(o=>isImport(tag,o.from,o.export)),'supported element '+tag);
    }
    if(ts.isIdentifier(n)){
      // Only references within replayed JSX expressions must resolve. JSX tag
      // bindings are checked separately against the original module imports.
      const parent=n.parent;
      if(![parent.tagName,parent.name].includes(n)&&!props.has(n.text)&&![flag,closeName,css].includes(n.text)){
        if(isImport(n.text,'clsx','default'))from(n.text,'clsx');
        else check(false,'unbound expression '+n.text);
      }
    }
    ts.forEachChild(n,inspect);
  }
  inspect(menu);
  check(toggles===1,'one anchor toggle');
  const locals=new Set([...props,flag,set,closeName,...imports.keys()]);
  let view='menuRender';while(locals.has(view))view+='_';
  let next='next';while(locals.has(next))next+='_';
  const converter=popupMarkup(name,{},{
    expression(n){
      if(n===slot)return '<ForwardSlot request={'+view+'.request}/>';
      if(part)return mountedPartCall(n,{...part,imports:script,path,target});
    },
  });
  let markup=converter.render(menu);
  for(const tag of converter.imports){
    const owner=owners.find(o=>isImport(tag,o.from,o.export));
    check(owner,'resolved component '+tag);
    check(owner.export!=='Tooltip'||tag==='Tooltip','Tooltip anchor interface');
    from(owner.named?'{'+owner.export+(tag===owner.export?'':' as '+tag)+'}':tag,relative(target,owner.target));
  }
  if(converter.helpers.has('primaryClick'))from('{primaryClick}',relative(target,base+'primitives/control-dom.js'));
  // The original constructs the slot request for every owner render, including
  // a closed menu. Preserve that timing and each render's dismiss identity.
  const onClose='onClose={'+closeName+'}';
  check(markup.includes(onClose),'close attribute');
  markup=markup.replace(onClose,'onClose={'+view+'.close}');
  return '<script>\n'+[...script,'let '+raw(args)+' = $props();','let '+flag+' = $state.raw(false);',
    'function '+set+'('+next+') { '+flag+' = typeof '+next+' === "function" ? '+next+'('+flag+') : '+next+'; }',
    'let '+view+' = $derived.by(() => {','  '+[flag,...props].map(p=>'void '+p+';').join(' '),
    '  const '+closeName+' = '+raw(cb)+';','  return {close: '+closeName+', request: '+raw(slot)+'};','});',
    '$effect.pre(() => { void '+view+'; });'].join('\n')+'\n</script>\n'+markup+'\n';
}

export function guideMoreMenu(source) {
  return controlledSlotMenu(popupTree(guideBodyPath,source),{
    path:guideBodyPath,target:base+'GuideMoreMenu.svelte',name:'GuideMoreMenu',
    components:[{from:'./GuideMoreIcon.tsx',export:'GuideMoreIcon',target:base+'translated/port_guidemoreicon_bd12eafa52ac/GuideMoreIcon.svelte'}],
    part:{name:'GuideMoreMenuEntryTextMarkup',classKey:'entryText'},
  });
}
