// Reproduce the checked-in ABI projection from published archives verified against
// the Harness lock. Reading archive members never executes package scripts.
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import ts from 'typescript';

const [lockPath, archiveDir, target] = process.argv.slice(2);
if (!target) throw Error('Expected the pinned pnpm lock, archive directory, and ABI projection path');
const lock = readFileSync(lockPath,'utf8');
const version = '0.2.4';
function archive(name) {
  const path = join(archiveDir, name + '.tgz');
  const key = '@deepseek-ai/' + name + '@' + version;
  const position = lock.indexOf("  '" + key + "':\n    resolution: {integrity: ");
  const expected = position === -1 ? undefined : /integrity: (sha512-[^}]+)/.exec(lock.slice(position))?.[1];
  const integrity = 'sha512-' + createHash('sha512').update(readFileSync(path)).digest('base64');
  if (expected !== integrity) throw Error('Unverified artifact: ' + key);
  return {integrity, read: member => execFileSync('tar',['-xOzf',path,'package/' + member],{maxBuffer: 256 * 1024 * 1024})};
}
const entry = archive('libreoffice-kit');
const index = entry.read('lib/index.js').toString();
const worker = entry.read('lib/worker.js').toString();
const fonts = entry.read('lib/font-snapshot-worker.js').toString();
function projection(source) {
  const tree = ts.createSourceFile('module.js',source,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const vars = new Map(tree.statements.flatMap(st => st.declarationList?.declarations ?? []).map(d=>[d.name.text,d.initializer]));
  function literal(n) {
    if (ts.isStringLiteral(n)) return n.text;
    if (ts.isNumericLiteral(n)) return Number(n.text);
    if (ts.isIdentifier(n)) return literal(vars.get(n.text));
    if (ts.isArrayLiteralExpression(n)) return n.elements.flatMap(v=>ts.isSpreadElement(v)?literal(v.expression):[literal(v)]);
    if (ts.isNewExpression(n) && ['Set','Map'].includes(n.expression.text)) return literal(n.arguments[0]);
    if (ts.isObjectLiteralExpression(n)) return Object.fromEntries(n.properties.map(p=>[p.name.text,literal(p.initializer)]));
    throw Error('Unmapped ABI data: ' + n.getText(tree));
  }
  return name => literal(vars.get(name));
}
const main = projection(index), preflight = projection(worker), font = projection(fonts);
const native = index.slice(index.indexOf('async function runNative('),index.indexOf('//#region lib/types/png.js'));
const argumentsInOrder = [...native.matchAll(/"(--[a-z-]+)"/g)].map(match=>match[1]);
if (argumentsInOrder.join('/') !== '--program-directory/--output-path/--profile-directory/--max-output-bytes/--max-image-resolution/--format/--recalculate/--sheet/--font-file' ||
  !native.includes('...nativeInputArgs(input.bytes, input.format)') || !native.includes('child.stdin.end(input.bytes)') ||
  !index.includes('D:(A;;GRGW;;;WD)') || !worker.includes('header.getUint16(28, true) !== 65534')) throw Error('Unmapped native protocol');
const targets = {};
for (const arch of ['x64','arm64']) {
  const name = 'libreoffice-kit-win32-' + arch, pkg = archive(name);
  const bytes = pkg.read('prebuilds.json'), m = JSON.parse(bytes);
  const executable = pkg.read(m.engine.executable);
  const digest = createHash('sha256').update(executable).digest('hex');
  const pe = executable.readUInt32LE(0x3c);
  if (m.platform !== 'win32-'+arch || m.status !== 'built' || m.version !== version || m.engine.kind !== 'native' ||
      executable.readUInt32LE(pe) !== 0x4550 || executable.readUInt16LE(pe+4) !== (arch==='x64'?0x8664:0xaa64) ||
      digest !== m.files[m.engine.executable]) throw Error('Unmapped native machine or file integrity');
  targets[arch]={package:'@deepseek-ai/'+name, integrity:pkg.integrity,executable:m.engine.executable,
    programDirectory:m.engine.programDirectory,manifestSha256:createHash('sha256').update(bytes).digest('hex'), executableSha256:digest};
}
const result = {version,entryIntegrity:entry.integrity,targets,
  nativeEnvironment:main('NATIVE_ENVIRONMENT_KEYS'),fallbacks:main('FONT_FALLBACKS'),genericFamilies:preflight('GENERIC_FAMILIES'),
  localizedSearchNames:main('LOCALIZED_FONT_SEARCH_NAMES'),metricSearchNames:main('METRIC_SEARCH_NAMES'),
  fontExtensions:font('FONT_EXTENSIONS$1'),
  officeFamilies:JSON.parse(/const FAMILIES = new Set\((\[[^\]]+\])\.map\(normalize\)\)/.exec(fonts)[1]).map(s=>s.replaceAll(' ','')),
  officeFilePattern:/const OFFICE_FONT_FILE = \/(.+)\/iu;/.exec(fonts)[1],compoundSignature:preflight('COMPOUND_SIGNATURE'),
  mainParts:preflight('MAIN_PARTS'),errors:main('CODES'),
  responseLimit:Number(/stdout.length > (\d+)/.exec(native)[1]),
  inputArgs:[.../function nativeInputArgs\([^)]*\) \{([\s\S]*?)\n\}/.exec(index)[1].matchAll(/"(--[a-z-]+)"/g)].map(match=>match[1]),
  argv:argumentsInOrder};
writeFileSync(target,JSON.stringify(result,null,2)+'\n');
