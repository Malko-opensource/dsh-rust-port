import { isDeepStrictEqual } from 'node:util';
import { runInNewContext } from 'node:vm';
import ts from 'typescript';
import { evaluateDeclarations } from './reference-declarations.mjs';
import { referenceBytes } from './reference-values.mjs';

function sample(type, round) {
  if (type === 'WireText') return round ? '한글\udc00' : '';
  if (type === 'WireNumber') return round ? -1.25 : 0;
  if (type === 'bool') return Boolean(round);
  if (type === 'WireObject') return round ? ['\udfff', {x:true}] : {};
  if (type.choices) return type.choices[round % type.choices.length];
  if (type.list) return round ? [sample(type.list, round)] : [];
  if (!type.fields) throw Error('Unknown wire type');
  return Object.fromEntries(type.fields.filter(f => !f.optional || round).map(f => [f.name, sample(f.type, round)]));
}

function choiceCount(type) {
  if (type.choices) return type.choices.length;
  if (type.list) return choiceCount(type.list);
  return Math.max(1, ...(type.fields ?? []).map(field => choiceCount(field.type)));
}

export function compareRemoteErrors(manifest, runNative) {
  const context = {};
  evaluateDeclarations(manifest.adapted, {
    'packages/util/error/src/index.ts':['HarnessError'],
    'packages/typert/protocol/src/remote-error.ts':['RemoteError','remoteErrorOf']
  }, context);
  const sourceWire = runInNewContext(`(code,message,details) => {
    const cause = new Error('inner');
    const error = new RemoteError(code, message, details, {cause});
    if (error.cause !== cause || error.name !== 'RemoteError' || remoteErrorOf(error) !== error) throw Error('Wrong error class');
    return JSON.stringify({code:error.code, message:error.message, details:error.details});
  }`, context);
  // Read each owner's actual augmentation independently of the Rust renderer.
  const vocabulary = [];
  for (const owner of manifest.remoteOwners) {
    const tree = ts.createSourceFile(owner.path, referenceBytes(owner).toString('utf8'), ts.ScriptTarget.Latest, true);
    function visit(node) {
      if (ts.isInterfaceDeclaration(node) && node.name.text === 'RemoteErrorDetailsMap' &&
          (ts.isModuleBlock(node.parent) && node.parent.parent.name.text === '@deepseek-ai/dsh-typert-protocol' ||
           ts.isSourceFile(node.parent) && owner.path === 'packages/typert/protocol/src/types.ts')) {
        for (const m of node.members) vocabulary.push(m.name.text);
      }
      ts.forEachChild(node, visit);
    }
    visit(tree);
  }
  const inputs = [], expected = [];
  function add(code, details, typedDetails) {
    const packet = JSON.parse(sourceWire(code, '원인 \ud800', details));
    inputs.push(packet);
    expected.push(typedDetails === undefined ? null : {...packet, details:typedDetails});
  }
  for (const entry of manifest.remoteCodes) {
    if (!entry.schema) continue;
    for (let n = 0; n <= choiceCount(entry.schema); n++) {
      const details = sample(entry.schema,n);
      add(entry.code, details, details);
    }
    const details = sample(entry.schema,1);
    add(entry.code, {...details, futureExtension:{value:'\ud800'}}, details);
    add(entry.code, Object.values(details));
    for (const field of entry.schema.fields) {
      if (field.type.fields) add(entry.code, {...details,[field.name]:Object.values(details[field.name])});
      if (field.type.choices) add(entry.code, {...details,[field.name]:'not-a-declared-choice'});
      if (field.optional) add(entry.code, {...details,[field.name]:null});
    }
    const required = entry.schema.fields.find(f => !f.optional);
    if (required) {
      const missing = sample(entry.schema,1);
      delete missing[required.name];
      add(entry.code, missing);
    }
  }
  add('future/확장\ud800', {nested:{name:'\udf01'}});
  const [nativeCodes, records] = runNative(inputs);
  if (!isDeepStrictEqual(nativeCodes.toSorted(), vocabulary.toSorted()) || new Set(vocabulary).size !== vocabulary.length) {
    throw Error('Native failure codes differ from the pinned declaration map');
  }
  if (records.length !== inputs.length) throw Error('Missing remote failure cases');
  for (const [i, item] of records.entries()) {
    const packet = inputs[i];
    if (!isDeepStrictEqual(JSON.parse(item.forwarded), packet)) throw Error('Opaque Remote forwarding differs: ' + packet.code);
    if (expected[i] ? !item.typed || !isDeepStrictEqual(JSON.parse(item.typed), expected[i]) : item.typed !== null) {
      throw Error('Native error detail differs: ' + packet.code + ' case ' + i);
    }
  }
  return { codes:vocabulary.length, cases:inputs.length };
}
