import ts from 'typescript';
import {clientValueSource} from './client-values.mjs';
const base = 'packages/client/ui-sidebar-right/src/client/';
export function guideSlots(sources) {
  const read = p => ts.createSourceFile(p,sources.get(base+p).toString(),ts.ScriptTarget.Latest,true);
  const body = read('tabs/guide/GuideBody.tsx'), main=read('index.ts'), info=read('tab-info.ts');
  function single(scope,predicate,role) {
    const found=[];
    function search(node) {if (predicate(node)) found.push(node); else ts.forEachChild(node,search);}
    search(scope); if(found.length!==1)throw Error('Unsupported guide '+role);
    return found[0];
  }
  const variable = (scope,n) => single(scope,d=>ts.isVariableDeclaration(d)&&d.name.text===n,n).initializer;
  const fn = n => single(body,d=>ts.isFunctionDeclaration(d)&&d.name.text===n,n);
  const call = (scope,name) => single(scope,d=>ts.isCallExpression(d)&&d.expression.getText()===name,name);
  const menu = single(fn('GuideBody'),n=>ts.isJsxSelfClosingElement(n)&&n.tagName.getText()==='GuideMoreMenu','More row');
  const prop = (node,name)=>single(node.attributes,a=>ts.isJsxAttribute(a)&&a.name.text===name,name).initializer.expression;
  const renderCard=call(fn('GuideBody'),'renderSlot'), renderGuide=call(fn('GuideBody'),'renderSlotChain'), actions=call(fn('GuideMoreMenu'),'renderSlot');
  const callWithFallback = (node,opts) => {
    const fields=opts.properties.filter(v=>v.name?.text!=='fallback');
    if(fields.length+1!==opts.properties.length) throw Error('Missing guide fallback');
    return node.expression.getText()+'('+[...node.arguments].slice(0,2).map(n=>n.getText()).join(',')+',{'+fields.map(v=>v.getText()).join(',')+'})';
  };
  let opts=variable(fn('GuideBody'),'options');
  if(ts.isSatisfiesExpression(opts)) opts=opts.expression;
  if(!ts.isObjectLiteralExpression(opts) || renderGuide.arguments[2].getText()!=='options')throw Error('Unsupported guide chain options');
  const store=n=>variable(main,n).getText();
  const scope = single(main, n=>ts.isPropertyAssignment(n)&&n.name?.text==='sidebar.right.pane.tab'&&ts.isObjectLiteralExpression(n.initializer),'tab scope contract').parent;
  const seats = scope.properties.filter(p=>['sidebar.right.pane.tab','sidebar.right.pane.tab.title'].includes(p.name?.text));
  if(seats.length!==2)throw Error('Missing tab scope declarations');
  return clientValueSource([
    "import {createGuidePins,FIXED_GUIDE_KIND,guideEntryId} from './client-modules/"+base+"tabs/guide/guide-pins.js';",
    "import {GUIDE_ID} from './client-modules/"+base+"tabs/guide/definition.js';",
    "import {tabInfoFactory} from './sidebar-tab-info.js';",
    "import GuideBody from './GuideBody.svelte';","import GuideTitle from './GuideTitle.svelte';",
    'const guideTabInfoFactory='+variable(info,'guideTabInfoFactory').getText()+';',
    'export const tabSeats={'+seats.map(s=>s.getText()).join(',')+'};',
    'const NS='+store('NS')+';',
    'export function registerGuide(ctx,tabs){const guidePins='+store('guidePins')+'; const guideInjected='+store('guideInjected')+
      ';const dropBody='+store('disposeGuide')+';try{const dropTitle='+store('disposeGuideTitle')+
      ';return ()=>{dropTitle();dropBody();};}catch(error){dropBody();throw error;}}',
    'export function guideChain(renderSlotChain,useTabInfo){return '+callWithFallback(renderGuide,opts)+';}',
    'export function guideCardSlot(renderSlot,entry,description,useTabInfo){return '+callWithFallback(renderCard,renderCard.arguments[2])+';}',
    'export function guideActionsSlot(renderSlot,entries,onOpen,onPinnedChange,onDismiss){return '+actions.getText()+';}',
    'export function moreProps(t,entries,unpinned,open,setPinned){return {'+['label','entries','onOpen','onPinnedChange'].map(n=>n+':'+prop(menu,n).getText()).join(',')+'};}'
  ].join('\n'));
}
