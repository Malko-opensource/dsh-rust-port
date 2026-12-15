import ts from 'typescript';
import {queueSource} from './module-queue.mjs';

export const indexInjectionSources = [
  'packages/host/webserver/src/injections.ts','packages/host/webserver/src/index.ts','apps/desktop-host/src/index.ts',
  'packages/host/authentication-desktop/src/index.ts','packages/client/modules/src/index.ts','packages/client/modules/package.json',
  'packages/client/modules/src/config-sync.ts','packages/api/remote-access/src/index.ts','packages/api/remote-access/src/snapshot.ts',
  'packages/client/ui-theme/src/index.ts','packages/client/ui-theme/src/boot-theme.ts','packages/client/ui-theme/src/theme-settings.ts',
  'packages/client/ui-settings-account/src/index.ts','packages/client/ui-settings-account/src/contact-config.ts',
  'packages/api/gateway/src/index.ts','packages/api/remotes/src/index.ts',
  'vendor/cordis/src/events.ts','vendor/cordis/src/service.ts','vendor/loader/src/config/isolate.ts',
  'packages/bundle/web-app/src/startup.ts',
];
export const indexInjectionTarget='runtime/src/index_injections/contract.rs';
export const indexInjectionThemeTarget='app/src/index-injections-theme.js';

function check(ok,label) {if(!ok)throw Error('Unsupported index injection producer: '+label);return ok;}
function parsed(sources,path) {
  const bytes=check(sources.get(path),path);
  const tree=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
  check(!tree.parseDiagnostics.length,path);
  return tree;
}
function declaration(tree,name) {
  for(const s of tree.statements) {
    if(ts.isFunctionDeclaration(s)&&s.name?.text===name)return s;
    if(ts.isVariableStatement(s)) {
      const d=s.declarationList.declarations.find(n=>n.name.getText()===name);
      if(d)return d.initializer;
    }
  }
  throw Error('Missing index injection declaration '+name);
}
function pattern(owner,...fragments) {
  const text=owner.getText().replace(/\s+/g,' ');
  let pos=0;
  for(const fragment of fragments) {
    const at=text.indexOf(fragment,pos);
    check(at>=0,fragment);pos=at+fragment.length;
  }
}
function object(node) {
  while(ts.isAsExpression(node)||ts.isSatisfiesExpression(node))node=node.expression;
  check(ts.isObjectLiteralExpression(node),'object literal');
  return Object.fromEntries(node.properties.map(p=>[p.name.getText(),p.initializer]));
}
function constant(node,tree) {
  if(ts.isIdentifier(node))return constant(declaration(tree,node.text),tree);
  if(ts.isStringLiteralLike(node))return node.text;
  if(ts.isNumericLiteral(node))return Number(node.text);
  if(node.kind===ts.SyntaxKind.TrueKeyword)return true;
  throw Error('Unsupported index injection literal '+node.getText());
}
function pieces(tpl,expressions) {
  check(ts.isTemplateExpression(tpl)&&tpl.templateSpans.length===expressions.length,'script template');
  return [tpl.head.text,...tpl.templateSpans.map((s,i)=>{
    check(s.expression.getText()===expressions[i],expressions[i]);return s.literal.text;
  })];
}
function themeFacts(sources) {
  const boot=parsed(sources,indexInjectionSources[10]),settings=parsed(sources,indexInjectionSources[11]);
  const style=declaration(boot,'bootThemeStyle').body;
  const [light,dark,...rest]=style.statements;
  const css=(s,color)=> {
    const v=constant(declaration(boot,color),boot);
    return pieces(s.declarationList.declarations[0].initializer,[color,color]).join(v);
  };
  const lightCSS=css(light,'LIGHT_BACKGROUND'),darkCSS=css(dark,'DARK_BACKGROUND');
  pattern(style,"if (preference === 'light') return light","if (preference === 'dark') return dark");
  const s=pieces(rest.at(-1).expression,['light','dark']);
  const systemCSS=s[0]+lightCSS+s[1]+darkCSS+s[2];
  const body=declaration(boot,'bootThemeBodyScript').body;
  const [sz,fam,ret]=body.statements;
  const a=sz.declarationList.declarations[0].initializer.expression.expression.arguments[0];
  const prop=pieces(a.body,['JSON.stringify(FONT_SIZE_SPECS[role].variable)','JSON.stringify(`${fontSizes[role]}px`)']);
  pattern(fam,'normalizeFontFamily(fontFamilies[kind])',"list === '' ? [] :", 'JSON.stringify(fontFamilyVariable(kind))','JSON.stringify(list)');
  pattern(declaration(boot,'bootThemeInjections'),"kind: 'style', text: bootThemeStyle(preference)","kind: 'script', placement: 'body', text: bootThemeBodyScript(preference, fontSizes, fontFamilies)");
  const frags=pieces(ret.expression,['JSON.stringify(preference)','sizes','families']);
  check(frags[2]==='','adjacent typography lists');
  const roles=declaration(settings,'FONT_ROLES').expression.elements.map(n=>n.text);
  const spec=object(declaration(settings,'FONT_SIZE_SPECS')),families=object(declaration(settings,'FONT_FAMILY_FIELDS'));
  const familyVar=pieces(declaration(settings,'fontFamilyVariable').body.statements[0].expression,['kind']);
  const generic=declaration(settings,'GENERIC_FAMILIES').arguments[0].elements.map(x=>x.text);
  pattern(declaration(settings,'normalizeFontFamily'),"value.split(',')",'name.replace(','.trim()',".filter(name => name !== '')",
    'GENERIC_FAMILIES.has(name.toLowerCase())',".join(', ')");
  return {lightCSS,darkCSS,systemCSS,body:[frags[0],frags[1],frags[3]],prop,generic,roles:roles.map(role=>{
    const f=object(spec[role]),read=k=>constant(f[k],settings);
    return [read('field'),read('variable'),read('min'),read('max'),read('default'),constant(families[role],settings),familyVar.join(role)];
  })};
}

