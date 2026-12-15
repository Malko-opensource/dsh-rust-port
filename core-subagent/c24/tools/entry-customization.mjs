import ts from 'typescript';
const base = 'packages/client/ui-entry-customization/src/client/';
export function entryMenu(sources) {
  const file=base+'EntryMenuContent.tsx', tree=ts.createSourceFile(file,sources.get(file).toString(),ts.ScriptTarget.Latest,true);
  const fn=tree.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name.text==='EntryMenuContent');
  if (!fn || fn.body.statements.length !== 3 || tree.parseDiagnostics.length) throw Error('Unsupported entry menu state');
  const locals=fn.body.statements.slice(0,-1).map(s=>{
    const decl=s.declarationList?.declarations[0];
    if (!decl || !ts.isIdentifier(decl.name)) throw Error('Invalid entry menu binding');
    return 'const '+decl.name.text+'=$derived('+decl.initializer.getText()+');';
  });
  const icons=new Set(), ui=new Set(['MenuItemButton','Tooltip','Button']);
  const text=n=>n.getText(tree);
  const unwrap=n=>ts.isParenthesizedExpression(n)?unwrap(n.expression):n;
  const attr=(tag,name)=>tag.attributes.properties.find(a=>a.name?.text===name);
  let serial=0;
  function render(raw, tooltip=false) {
    if(!raw)return '';
    if(ts.isJsxExpression(raw))return render(raw.expression);
    const n=unwrap(raw);
    if(ts.isJsxText(n)){if(n.text.trim())throw Error('Unexpected entry menu text');return '';}
    if(ts.isJsxFragment(n))return n.children.map(c=>render(c)).join('');
    if(ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken)
      return '{#if '+text(n.left)+'}'+render(n.right)+'{/if}';
    if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)&&n.expression.name.text==='map') {
      const arrow=n.arguments[0], result=unwrap(arrow.body), key=attr(result.openingElement,'key');
      if(!ts.isArrowFunction(arrow)||!key?.initializer?.expression||arrow.parameters.length!==1)throw Error('Unsupported menu row list');
      return '{#each '+text(n.expression.expression)+' as '+text(arrow.parameters[0])+' ('+text(key.initializer.expression)+')}'+render(result)+'{/each}';
    }
    if(ts.isCallExpression(n)&&n.expression.getText()==='renderFactorySlot')return '{@render '+text(n)+'}';
    if(!ts.isJsxElement(n)&&!ts.isJsxSelfClosingElement(n))return '{'+text(n)+'}';
    const tag=ts.isJsxElement(n)?n.openingElement:n, name=text(tag.tagName);
    if(/^Icon\w+$/.test(name))icons.add(name);
    else if(!ui.has(name)&&!['span','div'].includes(name))throw Error('Unknown entry menu tag '+name);
    let prefix='', attributes=[];
    for(const a of tag.attributes.properties){
      if(!ts.isJsxAttribute(a))throw Error('Unsupported entry menu attribute spread');
      const k=a.name.text,v=a.initializer;
      if(k==='key')continue;
      if(k==='icon') {
        let icon=unwrap(v.expression), condition;
        if(ts.isConditionalExpression(icon)){
          if(icon.whenFalse.getText()!=='undefined')throw Error('Unsupported optional menu icon');
          condition=text(icon.condition);icon=unwrap(icon.whenTrue);
        }
        const id='entryIcon'+serial++;
        prefix+='{#snippet '+id+'()}'+render(icon)+'{/snippet}';
        attributes.push('icon={'+(condition?condition+' ? '+id+' : undefined':id)+'}');continue;
      }
      if(k==='onClick'&&tooltip){attributes.push('{attach}', '{...events({onclick:'+text(v.expression)+'})}');continue;}
      const mapped=k==='className'&&['div','span'].includes(name)?'class':k;
      attributes.push(mapped+(v?'='+text(v):''));
    }
    const kids=ts.isJsxElement(n)?[...n.children]:[];
    let inside;
    if(name==='Tooltip'){
      const meaningful=kids.filter(c=>!ts.isJsxText(c));
      if(meaningful.length!==1||meaningful[0].openingElement?.tagName.getText()!=='Button')throw Error('Unexpected menu tooltip anchor');
      inside='{#snippet children(attach,events)}'+render(meaningful[0],true)+'{/snippet}';
    }else inside=kids.map(c=>render(c)).join('');
    return prefix+'<'+[name,...attributes].join(' ')+'>'+inside+'</'+name+'>';
  }
  const markup=render(fn.body.statements.at(-1).expression);
  return ['<script>',"import MenuItemButton from './primitives/MenuItemButton.svelte';",
    "import Tooltip from './primitives/Tooltip.svelte';","import Button from './primitives/Button.svelte';",
    "import css from './ported/"+base+"EntryMenu.module.css';",
    'import {'+[...icons].join(',')+"} from './ported/packages/client/ui-primitives/src/client/icons/index.ts';",
    'let '+text(fn.parameters[0].name)+'=$props();',...locals,'</script>',markup,''].join('\n');
}
