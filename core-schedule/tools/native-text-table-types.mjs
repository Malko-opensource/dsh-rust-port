import ts from 'typescript';
import {pinnedModule} from './remote-errors.mjs';
import {blob,identifier} from './native-host-types.mjs';

export const unrepresented=Symbol('unrepresented text table');
export function need(ok){if(!ok)throw unrepresented;return ok;}
const K=ts.SyntaxKind;
export const safeName=n=>n&&ts.isIdentifier(n)&&identifier(n.text)&&n.text!=='this';
export const publicNode=n=>!!n.modifiers?.some(m=>m.kind===K.ExportKeyword);
export const plainModifiers=n=>!n.modifiers?.some(m=>m.kind!==K.ExportKeyword);
export const plainRef=n=>n&&ts.isTypeReferenceNode(n)&&safeName(n.typeName)&&!n.typeArguments;
export function recordKeys(n,aliases){
  need(n&&ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&n.typeName.text==='Record'&&n.typeArguments?.length===2&&n.typeArguments[1].kind===K.StringKeyword);
  const keys=n.typeArguments[0];
  if(plainRef(keys))return need(aliases.get(keys.typeName.text)).keys;
  const arms=ts.isUnionTypeNode(keys)?keys.types:[keys];
  const members=arms.map(t=>{need(ts.isLiteralTypeNode(t)&&ts.isStringLiteral(t.literal));return t.literal.text;});
  need(members.length&&new Set(members).size===members.length);
  return members;
}

// A separately generated native type already owns this union. Resolve the
// erased import against its original named type exports and require its actual
// Rust construction API, including the required-key wrapper and variant.
export function importedResult(path,binding,context){
  const {sources,packages,registries,rustSources,dependencies}=context;
  let [spec,name]=binding,from=path;
  const seen=new Set();
  while(true){
    if(!spec.startsWith('.')){
      const pkgName=spec.match(/^(@[^/]+\/[^/]+)/)?.[1],pkg=packages.get(pkgName);
      need(pkg);dependencies.add(pkg.root+'/package.json');
    }
    const target=need(pinnedModule(sources,packages,spec,from));
    need(!seen.has(target));seen.add(target);dependencies.add(target);
    const raw=sources.get(target),file=ts.createSourceFile(target,raw.toString(),ts.ScriptTarget.Latest,true);
    need(!file.parseDiagnostics.length);
    const own=file.statements.filter(s=>s.name?.text===name);
    const onwards=file.statements.flatMap(s=>{
      if(!ts.isExportDeclaration(s)||!s.exportClause||!ts.isNamedExports(s.exportClause))return [];
      return s.exportClause.elements.filter(e=>e.name.text===name).map(e=>[s,e]);
    });
    if(!own.length){
      need(onwards.length===1);const [s,e]=onwards[0];
      need((s.isTypeOnly||e.isTypeOnly)&&ts.isStringLiteral(s.moduleSpecifier)&&!s.attributes);
      [from,spec,name]=[target,s.moduleSpecifier.text,(e.propertyName??e.name).text];continue;
    }
    need(own.length===1&&!onwards.length);
    const original=own[0];need(ts.isTypeAliasDeclaration(original)&&publicNode(original)&&plainModifiers(original)&&!original.typeParameters);
    const t=original.type;need(ts.isUnionTypeNode(t)&&t.types.length===2&&t.types.some(p=>p.kind===K.StringKeyword));
    const i=t.types.findIndex(ts.isTypeLiteralNode);need(i!==-1);
    const shape=t.types[i],required=[];let indexed=0;
    for(const m of shape.members){
      need(m.type?.kind===K.StringKeyword&&m.modifiers?.length===1&&m.modifiers[0].kind===K.ReadonlyKeyword);
      if(ts.isIndexSignatureDeclaration(m)){
        need(m.parameters.length===1&&m.parameters[0].type?.kind===K.StringKeyword);indexed++;
      }else{
        need(ts.isPropertySignature(m)&&safeName(m.name)&&!m.questionToken&&!m.initializer);required.push(m.name.text);
      }
    }
    need(indexed===1&&required.length&&new Set(required).size===required.length);
    const row=need(registries.publicTypeModules?.find(r=>r.path===target&&r.gitBlob===blob(raw)));
    const type=need(row.types.find(t=>t.name===name&&t.publicDeclaration&&t.shape==='union'&&t.proofs?.includes('named-index-properties')));
    const code=need(rustSources.get(row.target)).toString(),prefix='crate::public_types::'+row.module+'::';
    need(type.rust===prefix+'T_'+name&&type.targetRust?.startsWith(prefix)&&identifier(type.targetRust.slice(prefix.length)));
    const definition=code.split('\n').find(s=>s.includes('pub enum '+type.targetRust.slice(prefix.length)+' { '));
    const variants=need(definition?.match(/ \{ (.*) \}$/))[1].split(', ');
    need(variants.length===2&&variants[1-i]==='V'+(1-i)+'(crate::wire::WireText)');
    const payload=need(variants[i].match(/^V[01]\((crate::public_types::\w+::\w+)\)$/))[1];
    need(payload.startsWith(prefix)&&code.includes('impl '+payload.slice(prefix.length)+' {')&&code.includes('pub fn try_from_dictionary('));
    return {type:type.rust,payload,variant:'V'+i,required};
  }
}
