import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {clientBuildPreset,ordinaryBundleEntries,selectedBundleHost,standardHostBundle} from './discover-package-clients.mjs';
import {pluginConfig} from './plugin-config.mjs';
import {rustString} from './contracts.mjs';

export const configuredHostTarget='runtime/src/configured_host_plugins.rs';
const blob=raw=>createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex');
const exported=node=>node.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
const parse=(path,raw)=>ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);

function applyArity(fn,declaration=false) {
  if (!fn || !exported(fn) || fn.name?.text!=='apply' || fn.typeParameters || fn.asteriskToken ||
      fn.type?.kind!==ts.SyntaxKind.VoidKeyword || (declaration ? fn.body : !fn.body || fn.body.statements.length) ||
      fn.modifiers.some(m=>m.kind!==ts.SyntaxKind.ExportKeyword && !(declaration && m.kind===ts.SyntaxKind.DeclareKeyword))) return;
  if (fn.parameters.some(p=>!ts.isIdentifier(p.name) || p.dotDotDotToken || p.initializer || p.modifiers || p.questionToken)) return;
  return fn.parameters.length;
}

function directConfigModule(path,raw,declaration) {
  const file=parse(path,raw),decl=parse(path+'.d.ts',declaration);
  if (file.parseDiagnostics.length || decl.parseDiagnostics.length) return;
  const entries=file.statements.filter(ts.isFunctionDeclaration);
  if (entries.length!==1) return;
  const arity=applyArity(entries[0]);
  const declared=decl.statements.filter(ts.isFunctionDeclaration);
  if (arity===undefined || declared.length!==1 || applyArity(declared[0],true)!==arity) return;
  // The schema compiler owns the initializer. Admit only complete module
  // bodies without further eager values or runtime imports.
  const schemas=pluginConfig(path,raw.toString(),undefined,true);
  if (schemas?.length!==1 || schemas[0].owner!=='Config' || schemas[0].refs.length) return;
  let config=false, imported=false;
  for (const stmt of file.statements) {
    if (ts.isImportDeclaration(stmt)) {
      if (stmt.importClause?.isTypeOnly && !stmt.attributes) continue;
      if (imported || stmt.attributes || stmt.moduleSpecifier.text!=='@deepseek-ai/schemastery' ||
          stmt.importClause?.namedBindings || stmt.importClause?.name?.text!==schemas[0].binding) return;
      imported=true;
    } else if (ts.isInterfaceDeclaration(stmt) || ts.isTypeAliasDeclaration(stmt) || stmt===entries[0]) {
      continue;
    } else if (!config && ts.isVariableStatement(stmt) && exported(stmt) &&
        stmt.declarationList.flags & ts.NodeFlags.Const && stmt.declarationList.declarations.length===1 &&
        stmt.declarationList.declarations[0].name.text==='Config') {
      config=true;
    } else return;
  }
  if (config && imported) return arity;
}

// This submodule is included inside plugin_config, giving each selected face
// access to the original typed schema, including its complete effective Config.
function emit(rows) {
  const lines=['// Generated configured Host entry points. Included by plugin_config.rs.',
    'pub struct ConfiguredHost {', "    pub source: &'static str,", '    apply: fn(&Value),', '}',
    'impl ConfiguredHost {', '    pub fn activate(&self, raw: Option<&Value>) -> Result<Option<Value>, String> {',
    '        if raw.is_some_and(contains_expression) { return Ok(None); }',
    '        let config = lookup_synced(self.source, "Config").expect("compiled Host schema");',
    '        let mut effective = config.resolve(raw, "$")?;',
    '        if let Some(value) = &mut effective {',
    '            normalize_json_numbers(value);',
    '            (self.apply)(value);',
    '        }',
    '        Ok(effective)', '    }','}',
    'pub fn configured_host(id: &str) -> Option<ConfiguredHost> {','    match id {'];
  for (const row of rows) lines.push('        '+rustString(row.specifier)+' => Some(ConfiguredHost { source: '+
      rustString(row.path)+', apply: '+row.module+'::apply }),');
  lines.push('        _ => None,','    }','}');
  for (const row of rows) lines.push('#[doc = '+rustString(row.path+'#apply')+']','mod '+row.module+' {',
    '    pub(super) fn apply(_config: &serde_json::Value) {}','}');
  lines.push('/// Publish the selected Host’s volatile configuration for the packaged boot graph.',
    'pub(crate) fn boot_synced(id: &str, path: &str, raw: Option<&Value>) -> Result<Option<Value>, String> {',
    '    if let Some(host) = configured_host(id).filter(|host| host.source == path) {',
    '        let Some(effective) = host.activate(raw)? else { return Ok(None) };',
    '        let schema = lookup_synced(path, "Config").expect("compiled Host schema");',
    '        return publish_resolved(schema, Some(&effective));','    }',
    '    desktop_synced(path, raw)','}');
  return lines.join('\n')+'\n';
}

export function configuredHostPlugins({sources,resources,builds,hostRoles,syncedConfigRows,projects,declarations}) {
  if (!standardHostBundle(sources.get(clientBuildPreset))) throw Error('Configured Host build preset changed');
  const successful=new Set(projects.map(p=>p.path+'\0'+p.gitBlob));
  const bySource=new Map();
  for (const declaration of declarations) {
    if (!successful.has(declaration.project+'\0'+declaration.configBlob)) continue;
    const list=bySource.get(declaration.path)??[];
    list.push(declaration);
    bySource.set(declaration.path,list);
  }
  const rows=[],ids=new Set();
  for (const synced of syncedConfigRows) {
    const path=synced.path,root=posix.dirname(posix.dirname(path)),role=hostRoles.get(path);
    if (role?.entry!==path || !path.endsWith('/src/index.ts')) continue;
    const raw=sources.get(path),manifest=root+'/package.json',pkgRaw=resources.get(manifest)?.raw;
    if (!raw || !pkgRaw || blob(Buffer.from(raw))!==synced.gitBlob) continue;
    const proof=synced.declarations.find(r=>r.owner==='Config' && r.project);
    if (!proof || proof.refs.length || proof.importedValues || proof.themeInputs) continue;
    const project=bySource.get(path)?.find(r=>r.sourceBlob===synced.gitBlob && posix.dirname(r.project)===root);
    if (!project) continue;
    const arity=directConfigModule(path,raw,project.declaration);
    if (arity===undefined) continue;
    const build=builds.get(role.config);
    if (!build) continue;
    const entries=ordinaryBundleEntries(role.config,build),pkg=JSON.parse(pkgRaw);
    if (!entries || !selectedBundleHost(root,entries,pkg,{specifier:pkg.name,path})) continue;
    if (ids.has(pkg.name)) throw Error('Ambiguous configured host '+pkg.name);
    ids.add(pkg.name);
    rows.push({path,gitBlob:synced.gitBlob,source:synced.source,specifier:pkg.name,manifest,build:role.config,
      buildBlob:blob(Buffer.from(builds.get(role.config))),manifestBlob:blob(Buffer.from(pkgRaw)),
      project:project.project,configBlob:project.configBlob,arity,module:'host_'+synced.gitBlob.slice(0,16)});
  }
  rows.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
  return {rows,code:emit(rows)};
}