export function indexInjectionContract(sources,revision) {
  const tree=i=>parsed(sources,indexInjectionSources[i]);
  const rows=tree(0).statements.find(n=>ts.isTypeAliasDeclaration(n)&&n.name.text==='IndexInjection').type.types;
  const fields=rows.map(n=>[n.members[0].type.literal.text,...n.members.slice(1).map(p=>p.name.text)].join(','));
  check(fields.join('|')==='global,name,value|script,placement,text|script-src,placement,src|script-preload,src|style,text|html,placement,html','wire rows');
  pattern(tree(1),'collectIndexInjections(peer: PeerScope)', 'const table: IndexInjection[] = []',"this.ctx.emit(this, 'webserver/index-inject', table, peer)",'return table');
  pattern(tree(2),'ctx.connection.authentication.authenticate(', "if ('rejection' in admission)", 'ctx.webServer.collectIndexInjections(admission.peer)',"type: 'ready', url, injections");
  pattern(tree(3),"createPeer({ principal: { kind: 'owner' } })");
  const mods=tree(4),boot=declaration(mods,'bootInjections');
  pattern(boot,"batch.phase === 'bootstrap'","batch.phase === 'application'","kind: 'script', placement: 'head', text: queue",
    "kind: 'script-preload', src: batch.url","kind: 'script-src', placement: 'head', src: batch.url","kind: 'global', name: '__DSH_BOOT__', value: graph");
  pattern(mods,'const commit = process.env.DSH_CLIENT_COMMIT_HASH','commit === undefined ? { version } : { version, commit }',
    "ctx.on('webserver/index-inject', (table, peer)",'table.push(...bootInjections(this.graphFor(peer.principal)))');
  pattern(mods,'rev: shortHash(JSON.stringify({ entries: rows, batches }))','release: this.release,','entries: rows,','batches,');
  pattern(tree(6),"if (principal === undefined || principal.kind === 'owner') return graph");
  const remote=tree(7),base=object(declaration(remote,'OWNER_BASELINE').arguments[0]);
  pattern(remote,"ctx.inject(['webServer']", "webCtx.on('webserver/index-inject'",'value: this.snapshotFor(peer.principal)',"if (principal.kind === 'owner') return OWNER_BASELINE");
  pattern(tree(9),"ctx.on('webserver/index-inject'",'config.preference.get()', 'config.terminalFontFamily.get()', 'prepend: true');
  pattern(tree(12),"ctx.on('webserver/index-inject'",'kind: \'global\', name: CONTACT_CONFIG_GLOBAL','contactFormUrl: config.contactFormUrl, contactSource: config.contactSource');
  const contact=tree(13),options=object(declaration(contact,'ContactConfigFields'));
  pattern(options.contactFormUrl,"z.string().pattern(/^https:\\/\\/[^/\\s]+\\//).default(");
  pattern(tree(14),"static inject = ['typert', 'remoteAccess']", "super(ctx, 'typertGateway')");
  pattern(tree(15),"export const inject = ['typertGateway']", 'ctx.typertGateway.registerRemoteEvents(remoteEventSource(ctx), { home: homedir() })');
  pattern(tree(16),'const filter = thisArg?.[Context.filter]', 'hook.global || !filter || filter.call(thisArg, hook.ctx)');
  pattern(tree(16), "const method = options.prepend ? 'unshift' : 'push'");
  pattern(tree(17),'return ctx[symbols.isolate][this.name] === this.ctx[symbols.isolate][this.name]');
  pattern(tree(18),'const label = entry.options.isolate?.[name]', 'if (label === true)', 'new LocalRealm(entry)', 'new GlobalRealm(label)');
  pattern(tree(19),"export const inject = ['cmdlineArgs']", "const WEB_STARTUP_SERVICE = 'webStartup'",'ctx.provide(WEB_STARTUP_SERVICE');
  const facts=themeFacts(sources),quote=JSON.stringify;
  check(/^[0-9a-f]{40}$/.test(revision),'pinned build revision');
  const values={QUEUE:queueSource(sources.get(indexInjectionSources[4])),VERSION:JSON.parse(sources.get(indexInjectionSources[5])).version,
    COMMIT:revision,REMOTE_GLOBAL:constant(declaration(tree(8),'REMOTE_ACCESS_SNAPSHOT_KEY'),tree(8)),
    BASELINE:constant(base.type,remote),CONTACT_GLOBAL:constant(declaration(contact,'CONTACT_CONFIG_GLOBAL'),contact),
    LIGHT_CSS:facts.lightCSS,DARK_CSS:facts.darkCSS,SYSTEM_CSS:facts.systemCSS};
  check(constant(base.owner,remote)===true,'owner baseline');
  const array=xs=>'['+xs.map(x=>typeof x==='string'?quote(x):x).join(', ')+']';
  const lines=['// Generated from the index injection listeners, boot templates, and release selection.'];
  for(const [name,value] of Object.entries(values)) lines.push('pub(super) const '+name+': &str = '+quote(value)+';');
  lines.push('pub(super) const BODY: [&str; 3] = '+array(facts.body)+';',
    'pub(super) const SETTER: [&str; 3] = '+array(facts.prop)+';',
    'pub(super) const GENERIC: &[&str] = &'+array(facts.generic)+';',
    'pub(super) const ROLES: &[(&str, &str, u64, u64, u64, &str, &str)] = &[',
    ...facts.roles.map(role=>'    ('+array(role).slice(1,-1)+'),'),'];');
  return lines.join('\n')+'\n';
}

