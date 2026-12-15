import ts from 'typescript';
import {dataInitializers} from './data-module.mjs';
import {rustString} from './contracts.mjs';
import {binding} from './electron-forwarding-shape.mjs';

const identifier = name => typeof name === 'string' && /^[A-Za-z_][A-Za-z0-9_]*$/.test(name);
const exported = node => node.modifiers?.length === 1 && node.modifiers[0].kind === ts.SyntaxKind.ExportKeyword;

function namedType(node) {
  return node && ts.isTypeReferenceNode(node) && !node.typeArguments && ts.isIdentifier(node.typeName) && node.typeName.text;
}

function typeImports(tree) {
  const types = new Map();
  for (const st of tree.statements.filter(ts.isImportDeclaration)) {
    if (!st.importClause?.isTypeOnly) continue;
    const named = st.importClause.namedBindings;
    if (st.attributes || st.importClause.name || !named || !ts.isNamedImports(named)) return;
    for (const spec of named.elements) {
      if (!identifier(spec.name.text) || types.has(spec.name.text)) return;
      types.set(spec.name.text,[st.moduleSpecifier.text,(spec.propertyName ?? spec.name).text]);
    }
  }
  return types;
}

function relativeAsset(expr, original, checker) {
  if (!expr || !ts.isCallExpression(expr) || expr.questionDotToken || expr.typeArguments || expr.arguments.length !== 1 ||
      !ts.isIdentifier(expr.expression) || binding(expr.expression,checker) !== original) return;
  const url = expr.arguments[0];
  if (!ts.isNewExpression(url) || url.typeArguments || url.arguments?.length !== 2 ||
      !ts.isIdentifier(url.expression) || url.expression.text !== 'URL' || binding(url.expression,checker)) return;
  const [path,base] = url.arguments;
  if (!ts.isStringLiteralLike(path) || !/^(?:\.\.?\/)+(?:[A-Za-z0-9_-]+\/)*[A-Za-z0-9_.-]+$/.test(path.text) ||
      !ts.isPropertyAccessExpression(base) || base.questionDotToken || base.name.text !== 'url' ||
      !ts.isMetaProperty(base.expression) || base.expression.keywordToken !== ts.SyntaxKind.ImportKeyword || base.expression.name.text !== 'meta') return;
  return path.text;
}

// A literal's annotated type must survive in the actual project declaration with precisely the same import origin.
function surface(declaration,types,values) {
  const tree = ts.createSourceFile('module.d.ts',declaration,ts.ScriptTarget.Latest,true);
  const imports = typeImports(tree), seen = new Set();
  if (tree.parseDiagnostics.length || !imports) return false;
  for (const st of tree.statements) {
    if (ts.isImportDeclaration(st) && st.importClause?.isTypeOnly) continue;
    if (!ts.isVariableStatement(st) || !st.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword) ||
        st.modifiers.some(m=>![ts.SyntaxKind.ExportKeyword,ts.SyntaxKind.DeclareKeyword].includes(m.kind)) ||
        (st.declarationList.flags & ts.NodeFlags.BlockScoped) !== ts.NodeFlags.Const) return false;
    for (const d of st.declarationList.declarations) {
      const value = values.find(v=>v.name===d.name.text);
      if (!value || !ts.isIdentifier(d.name) || seen.has(d.name.text) || d.initializer) return false;
      if (value.kind === 'path') {
        if (d.type?.kind !== ts.SyntaxKind.StringKeyword) return false;
      } else {
        const target = imports.get(namedType(d.type)), expected=types.get(value.type);
        if (!target || !expected || target[0]!==expected[0] || target[1]!==expected[1]) return false;
      }
      seen.add(d.name.text);
    }
  }
  return seen.size === values.length;
}

