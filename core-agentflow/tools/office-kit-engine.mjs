import {readFileSync} from 'node:fs';
import ts from 'typescript';

const base = 'packages/document/office-kit/';
export const officeKitEngineSources = [base+'package.json',base+'src/index.ts','pnpm-lock.yaml'];
export const officeKitEngineTarget = 'runtime/src/office_kit_engine/contract.rs';

export function officeKitEngineContract(sources) {
  const abi = JSON.parse(readFileSync(new URL('./office-kit-engine-abi.json',import.meta.url),'utf8'));
  const [pkg,host,lock] = officeKitEngineSources.map(path=>sources.get(path).toString());
  if (JSON.parse(pkg).dependencies['@deepseek-ai/libreoffice-kit']!==abi.version) throw Error('Unmapped Office Kit version');
  const pins=[['@deepseek-ai/libreoffice-kit',abi.entryIntegrity],...Object.values(abi.targets).map(t=>[t.package,t.integrity])];
  for(const [name,integrity] of pins) {
    if (!lock.includes("  '"+name+'@'+abi.version+"':\n    resolution: {integrity: "+integrity+"}")) throw Error('Unmapped Office Kit archive '+name);
  }
  const tree=ts.createSourceFile('index.ts',host,ts.ScriptTarget.Latest,true);
  function number(node) {
    if(ts.isNumericLiteral(node)) return Number(node.text);
    if(ts.isBinaryExpression(node)&&node.operatorToken.kind===ts.SyntaxKind.AsteriskToken)return number(node.left)*number(node.right);
    throw Error('Unmapped Office Kit default expression');
  }
  const config=tree.statements.flatMap(s=>s.declarationList?.declarations??[]).find(d=>d.name.text==='Config');
  const fields=config.initializer.arguments[0].properties;
  const options=['timeoutMs','maxInputBytes','maxOutputBytes','maxImageResolution','maxArchiveEntries','maxUncompressedBytes','maxFontFiles','maxFontFileBytes','maxLoadedFontBytes'];
  const q=JSON.stringify;
  const list=values=>'&['+values.map(v=>typeof v==='string'?q(v):v).join(', ')+']';
  const pairs=rows=>rows.map(([from,to])=>'    ('+q(from)+', '+q(to)+'),').join('\n');
  const architecture=Object.values(abi.targets).map(t=>'    ('+[t.package,t.executable,t.programDirectory,t.manifestSha256,t.executableSha256].map(v=>q(v)).join(', ')+'),');
  return ['// Generated from the Host configuration and lock-verified native Kit package ABI.',
    'pub const VERSION: &str = '+q(abi.version)+';',
    'pub const TARGETS: &[(&str, &str, &str, &str, &str)] = &[',...architecture,'];',
    ...options.map(key=>{
      const prop=fields.find(node=>node.name?.text===key);
      if(prop.initializer.expression.name.text!=='default')throw Error('Unmapped Office default '+key);
      return 'pub const '+key.replace(/[A-Z]/g,m=>'_'+m).toUpperCase()+': u64 = '+number(prop.initializer.arguments[0])+';';
    }),
    ...[['ENV',abi.nativeEnvironment],['GENERIC',abi.genericFamilies],['FONT_EXTENSIONS',abi.fontExtensions],['OFFICE_FAMILIES',abi.officeFamilies],
        ['HELPER_CODES',abi.errors]].map(([name,arr])=>'pub const '+name+': &[&str] = '+list(arr)+';'),
    ...[...abi.argv,...abi.inputArgs].filter(arg=>arg!=='--sheet').map(arg=>'pub const ARG_'+arg.slice(2).replaceAll('-','_').toUpperCase()+': &str = '+q(arg)+';'),
    'pub const OFFICE_FILE_PATTERN: &str = r#"(?i)'+abi.officeFilePattern+'"#;',
    'pub const SIGNATURE: &[u8] = '+list(abi.compoundSignature)+';',
    'pub const RESPONSE_LIMIT: usize = '+abi.responseLimit+';',
    'pub const MAIN_PARTS: &[(&str,&str,&str)] = &[',...['docx','xlsx','pptx'].map(ext=>'    ('+[ext,...abi.mainParts[ext]].map(v=>q(v)).join(', ')+'),'),'];',
    'pub const FALLBACKS: &[&[&str]] = &[',...abi.fallbacks.map(group=>'    '+list(group)+','),'];',
    'pub const LOCAL_NAMES: &[(&str,&str)] = &[',pairs(abi.localizedSearchNames),'];',
    'pub const METRIC_NAMES: &[(&str,&str)] = &[',pairs(abi.metricSearchNames),'];',''].join('\n');
}