export function indexInjectionTheme(sources) {
  const {body,prop,roles,generic}=themeFacts(sources);
  const norm=declaration(parsed(sources,indexInjectionSources[11]),'normalizeFontFamily');
  const normalizer=ts.transpileModule(norm.getText().replace(/^export /,''),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;

  return ['// Generated from the pinned boot theme body and typography templates.',
    'const GENERIC_FAMILIES = new Set('+JSON.stringify(generic)+');', normalizer.trimEnd(),
    'const body = '+JSON.stringify(body)+';', 'const setter = '+JSON.stringify(prop)+';', 'const roles = '+JSON.stringify(roles)+';',
    `// Validate the entire source template before applying its literal data to this document.
export function applyPackagedBootTheme(row, page = window) {
  if (row?.kind !== 'script' || row.placement !== 'body' || typeof row.text !== 'string' || !row.text.startsWith(body[0])) return false;
  const end = row.text.indexOf(body[1], body[0].length);
  if (end < 0 || !row.text.endsWith(body[2])) return false;
  let preference;
  try { preference = JSON.parse(row.text.slice(body[0].length, end)); } catch { return false; }
  if (!['light', 'dark', 'system'].includes(preference)) return false;
  const text = row.text.slice(end + body[1].length, -body[2].length);
  const pairs = [];
  for (const line of text.split('\\n').slice(1)) {
    if (!('\\n' + line).startsWith(setter[0]) || !line.endsWith(setter[2])) return false;
    try {
      const pair = JSON.parse('[' + ('\\n' + line).slice(setter[0].length, -setter[2].length) + ']');
      if (pair.length !== 2 || !pair.every(v => typeof v === 'string')) return false;
      pairs.push(pair);
    } catch { return false; }
  }
  let at = 0;
  for (const [, key, min, max] of roles) {
    const pair = pairs[at++];
    if (!pair || pair[0] !== key || !/^[0-9]+px$/.test(pair[1])) return false;
    const px = Number(pair[1].slice(0, -2));
    if (px < min || px > max || pair[1] !== px + 'px') return false;
  }
  for (const role of roles) {
    if (pairs[at]?.[0] === role[6]) {
      const value = pairs[at++][1];
      if (!value || normalizeFontFamily(value) !== value) return false;
    }
  }
  if (at !== pairs.length) return false;
  const canonical = body[0] + JSON.stringify(preference) + body[1] + pairs.map(([key,val]) =>
    setter[0] + JSON.stringify(key) + setter[1] + JSON.stringify(val) + setter[2]).join('') + body[2];
  if (canonical !== row.text) return false;
  const dark = preference === 'dark' || (preference === 'system' && page.matchMedia?.('(prefers-color-scheme: dark)').matches === true);
  page.document.documentElement.dataset.dsThemeSource = preference;
  page.document.body.toggleAttribute('data-ds-dark-theme', dark);
  for (const [key, val] of pairs) page.document.body.style.setProperty(key, val);
  return true;
}`, ''].join('\n');
}