export function compileResourceModule(tree, checker, declaration) {
  if (!declaration || tree.parseDiagnostics.length) return;
  const runtimeImports = tree.statements.filter(s=>ts.isImportDeclaration(s)&&!s.importClause?.isTypeOnly);
  if (runtimeImports.length !== 1) return;
  const st=runtimeImports[0], named=st.importClause?.namedBindings;
  if (st.moduleSpecifier.text !== 'node:url' || st.attributes || st.importClause?.name || !named ||
      !ts.isNamedImports(named) || named.elements.length !== 1) return;
  const spec=named.elements[0];
  if (spec.isTypeOnly || (spec.propertyName ?? spec.name).text !== 'fileURLToPath') return;
  const types=typeImports(tree), literals=dataInitializers(tree.fileName,tree.text), values=[];
  if (!types || !literals) return;
  for (const node of tree.statements) {
    if (ts.isImportDeclaration(node)) continue;
    if (!exported(node) || !ts.isVariableStatement(node) || (node.declarationList.flags & ts.NodeFlags.BlockScoped)!==ts.NodeFlags.Const) return;
    for (const d of node.declarationList.declarations) {
      if (!ts.isIdentifier(d.name) || !identifier(d.name.text) || values.some(v=>v.name===d.name.text)) return;
      const name=d.name.text, path=relativeAsset(d.initializer,spec,checker);
      if (path && (!d.type || d.type.kind===ts.SyntaxKind.StringKeyword)) values.push({name,kind:'path',relative:path});
      else {
        const type=namedType(d.type),init=literals.items.find(i=>i.name===name);
        if (!init || !type || !types.has(type)) return;
        values.push({name,kind:'literal',type});
      }
    }
  }
  if (!values.some(v=>v.kind==='path') || !values.some(v=>v.kind==='literal') || !surface(declaration,types,values)) return;
  const lines=['#![allow(non_snake_case)]','use crate::data_values::Value;','use super::{FileUrlError, module_file_path};',
    'use std::rc::Rc;', 'use url::Url;', 'mod literals {',literals.code,'}',
    'pub struct Module {',...values.map(v=>'    binding_'+v.name+': '+(v.kind==='path'?'Vec<u16>':'Value')+','),'}',
    '#[derive(Default)]','pub struct Realm(std::collections::HashMap<Url,Result<Rc<Module>,Rc<FileUrlError>>>);',
    'impl Realm {','    pub fn load(&mut self, module_url: &Url) -> Result<Rc<Module>,Rc<FileUrlError>> {',
    '        self.0.entry(module_url.clone()).or_insert_with(|| {','            Ok(Rc::new(Module {',
    ...values.map(v=>'                binding_'+v.name+': '+(v.kind==='path'?'module_file_path(module_url, '+rustString(v.relative)+')?':'literals::init_'+v.name+'()')+','),
    '            }))','        }).clone()','    }','}','impl Module {'];
  for (const v of values) lines.push('    pub fn get_'+v.name+'(&self) -> '+(v.kind==='path'?'&[u16] { &self.binding_'+v.name+' }':'Value { self.binding_'+v.name+'.clone() }'));
  lines.push('}','');
  return {whole:true,rust:lines.join('\n'),resources:values,constants:[],functions:[]};
}

export function connectResourceReads(row) {
  for (const [i,site] of row.consumers.entries()) {
    const value=row.resources.find(v=>v.name===site.export);
    site.symbol='read_'+i+'_'+site.emittedStart;
    row.rust+='pub fn '+site.symbol+'(module: &Module) -> '+(value.kind==='path'?'&[u16]':'Value')+
      ' { module.get_'+value.name+'() }\n';
  }
}

export const resourceSupport = String.raw`
#[derive(Debug)]
pub struct FileUrlError {
    pub name: &'static str,
    pub code: Option<&'static str>,
    pub message: &'static str,
    pub input: Option<String>,
    pub base: Option<String>,
}
impl FileUrlError {
    fn new(name: &'static str, code: Option<&'static str>, message: &'static str) -> Self {
        Self { name, code, message, input: None, base: None }
    }
}

// Source ESM supplies its owning module URL. Resolving a URL performs no filesystem access.
fn module_file_path(base: &url::Url, relative: &str) -> Result<Vec<u16>, FileUrlError> {
    let resource = base.join(relative).map_err(|_| FileUrlError {
        name: "TypeError", code: Some("ERR_INVALID_URL"), message: "Invalid URL",
        input: Some(relative.into()), base: Some(base.to_string()),
    })?;
    if resource.scheme() != "file" {
        return Err(FileUrlError::new("TypeError", Some("ERR_INVALID_URL_SCHEME"), "The URL must be of scheme file"));
    }
    let windows = cfg!(windows);
    let host = resource.host_str().unwrap_or("");
    if !windows && !host.is_empty() {
        let message = if cfg!(target_os = "macos") { "File URL host must be \"localhost\" or empty on darwin" }
                      else { "File URL host must be \"localhost\" or empty on linux" };
        return Err(FileUrlError::new("TypeError", Some("ERR_INVALID_FILE_URL_HOST"), message));
    }
    let path_error = |message| FileUrlError {
        name: "TypeError", code: Some("ERR_INVALID_FILE_URL_PATH"), message,
        input: Some(resource.to_string()), base: None,
    };
    let bytes = resource.path().as_bytes();
    // Node checks encoded separators before decoding, even if another escape is malformed.
    if bytes.windows(3).any(|part| part.eq_ignore_ascii_case(b"%2f") || windows && part.eq_ignore_ascii_case(b"%5c")) {
        return Err(path_error(if windows { "File URL path must not include encoded \\ or / characters" }
                              else { "File URL path must not include encoded / characters" }));
    }
    let malformed = || FileUrlError::new("URIError", None, "URI malformed");
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = bytes.get(i+1).and_then(|b| (*b as char).to_digit(16)).ok_or_else(malformed)?;
            let lo = bytes.get(i+2).and_then(|b| (*b as char).to_digit(16)).ok_or_else(malformed)?;
            decoded.push((hi*16+lo) as u8);
            i += 3;
        } else {
            decoded.push(if windows && bytes[i] == b'/' { b'\\' } else { bytes[i] });
            i += 1;
        }
    }
    let path = String::from_utf8(decoded).map_err(|_| malformed())?;
    if !windows { return Ok(path.encode_utf16().collect()); }
    if !host.is_empty() {
        let name = if matches!(resource.host(), Some(url::Host::Domain(_))) { url::quirks::domain_to_unicode(host) } else { host.into() };
        return Ok(format!("\\\\{}{}",name,path).encode_utf16().collect());
    }
    if !path.as_bytes().get(1).is_some_and(u8::is_ascii_alphabetic) || path.as_bytes().get(2) != Some(&b':') {
        return Err(path_error("File URL path must be absolute"));
    }
    Ok(path[1..].encode_utf16().collect())
}
`;
