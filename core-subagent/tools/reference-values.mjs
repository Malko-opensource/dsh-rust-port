import ts from 'typescript';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { pathToFileURL } from 'node:url';
import { dirname, join } from 'node:path';
import { Script } from 'node:vm';
import { root } from './convert.mjs';
import { units } from './language.mjs';

export function referenceBytes(entry, path = entry.source) {
  const bytes = readFileSync(join(root, path));
  const actual = createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex');
  if (actual !== entry.gitBlob) throw Error('source differs from pinned Git blob: ' + entry.path);
  return bytes;
}

function snapshot(exports) {
  const seen = new Map();
  function value(v) {
    if (v === null) return null;
    if (typeof v === 'boolean') return v;
    if (typeof v === 'string') return { text: units(v) };
    if (typeof v === 'number') {
      const bits = Buffer.alloc(8);
      bits.writeDoubleBE(v);
      return { number: Number.isNaN(v) ? 'nan' : bits.toString('hex') };
    }
    if (typeof v !== 'object') throw Error('unexpected value type');
    if (seen.has(v)) return { ref: seen.get(v) };
    seen.set(v, seen.size);
    if (Array.isArray(v)) return { array: Array.from(v,value) };
    return { object: Object.keys(v).map(k => [units(k), value(v[k])]) };
  }
  return Object.keys(exports).sort().map(k => [k, value(exports[k])]);
}

export function initializerReferences(entries,read=referenceBytes) {
  function closed(n) {
    if (ts.isParenthesizedExpression(n)) return closed(n.expression);
    if (ts.isStringLiteralLike(n) || ts.isNumericLiteral(n) ||
      [ts.SyntaxKind.NullKeyword,ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword].includes(n.kind)) return true;
    if (ts.isArrayLiteralExpression(n)) return n.elements.every(closed);
    if (ts.isObjectLiteralExpression(n)) return n.properties.every(p=>ts.isPropertyAssignment(p)
      && (ts.isStringLiteral(p.name) || ts.isIdentifier(p.name)) && p.name.text!=='__proto__' && closed(p.initializer));
    if (ts.isBinaryExpression(n)) return ['+','-','*','/','%','**'].includes(n.operatorToken.getText()) && closed(n.left) && closed(n.right);
    return ts.isPrefixUnaryExpression(n) && [ts.SyntaxKind.MinusToken,ts.SyntaxKind.PlusToken].includes(n.operator) && closed(n.operand);
  }
  return Object.fromEntries(entries.map(row=>{
    const file=ts.createSourceFile(row.path,read(row).toString('utf8'),ts.ScriptTarget.Latest,true);
    const declarations=new Map();
    for (const stmt of file.statements.filter(ts.isVariableStatement)) {
      if ((stmt.declarationList.flags & ts.NodeFlags.BlockScoped)!==ts.NodeFlags.Const) continue;
      for (const d of stmt.declarationList.declarations) if (ts.isIdentifier(d.name))
        declarations.set(d.name.text,declarations.has(d.name.text) ? undefined : d.initializer);
    }
    const values=row.items.map(item=>{
      const n=declarations.get(item.name);
      if (!n || n.getStart(file)!==item.start || n.end!==item.end) throw Error('Unproven initializer: '+row.path+' '+item.name);
      const source='const selected = ('+n.getText(file)+');';
      const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,alwaysStrict:false}}).outputText;
      const tree=ts.createSourceFile('literal.js',js,ts.ScriptTarget.ES2022,true,ts.ScriptKind.JS);
      const expr=tree.statements[0]?.declarationList?.declarations[0]?.initializer;
      if (tree.statements.length!==1 || !expr || !closed(expr)) throw Error('Open initializer: '+row.path+' '+item.name);
      const value=new Script('('+expr.getText(tree)+')').runInNewContext(Object.create(null),{timeout:500});
      return snapshot({[item.name]:value})[0];
    });
    return [row.path,values];
  }));
}

export async function dataReferences(entries) {
  const directory = mkdtempSync(join(tmpdir(), 'native-values-'));
  const options = { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext, verbatimModuleSyntax: true,
    moduleResolution: ts.ModuleResolutionKind.Bundler, rewriteRelativeImportExtensions: true };
  try {
    writeFileSync(join(directory,'package.json'), '{"type":"module"}');
    for (const entry of entries) {
      const path = join(directory, entry.path);
      mkdirSync(dirname(path), {recursive:true});
      writeFileSync(path, referenceBytes(entry));
    }
    for (const entry of entries) {
      const fileName = join(directory,entry.path);
      // Resolve using the TS compiler against the staged originals, independently
      // of the Rust converter's chosen import edges.
      const resolveImports = context => tree => {
        const f = context.factory;
        function visit(node) {
          if ((ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier
              && !node.importClause?.isTypeOnly && !node.isTypeOnly) {
            const name = node.moduleSpecifier.text;
            const target = ts.resolveModuleName(name,fileName,options,ts.sys).resolvedModule;
            if (!target) throw Error('unresolved original import: ' + entry.path + ' ' + name);
            const local = pathToFileURL(target.resolvedFileName.replace(/\.ts$/,'.js')).href;
            const value = f.createStringLiteral(local);
            if (ts.isImportDeclaration(node)) return f.updateImportDeclaration(node,node.modifiers,node.importClause,value,node.attributes);
            return f.updateExportDeclaration(node,node.modifiers,node.isTypeOnly,node.exportClause,value,node.attributes);
          }
          return ts.visitEachChild(node,visit,context);
        }
        return ts.visitNode(tree,visit);
      };
      const code = ts.transpileModule(readFileSync(fileName,'utf8'),{fileName, compilerOptions:options, transformers:{before:[resolveImports]}}).outputText;
      writeFileSync(fileName.replace(/\.ts$/,'.js'),code);
    }
    const result = {};
    for (const entry of entries) {
      const url = pathToFileURL(join(directory,entry.path.replace(/\.ts$/,'.js'))).href;
      result[entry.path] = snapshot(await import(url));
    }
    return result;
  } finally { rmSync(directory,{recursive:true,force:true}); }
}

// Ask the TypeScript checker for the source alias's domain. This oracle never
// starts the application modules that happen to declare the public types.
export function contractReference(entries) {
  const paths = new Map(entries.map(e => [join(root,e.source),e]));
  const options = {noResolve: true, types: [], target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext};
  const program = ts.createProgram([...paths.keys()],options);
  const checker = program.getTypeChecker();
  const result = {};
  for (const [path, entry] of paths) {
    referenceBytes(entry);
    const file = program.getSourceFile(path);
    const exports = new Map(checker.getExportsOfModule(checker.getSymbolAtLocation(file)).map(s => [s.name,s]));
    result[entry.path] = Object.fromEntries(entry.types.map(name => {
      const type = checker.getDeclaredTypeOfSymbol(exports.get(name));
      const values = (type.isUnion() ? type.types : [type]).map(t => {
        if (!(t.flags & ts.TypeFlags.StringLiteral)) throw Error(entry.path + ': nonliteral domain in ' + name);
        return t.value;
      }).sort();
      return [name, values];
    }));
  }
  return result;
}
