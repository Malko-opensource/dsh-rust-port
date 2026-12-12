// Builds progress.json from the port inventory (port:status byScope).
import {readFileSync, writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
process.chdir(FACTORY+'/dsh-rust-port');
const {completionStatus} = await import('../../../dsh-rust-port/tools/port-completion.mjs');
const s = completionStatus();
const names = {desktop: '데스크톱 제품', experimental: '실험 패키지', outside: '범위 밖'};
const rows = Object.entries(names).map(([k, label]) => {
  const b = s.byScope[k];
  return {범위: label, 대상: b.required, 자원보존: b.retained, 생성만: b.generated, 제품통합: b.integratedOrReplaced, 남음: b.pending,
    완료율: Math.round(1000 * (b.retained + b.integratedOrReplaced) / b.required) / 10};
});
const t = rows.reduce((a, r) => { for (const k of ['대상','자원보존','생성만','제품통합','남음']) a[k] += r[k]; return a; }, {범위: '전체', 대상: 0, 자원보존: 0, 생성만: 0, 제품통합: 0, 남음: 0});
t.완료율 = Math.round(1000 * (t.자원보존 + t.제품통합) / t.대상) / 10;
rows.push(t);
const self = readFileSync(fileURLToPath(import.meta.url), 'utf8');
writeFileSync(process.argv[2], JSON.stringify({rows, meta: [{label: 'make.mjs', value: self, type: 'code', lang: 'javascript'}, {label: 'Input', value: 'dsh-rust-port inventory/all-files.json + ship-scope.json (port:all 재생성 전 값)'}]}, null, 1));
console.log(JSON.stringify(rows));
