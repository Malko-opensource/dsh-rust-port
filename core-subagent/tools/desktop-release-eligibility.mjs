import {createHash} from 'node:crypto';
import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const updaterInput='upstream/reference-packages/electron-updater-6.8.9/AppUpdater.js';
export const updaterTarget='desktop/src/update_eligibility_contract.rs';
export const packageIntegrity='sha512-ZhVxM9iGONUpZGI1FxdMRgJjUFXi7AYGVa5PwKlO1tV1/4zDxQmfKpXOHVztKrd6L9rLcFjERvi1Mf2vxyTkig==';

function expect(ok,label){if(!ok)throw new Error('Unsupported electron-updater 6.8.9 '+label);}
const compact=node=>node?.getText().replace(/\s+/gu,' ');

export function releaseEligibilityContract(bytes){
  const file=ts.createSourceFile(updaterInput,bytes.toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const owner=file.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='AppUpdater');
  const methods=new Map(owner?.members.filter(ts.isMethodDeclaration).map(method=>[method.name.getText(),method]));
  const method=name=>compact(methods.get(name)?.body);
  const rollout=method('isStagingMatch'),os=method('checkIfUpdateSupported'),provider=method('getUpdateInfoAndProvider');
  const scale=rollout?.match(/stagingPercentage = stagingPercentage \/ (\d+);/u);
  const ratio=rollout?.match(/val = builder_util_runtime_1\.UUID\.parse\(stagingUserId\)\.readUInt32BE\((\d+)\); const percentage = val \/ (0x[\da-f]+);/u);
  const header=provider?.match(/client\.setRequestHeaders\(this\.computeFinalHeaders\(\{ "([a-z-]+)": stagingUserId \}\)\)/u);
  expect(!file.parseDiagnostics.length&&ratio&&scale&&header&&scale[1]!=='0'&&Number(ratio[1])<=12&&
    rollout.includes('if (stagingPercentage == null) { return true; }')&&
    rollout.includes('stagingPercentage = parseInt(stagingPercentage, 10); if (isNaN(stagingPercentage))')&&
    rollout.includes('return true; } // convert from user')&&
    rollout.includes('return percentage < stagingPercentage;'),'staged release');
  expect(os?.includes('const currentOSVersion = (0, os_1.release)();')&&
    os.includes('if ((0, semver_1.lt)(currentOSVersion, minimumSystemVersion))')&&
    os.includes('return false; } } catch')&&os.endsWith('return true; }'),'minimum operating system');
  return ['// Generated from electron-updater 6.8.9.',
    'pub(super) const STAGING_HEADER: &str = '+rustString(header[1])+';',
    'pub(super) const UUID_OFFSET: usize = '+ratio[1]+';',
    'pub(super) const UUID_MAX: u32 = '+ratio[2]+';',
    'pub(super) const PERCENT_SCALE: f64 = '+scale[1]+'.0;',''].join('\n');
}

export function verifyUpdaterInput(bytes,lock){
  expect(lock.includes('\n  electron-updater@6.8.9:\n    resolution: {integrity: '+packageIntegrity+'}'),'package pin');
  expect(createHash('sha256').update(bytes).digest('hex')==='99921022d181fbd0637878fdebc74177be167d4d56a92c9a87d828f89ab67344','source bytes');
  return releaseEligibilityContract(bytes);
}
