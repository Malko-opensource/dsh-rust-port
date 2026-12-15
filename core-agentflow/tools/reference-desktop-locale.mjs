import assert from 'node:assert/strict';
import * as fs from 'node:fs';
import * as path from 'node:path';
import os from 'node:os';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {localePath, cachePath} from './desktop-locale.mjs';

function reference(rows, file, dependencies) {
  const bytes = referenceBytes(rows.find(row => row.path === file));
  const js = ts.transpileModule(bytes.toString(), {compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.CommonJS}}).outputText;
  const exports = {};
  runInNewContext(js, {exports, console:{warn(){}}, require(name) {
    if (!Object.hasOwn(dependencies, name)) throw Error('Unexpected locale reference import ' + name);
    return dependencies[name];
  }});
  return exports;
}

export function compareDesktopLocales(rows, run) {
  const ref = reference(rows, localePath, {});
  const cache = reference(rows, cachePath, {'node:path':path, 'node:fs':fs, './locale.ts':ref});
  const ids = Object.keys(ref).filter(name => typeof ref[name] === 'object');
  const tags = [...ids, 'zh-CN', 'ZH-hant-TW', 'FR-ca', 'fr_CA', 'other', '', 'toString'];
  const startups = [
    [null, []], [null, ['xx', 'de-AT', 'pt-BR']], ['es', ['de-DE']], ['ES', ['ja']],
    ['es-MX', ['unknown', 'fr-FR']], ['zh-CN', ['ja-JP']], ['ZH', ['ja-JP']],
    ['xx', ['unknown']], ['und', ['en-GB','pt']], ['', ['zz-YY', 'PT-br']],
  ];
  const formats = [
    ['', []], ['{} {absent}', []], ['{{a}} {a}{a} { a }', [['a', '$&{a}'], [' a ', '']]],
    ['x{a\nb}y {a{b}c}', [['a\nb','\ud800'], ['b','😀']]],
    ['{\udfff}/{中}/{tail', [['\udfff','\ud800'], ['中','入口']]],
  ];
  const updates = ids.flatMap(id => ['win32','darwin','linux'].map(platform => [id,'v2.0-$&{beta}',platform]));
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'dsh-locale-'));
  try {
    const scenarios = [[null,'fr'], ['\ufeffzh-CN\n',null], ['zh','zh'], ['EN\n',null], ['\u0085en',null],
      ['pt\r\n','de'], ['blocked','ja'], [Buffer.from([0xff]),'es']];
    function initialize(side, index, input) {
      const dir = path.join(root,side,String(index));
      fs.mkdirSync(dir, {recursive:true});
      if (input === 'blocked') fs.writeFileSync(path.join(dir,'desktop'), 'file');
      else if (input !== null) {
        fs.mkdirSync(path.join(dir,'desktop'));
        fs.writeFileSync(path.join(dir,'desktop','locale-cache'),input);
      }
      return dir;
    }
    const caches = scenarios.map(([before,write], i) => [initialize('native',i,before), write]);
    const expectedCaches = scenarios.map(([before,write], i) => {
      const dir = initialize('original',i,before);
      const initial = cache.readDesktopLocaleCache(dir) ?? null;
      if (write !== null) cache.writeDesktopLocaleCache(dir,ref.resolveDesktopLocale(write).id);
      const final = cache.readDesktopLocaleCache(dir) ?? null;
      let bytes = null;
      try { bytes = [...fs.readFileSync(path.join(dir,'desktop','locale-cache'))]; }
      catch (error) { if (!['ENOENT','ENOTDIR'].includes(error.code)) throw error; }
      return [initial,final,bytes];
    });
    const expected = [
      tags.map(tag => ref.resolveDesktopLocale(tag)),
      startups.map(args => ref.resolveDesktopStartupLocale(...args).id),
      formats.map(([msg,entry]) => ref.formatDesktopMessage(msg,Object.fromEntries(entry))),
      updates.map(([id,version,platform]) => ref.desktopUpdateReadyConfirmation(ref[id],version,platform)),
      expectedCaches,
    ];
    const actual = run({tags,startups,formats,updates,caches});
    assert.deepEqual(actual, JSON.parse(JSON.stringify(expected)));
    return {dictionaries:ids.length, messagesPerLanguage:Object.keys(ref.en).length, startups:startups.length,
      formats:formats.length, updates:updates.length, caches:caches.length};
  } finally { fs.rmSync(root,{recursive:true,force:true}); }
}
