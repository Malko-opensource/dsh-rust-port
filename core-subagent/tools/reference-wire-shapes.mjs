import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join} from 'node:path';
import ts from 'typescript';
import {root} from './convert.mjs';
import {referenceBytes} from './reference-values.mjs';

const subjects = new Map([
  ['packages/api/session-controller/src/types.ts',['SessionFollowRequest','SessionProjectionChange','SessionProjectionFrame']],
  ['packages/client/ui-session-status/src/spec.ts',['SessionReadRecord']],
  ['packages/client/ui-deliverables/src/changes.ts',['ChangesSummary']],
  ['packages/schedule/schedule/src/types.ts',['LegacyAfterScheduleRecord','LegacyAtScheduleRecord',
    'LegacyEveryScheduleRecord','ScheduleCatalogEntry','ScheduleListResult']],
]);
const aliases = {
  '@deepseek-ai/dsh-workspace-changes/types': 'packages/deliverables/workspace-changes/src/types.ts',
  '@deepseek-ai/dsh-session/types': 'packages/core/session/src/types.ts',
};

export function compareSessionEventBindings(translated) {
  let events = 0;
  const keys = new Set();
  const vocabulary = translated.stringSets.find(row => row.path === 'packages/core/session/src/known-event-types.ts');
  const catalog = ts.createSourceFile(vocabulary.path, referenceBytes(vocabulary).toString('utf8'), ts.ScriptTarget.Latest, true);
  const declaration = catalog.statements.filter(ts.isVariableStatement).flatMap(stmt => [...stmt.declarationList.declarations])
    .find(decl => ts.isIdentifier(decl.name) && decl.name.text === 'KNOWN_SESSION_EVENT_TYPES');
  assert.ok(declaration?.initializer && ts.isNewExpression(declaration.initializer));
  const [items] = declaration.initializer.arguments ?? [];
  assert.ok(items && ts.isArrayLiteralExpression(items) && items.elements.every(ts.isStringLiteral));
  const known = new Set(items.elements.map(item => item.text));
  for (const row of translated.recordsOnWire.filter(row => row.events?.length)) {
    const tree = ts.createSourceFile(row.path, referenceBytes(row).toString('utf8'), ts.ScriptTarget.Latest, true);
    const code = readFileSync(join(root,row.target),'utf8');
    const members = new Map();
    for (const module of tree.statements) {
      if (!ts.isModuleDeclaration(module) || !module.body || !ts.isModuleBlock(module.body)) continue;
      for (const declaration of module.body.statements) {
        if (!ts.isInterfaceDeclaration(declaration) || declaration.name.text !== 'SessionEventMap') continue;
        for (const member of declaration.members) {
          if (ts.isPropertySignature(member) && !member.questionToken) members.set(member.getStart(tree), member);
        }
      }
    }
    for (const binding of row.events) {
      const member = members.get(binding.sourceStart);
      assert.ok(member, row.path + ' missing event property');
      const name = ts.isComputedPropertyName(member.name) ? member.name.expression : member.name;
      assert.ok(ts.isStringLiteral(name) || ts.isIdentifier(name), row.path + ' invalid event property');
      assert.equal(binding.event, name.text);
      assert.ok(known.has(name.text), row.path + ' event is absent from the original persistence vocabulary');
      assert.ok(!keys.has(name.text), 'duplicate Session event binding ' + name.text);
      keys.add(name.text);
      const signature = 'pub fn ' + binding.constructor + '(payload: &' + binding.type + ')';
      const units = code.split(signature)[1]?.split('WireText(vec![')[1]?.split(']')[0];
      assert.ok(units !== undefined, row.path + ' missing Rust event constructor');
      const observed = units.length ? units.split(', ').map(Number) : [];
      assert.deepEqual(observed, Array.from({ length: name.text.length }, (_, i) => name.text.charCodeAt(i)));
      events++;
    }
  }
  return events;
}

