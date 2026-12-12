import ts from 'typescript';
import {mountedPartCall} from './product-view-part-call.mjs';
import {popupBody,popupTree,namedFunction,raw,requirePopup,unwrap,containsJsx} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';

const client = 'packages/client/ui-theme/src/client/';
const primitive = '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
const names = ['AppearanceRow','FontSettingsGroup','FontFamilyRow','FontSizeRow'];

// Source React handlers receive a synthetic event. The port dispatches the native
// KeyboardEvent. Only remove the enclosing event for the two IME guard reads.
function nativeKeyboard(tree) {
  const transform = ts.transform(tree,[context => root => {
    function visit(node) {
      if (ts.isPropertyAccessExpression(node) && ts.isPropertyAccessExpression(node.expression)
          && node.expression.name.text === 'nativeEvent') {
        const {expression} = node.expression;
        requirePopup(ts.isIdentifier(expression) && expression.text === 'event'
          && ['isComposing','keyCode'].includes(node.name.text),'keyboard event property');
        return ts.factory.updatePropertyAccessExpression(node,expression,node.name);
      }
      return ts.visitEachChild(node,visit,context);
    }
    return visit(root);
  }]);
  try {
    const text = ts.createPrinter().printFile(transform.transformed[0]);
    return ts.createSourceFile(tree.fileName,text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  } finally { transform.dispose(); }
}

function component(name,tree) {
  const fn = namedFunction(tree,name), body = [...fn.body.statements];
  const ret = body.pop();
  requirePopup(ts.isReturnStatement(ret) && fn.parameters.length === 1,'theme component signature');
  const imports = [], local = [], snippets = [], calls = Object.create(null);
  for (const node of tree.statements) {
    if (ts.isVariableStatement(node)) { local.push(raw(node)); continue; }
    if (node === fn) continue;
    requirePopup(ts.isImportDeclaration(node),'theme module declaration in '+name);
    const path = node.moduleSpecifier.text, clause = raw(node.importClause);
    if (path === 'react') {
      requirePopup(node.importClause.namedBindings.elements.every(e=>['useId','useState'].includes(e.name.text)),'theme react hooks');
      continue;
    }
    if (path === 'clsx') imports.push(raw(node));
    else if (path.endsWith('.module.css')) imports.push('import '+clause+' from "../ported/'+client+path.slice(2)+'";');
    else if (path === '../theme-settings.ts') imports.push('import '+clause+' from "./theme-settings.js";');
    else if (path === '@deepseek-ai/dsh-client-ui-primitives/client') {
      for (const entry of node.importClause.namedBindings.elements) {
        const symbol = entry.name.text;
        if (symbol === 'Input') imports.push('import Input from "../primitives/Input.svelte";');
        else {
          requirePopup(symbol.startsWith('Icon') && !entry.propertyName,'theme glyph '+symbol);
          imports.push('import { '+symbol+' } from "'+primitive+'";');
        }
      }
    } else {
      const symbol = path.slice(2,-4);
      requirePopup(names.includes(symbol) && clause === '{ '+symbol+' }','theme component import '+path);
      imports.push('import '+symbol+' from "./'+symbol+'.svelte";');
    }
  }
  const partImports=new Set();
  const markup = popupMarkup(name,calls,{sourceKeys:true,componentSpread:new Set(names),expression:node=>
    ['FontSizeRow','FontFamilyRow'].includes(name)?mountedPartCall(node,{name:name+'RowTextMarkup',classKey:'rowText',imports:partImports,
      path:client+name+'.tsx',target:'app/src/theme/'+name+'.svelte'}):undefined});
  const statements = [];
  for (const stmt of body) {
    if (!containsJsx(stmt)) { statements.push(stmt); continue; }
    requirePopup(ts.isVariableStatement(stmt) && stmt.declarationList.declarations.length===1,'theme local template');
    const d = stmt.declarationList.declarations[0], cb = d.initializer, id = d.name.text;
    requirePopup(ts.isIdentifier(d.name) && ts.isArrowFunction(cb) && !ts.isBlock(cb.body)
      && cb.parameters.every(p=>ts.isIdentifier(p.name) && !p.initializer && !p.dotDotDotToken),'theme snippet '+id);
    calls[id] = node => '{@render '+id+'('+node.arguments.map(raw).join(', ')+')}';
    snippets.push('{#snippet '+id+'('+cb.parameters.map(p=>raw(p.name)).join(', ')+')}'+markup.render(unwrap(cb.body))+'{/snippet}');
  }
  const script = popupBody({...fn,body:{statements}},{selectors:['useStore']});
  const view = markup.render(ret.expression);
  if (markup.helpers.has('primaryClick')) imports.push('import {primaryClick} from "../primitives/control-dom.js";');
  return '<script>\n'+imports.join('\n')+'\n'+[...partImports,...local].join('\n')+'\nlet '+raw(fn.parameters[0].name)+' = $props();\n'
    +script+'\n</script>\n'+snippets.join('\n')+'\n'+view+'\n';
}

export function themeViews(sources) {
  const output = new Map(), dir = 'app/src/theme/';
  for (const name of names) {
    const path = client+name+'.tsx', tree = popupTree(path,sources.get(path));
    output.set(dir+name+'.svelte',component(name,nativeKeyboard(tree)));
    output.set(dir+name+'.js','export {default as '+name+'} from "./'+name+'.svelte";\n');
  }
  return output;
}
