import ts from 'typescript';
import {pluginConfig} from './plugin-config.mjs';

export const themeSettingsPath = 'packages/client/ui-theme/src/theme-settings.ts';
export const themeHostPath = 'packages/client/ui-theme/src/index.ts';
export const themeBootPath = 'packages/client/ui-theme/src/boot-theme.ts';
export const themePreloadPath = 'apps/desktop/src/preload-theme.ts';

function source(sources, path) {
  const tree = ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  if (tree.parseDiagnostics.length) throw Error('Invalid theme source '+path);
  return tree;
}
function declaration(tree, name) {
  for (const stmt of tree.statements) {
    if (ts.isFunctionDeclaration(stmt) && stmt.name?.text===name) return stmt;
    if (ts.isVariableStatement(stmt) && stmt.declarationList.flags & ts.NodeFlags.Const)
      for (const d of stmt.declarationList.declarations) if (d.name.getText(tree)===name) return d;
  }
  throw Error('Missing declaration '+tree.fileName+' '+name);
}
function check(ok) {
  if (!ok) throw Error('Unsupported desktop theme source shape');
}
function strip(n) {
  while (ts.isAsExpression(n) || ts.isSatisfiesExpression(n) || ts.isParenthesizedExpression(n)) n=n.expression;
  return n;
}
function javascript(input) {
  return ts.transpileModule(input,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
}

// Inline named immutable inputs and single-return schema constructors into the
// existing validator compiler. Only read a property actually declared by a literal.
export function desktopThemeSchema(sources) {
  const tree=source(sources,themeHostPath), settings=source(sources,themeSettingsPath);
  const imports=new Map();
  for (const stmt of tree.statements) {
    if (!ts.isImportDeclaration(stmt) || stmt.moduleSpecifier.text!=='./theme-settings.ts' || stmt.importClause?.isTypeOnly) continue;
    for (const e of stmt.importClause.namedBindings.elements) if (!e.isTypeOnly) imports.set(e.name.text,(e.propertyName??e.name).text);
  }
  const active=new Set(), needed=new Set();
  function withDecl(name,action) {
    check(!active.has(name)); active.add(name); needed.add(name);
    try { return action(declaration(settings,name)); } finally { active.delete(name); }
  }
  function data(raw, env, module) {
    const n=strip(raw);
    if (ts.isStringLiteralLike(n)) return n.text;
    if (ts.isNumericLiteral(n)) return Number(n.text);
    if (ts.isIdentifier(n)) {
      if (env.has(n.text)) return env.get(n.text);
      const key=module===settings ? n.text : imports.get(n.text);
      check(key);
      return withDecl(key,d=>data(d.initializer,new Map(),settings));
    }
    if (ts.isArrayLiteralExpression(n)) return n.elements.flatMap(e=> {
      if (!ts.isSpreadElement(e)) return [data(e,env,module)];
      const value=data(e.expression,env,module); check(Array.isArray(value)); return value;
    });
    if (ts.isPropertyAccessExpression(n) && !n.questionDotToken) {
      const obj=data(n.expression,env,module); check(Object.hasOwn(obj,n.name.text)); return obj[n.name.text];
    }
    if (ts.isObjectLiteralExpression(n)) return Object.fromEntries(n.properties.map(p=>{
      check(ts.isPropertyAssignment(p) && ts.isIdentifier(p.name)); return [p.name.text,data(p.initializer,env,module)];
    }));
    throw Error('Unsupported theme constant '+n.getText(module));
  }
  function emit(raw,env,module) {
    const n=strip(raw);
    if (ts.isCallExpression(n) && !n.questionDotToken) {
      if (ts.isIdentifier(n.expression)) {
        const name=imports.get(n.expression.text);
        return withDecl(name,fn=>{
          check(ts.isFunctionDeclaration(fn) && fn.body?.statements.length===1 &&
            ts.isReturnStatement(fn.body.statements[0]) && fn.parameters.length===n.arguments.length);
          const args=new Map(fn.parameters.map((p,i)=>[p.name.getText(settings),data(n.arguments[i],env,module)]));
          return emit(fn.body.statements[0].expression,args,settings);
        });
      }
      check(ts.isPropertyAccessExpression(n.expression) && !n.expression.questionDotToken);
      const base=n.expression.expression;
      const root=ts.isIdentifier(base) && base.text==='z' ? 'z' : emit(base,env,module);
      return root+'.'+n.expression.name.text+'('+n.arguments.map(a=>emit(a,env,module)).join(',')+')';
    }
    if (ts.isObjectLiteralExpression(n)) return '{'+n.properties.map(p=>{
      check(ts.isPropertyAssignment(p) && ts.isIdentifier(p.name));
      return JSON.stringify(p.name.text)+':'+emit(p.initializer,env,module);
    }).join(',')+'}';
    return JSON.stringify(data(n,env,module));
  }
  const expr=emit(declaration(tree,'Config').initializer,new Map(),tree);
  const [row]=pluginConfig(themeHostPath,"import z from '@deepseek-ai/schemastery'; export const Config="+expr,undefined,true)??[];
  check(row && row.schema.type==='object');
  // Original declarations are re-evaluated only by the Windows differential harness.
  row.themeInputs=[...needed];
  row.themeImports=[...imports].filter(([,original])=>needed.has(original));
  return row;
}

export function desktopThemeDocuments(sources) {
  const boot=source(sources,themeBootPath), settings=source(sources,themeSettingsPath);
  const preload=source(sources,themePreloadPath);
  const keep=(tree,names)=>names.map(name=>{
    const d=declaration(tree,name);
    return ts.isVariableDeclaration(d) ? 'const '+d.getText(tree)+';' : d.getText(tree).replace(/^export\s+/,'');
  }).join('\n');
  const body=declaration(boot,'bootThemeBodyScript').body;
  const [size,family,ret]=body.statements;
  check(body.statements.length===3 && ts.isReturnStatement(ret) && ts.isTemplateExpression(ret.expression));
  // Lift the pinned script template into ordinary JS. Stringified slots become
  // expressions, and the mapped statements become loops. No runtime eval.
  function lift(tpl,slot) {
    check(ts.isTemplateExpression(tpl));
    return tpl.head.text+tpl.templateSpans.map(s=>slot(s.expression)+s.literal.text).join('');
  }
  function quoted(node) {
    check(ts.isCallExpression(node) && node.expression.getText(boot)==='JSON.stringify' && node.arguments.length===1);
    return '('+node.arguments[0].getText(boot)+')';
  }
  function loop(stmt,family) {
    const init=stmt.declarationList.declarations[0].initializer;
    check(ts.isCallExpression(init) && init.expression.name.text==='join' && init.arguments[0].text==='');
    const map=init.expression.expression;
    check(ts.isCallExpression(map) && map.expression.getText(boot)===(family?'FONT_ROLES.flatMap':'FONT_ROLES.map'));
    const fn=map.arguments[0]; check(ts.isArrowFunction(fn) && fn.parameters.length===1);
    let inner;
    if (!family) inner=lift(fn.body,quoted);
    else {
      const [decl,r]=fn.body.statements;
      check(fn.body.statements.length===2 && ts.isVariableStatement(decl) && ts.isReturnStatement(r));
      const cond=r.expression;
      check(ts.isConditionalExpression(cond) && ts.isArrayLiteralExpression(cond.whenTrue) && !cond.whenTrue.elements.length &&
        ts.isArrayLiteralExpression(cond.whenFalse) && cond.whenFalse.elements.length===1);
      inner=decl.getText(boot)+';\nif (!('+cond.condition.getText(boot)+')) {'+lift(cond.whenFalse.elements[0],quoted)+'\n}';
    }
    return '\nfor (const '+fn.parameters[0].name.getText(boot)+' of FONT_ROLES) {'+inner+'\n}\n';
  }
  const bodyCode=lift(ret.expression,n=>n.getText(boot)==='sizes'?loop(size,false):
    n.getText(boot)==='families'?loop(family,true):quoted(n).replace('(preference)','stored'));
  const settingsDecls=keep(settings,['FONT_SIZE_FIELD','FONT_SIZE_MIN','FONT_SIZE_MAX','DEFAULT_FONT_SIZE','FONT_ROLES',
    'FONT_SIZE_SPECS','FONT_FAMILY_FIELDS','fontFamilyVariable','GENERIC_FAMILIES','normalizeFontFamily']);
  const init=javascript(settingsDecls+'\n'+keep(boot,['LIGHT_BACKGROUND','DARK_BACKGROUND','bootThemeStyle'])+
    '\nfunction start(config) {'+
    '\nconst stored=config.preference; const fontSizes={}, fontFamilies={};'+
    '\nfor (const role of FONT_ROLES) { fontSizes[role]=config[FONT_SIZE_SPECS[role].field]; fontFamilies[role]=config[FONT_FAMILY_FIELDS[role]]; }'+
    '\nlet styled=false; function install() {'+
    '\nif(document.head && !styled) { const style=document.createElement("style"); style.textContent=bootThemeStyle(stored); document.head.prepend(style); styled=true; }'+
    '\nif (!styled || !document.body) return false;\n'+bodyCode+
    '\nconst media=typeof matchMedia==="function" && matchMedia("(prefers-color-scheme: dark)");'+
    '\nif (media) { const follow=()=>{ if(document.documentElement.dataset.dsThemeSource==="system") document.body.toggleAttribute("data-ds-dark-theme",media.matches); }; media.addEventListener("change",follow); window.addEventListener("pagehide",()=>media.removeEventListener("change",follow),{once:true}); }'+
    '\nreturn true; }\nif (!install()) { const obs=new MutationObserver(()=>{if(install()) obs.disconnect();}); obs.observe(document,{childList:true,subtree:true}); }\n}');
  const injections=declaration(boot,'bootThemeInjections').body.statements;
  check(injections.length===1 && ts.isReturnStatement(injections[0]) && ts.isArrayLiteralExpression(injections[0].expression));
  const rows=injections[0].expression.elements;
  const shape=row=>ts.isObjectLiteralExpression(row) && Object.fromEntries(row.properties.map(p=>{
    check(ts.isPropertyAssignment(p) && ts.isIdentifier(p.name));
    return [p.name.text,ts.isStringLiteral(p.initializer)?p.initializer.text:p.initializer.getText(boot)];
  }));
  const head=shape(rows[0]), tail=shape(rows[1]);
  check(rows.length===2 && head.kind==='style' && head.text==='bootThemeStyle(preference)' &&
    tail.kind==='script' && tail.placement==='body' && tail.text==='bootThemeBodyScript(preference, fontSizes, fontFamilies)');
  const observer=declaration(preload,'syncNativeTheme');
  check(preload.statements.length===4 && preload.statements.every(stmt=>
    stmt===observer || ts.isVariableStatement(stmt) && stmt.declarationList.declarations.length===1 &&
    stmt.declarationList.declarations[0].name.getText(preload)==='THEME_SOURCE_ATTRIBUTE' ||
    ts.isImportDeclaration(stmt) && (stmt.moduleSpecifier.text==='electron' && stmt.importClause.getText(preload)==='{ ipcRenderer }' ||
      stmt.moduleSpecifier.text==='./ipc.ts' && stmt.importClause.getText(preload)==='{ DESKTOP_IPC }')));
  const send='ipcRenderer.send(DESKTOP_IPC.nativeThemeSet, value)';
  const code=observer.getText(preload);
  check(code.split(send).length===2 && code.includes('syncNativeTheme(): void'));
  const creation='new MutationObserver(send).observe';
  check(code.includes(creation) && code.trimEnd().endsWith('else observe()\n}'));
  const managed=code.replace('syncNativeTheme(): void','syncNativeTheme(publish: (value: string) => void)')
    .replace(send,'publish(value)').replace('let sent:', 'let observer: MutationObserver | undefined\n  let sent:')
    .replace(creation,'(observer = new MutationObserver(send)).observe')
    .replace(/\}\s*$/, "  return () => { window.removeEventListener('DOMContentLoaded', observe); observer?.disconnect() }\n}");
  const bridge=javascript(keep(preload,['THEME_SOURCE_ATTRIBUTE'])+'\n'+managed);
  const main=source(sources,'apps/desktop/src/main.ts');
  const palette=declaration(main,'chromeFallbackFill').body.statements;
  check(palette.length===1 && ts.isReturnStatement(palette[0]));
  const choice=palette[0].expression;
  check(ts.isConditionalExpression(choice) && choice.condition.getText(main)==='nativeTheme.shouldUseDarkColors');
  function color(n) {
    check(ts.isStringLiteral(n) && /^#[0-9a-f]{6}$/i.test(n.text));
    const rgb=n.text.slice(1).match(/../g).map(pair=>parseInt(pair,16));
    return 'tauri::window::Color('+[...rgb,255].join(', ')+')';
  }
  const rust=['// Generated from the primary window chrome palette.',
    'const DARK_FILL: tauri::window::Color = '+color(choice.whenTrue)+';',
    'const LIGHT_FILL: tauri::window::Color = '+color(choice.whenFalse)+';',''].join('\n');
  return {init:'(function(config){\n'+init+'\nstart(config);\n})', bridge, rust};
}