function rustFields(code, name) {
  const start = 'crate::named_wire_record!('+name+' {\n';
  const body = code.split(start)[1]?.split('\n});')[0];
  assert.ok(body, 'missing Rust record '+name);
  const attributes = [...body.matchAll(/#\[serde\(rename = "([\w]+)", ([^\n]+)\)\]/g)];
  assert.equal(attributes.length,body.split('\n').filter(line=>line.includes('#[serde(')).length,name);
  return Object.fromEntries(attributes.map(([,field,flags])=>{
    assert.ok(['default, skip_serializing_if = "MaybeMissing::is_missing"',
      'deserialize_with = "serde::Deserialize::deserialize"'].includes(flags),name+' '+field);
    return [field,flags.startsWith('default,')];
  }));
}

function rustCases(code,name) {
  const prefix = 'crate::tagged_wire_union!('+name+', "';
  const body = code.split(prefix)[1]?.split('\n);')[0];
  assert.ok(body, 'missing Rust union '+name);
  const [header,...rows] = body.split('\n');
  const tag = header.slice(0,-2);
  const cases = new Map();
  for (const row of rows) {
    const match = /^\s*V\d+\((\w+)\) => (\[[^\]]+\]),$/.exec(row);
    assert.ok(match, 'unrecognized Rust case '+row);
    for (const value of JSON.parse(match[2])) {
      assert.ok(!cases.has(value),'duplicate Rust case '+value);
      cases.set(value,match[1]);
    }
  }
  return {tag,cases};
}

// The TypeScript compiler performs utility type expansion on pinned original
// declarations. The comparison observes the actual Serde declarations in Rust.
export function compareWireShapes(translated) {
  const entries = new Map(translated.recordsOnWire.map(row=>[row.path,row]));
  const staging = mkdtempSync(join(tmpdir(),'reference-wire-shapes-'));
  const paths = new Set([...subjects.keys(),...Object.values(aliases),'packages/client/ui-session-status/src/types.ts']);
  const result = {types:0, shapes:0};
  try {
    for (const path of paths) {
      const destination = join(staging,path);
      mkdirSync(dirname(destination),{recursive:true});
      writeFileSync(destination,referenceBytes(entries.get(path)));
    }
    const options = {target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,
      moduleResolution:ts.ModuleResolutionKind.Bundler,strict:true,exactOptionalPropertyTypes:true,types:[],
      paths:Object.fromEntries(Object.entries(aliases).map(([name,path])=>[name,[join(staging,path)]]))};
    const program = ts.createProgram([...paths].map(path=>join(staging,path)),options);
    const checker = program.getTypeChecker();
    function compareRecord(type,code,name) {
      const props = checker.getPropertiesOfType(type);
      assert.ok(props.length && !(type.flags & (ts.TypeFlags.Any|ts.TypeFlags.Unknown)), 'unresolved TS record '+name);
      const fields = Object.fromEntries(props.map(p=>[p.name,Boolean(p.flags & ts.SymbolFlags.Optional)]));
      assert.deepEqual(rustFields(code,name),fields,name+' field names or optionality');
      result.shapes++;
    }
    for (const [path,names] of subjects) {
      const source = program.getSourceFile(join(staging,path));
      const symbols = new Map(checker.getExportsOfModule(checker.getSymbolAtLocation(source)).map(s=>[s.name,s]));
      const code = readFileSync(join(root,entries.get(path).target),'utf8');
      for (const name of names) {
        const type = checker.getDeclaredTypeOfSymbol(symbols.get(name));
        if (type.isUnion()) {
          const {tag,cases} = rustCases(code,'T_'+name);
          for (const arm of type.types) {
            const symbol = checker.getPropertyOfType(arm,tag);
            assert.ok(symbol && !(symbol.flags & ts.SymbolFlags.Optional),name+' discriminator '+tag);
            const domain = checker.getTypeOfSymbolAtLocation(symbol,source);
            for (const literal of domain.isUnion()?domain.types:[domain]) {
              assert.ok(literal.isStringLiteral() && cases.has(literal.value),name+' case '+literal.value);
              compareRecord(arm,code,cases.get(literal.value));
              cases.delete(literal.value);
            }
          }
          assert.equal(cases.size,0,'extra Rust case in '+name);
        } else compareRecord(type,code,'T_'+name);
        result.types++;
      }
    }
    return result;
  } finally {rmSync(staging,{recursive:true,force:true});}
}
