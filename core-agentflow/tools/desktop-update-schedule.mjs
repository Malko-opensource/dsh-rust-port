import ts from 'typescript';

export const scheduleSource='apps/desktop/src/update-schedule.ts';
export const durationSource='apps/desktop/src/duration-env.ts';
export const scheduleTarget='desktop/src/update_schedule_contract.rs';

function read(path,bytes){
  const ast=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
  if(ast.parseDiagnostics.length)throw Error('Invalid update scheduling source: '+path);
  return ast;
}
const functionNamed=(file,name)=>file.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);
const compact=node=>node?.getText().replace(/\s+/gu,' ');
function expect(condition,detail){if(!condition)throw Error('Unsupported desktop update schedule '+detail);}

export function desktopUpdateSchedule(scheduleBytes,durationBytes){
  const schedule=read(scheduleSource,scheduleBytes),duration=read(durationSource,durationBytes);
  const durationBody=functionNamed(duration,'resolveDurationMs')?.body?.statements;
  const limits=compact(durationBody?.[1]?.expression)?.match(/^!Number\.isSafeInteger\(value\) \|\| value < ([\d_]+) \|\| value > ([\d_]+)$/u);
  expect(durationBody?.length===3&&limits&&compact(durationBody[0])==='const value = Number(env[name] ?? fallback)'&&
    compact(durationBody[2])==='return value','duration validation');
  const settings=functionNamed(schedule,'resolveDesktopUpdateScheduleConfig')?.body?.statements;
  const interval=compact(settings?.[0])?.match(/^const intervalMs = resolveDurationMs\(env, '([A-Z_]+)', ([\d_]+)\)$/u);
  const backoff=compact(settings?.[1])?.match(/^const maxBackoffMs = resolveDurationMs\(env, '([A-Z_]+)', Math\.max\(intervalMs, ([\d_]+)\)\)$/u);
  const jitter=compact(settings?.[2])?.match(/^const jitter = Number\(env\.([A-Z_]+) \?\? ([\d.]+)\)$/u);
  expect(settings?.length===5&&interval&&backoff&&jitter&&
    compact(settings[3].expression)==='!Number.isFinite(jitter) || jitter < 0 || jitter > 1 || maxBackoffMs < intervalMs'&&
    compact(settings[4])==='return { intervalMs, maxBackoffMs, jitter }','configuration');
  const methods=new Map(schedule.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='DesktopUpdateSchedule')
    ?.members.filter(ts.isMethodDeclaration).map(method=>[method.name.getText(),method]));
  const loop=methods.get('schedule')?.body?.statements;
  const multiplier=compact(loop?.[2])?.match(/^this\.delay = failed \? Math\.min\(maxBackoffMs, this\.delay \* ([\d_]+)\) : intervalMs$/u);
  const floor=compact(loop?.[3])?.match(/^const lower = Math\.max\(([\d_]+), this\.delay \* \(1 - jitter\)\)$/u);
  expect(loop?.length===8&&multiplier&&floor&&compact(loop[0])==='if (this.disposed) return'&&
    compact(loop[1])==='const { intervalMs, maxBackoffMs, jitter } = this.config'&&
    compact(loop[4])==='const upper = Math.min(maxBackoffMs, this.delay * (1 + jitter))'&&
    compact(loop[5])==='const delay = Math.round(lower + (upper - lower) * this.random())'&&
    compact(loop[6])==='this.nextCheck = this.now() + delay'&&
    compact(loop[7]).includes('this.check(false, true)'), 'deadline and backoff');
  const check=methods.get('check');
  expect(check?.parameters.map(param=>param.getText()).join(', ')==='manual = false, force = manual'&&
    compact(check).includes('if (this.pending !== undefined && !manual) return this.pending')&&
    compact(check).includes('if (!force && this.now() < this.nextCheck) return this.updates.state')&&
    compact(check).includes("this.complete(state.phase === 'error' && state.failedOperation === 'check')")&&
    compact(methods.get('complete')).includes('if (--this.activeChecks !== 0) return')&&
    compact(methods.get('dispose')).includes('clearTimeout(this.timer)'), 'check and disposal');
  const number=text=>text.replaceAll('_','');
  const constant=(name,value,type='u64')=>'pub(super) const '+name+': '+type+' = '+value+';';
  return [
    '// Generated from the pinned desktop update schedule and duration validator.',
    constant('INTERVAL_ENV',JSON.stringify(interval[1]),'&str'),
    constant('BACKOFF_ENV',JSON.stringify(backoff[1]),'&str'),
    constant('JITTER_ENV',JSON.stringify(jitter[1]),'&str'),
    constant('DEFAULT_INTERVAL',number(interval[2])),
    constant('DEFAULT_BACKOFF',number(backoff[2])),
    constant('DEFAULT_JITTER',Number(jitter[2]).toFixed(12).replace(/0+$/u,'').replace(/\.$/u,'.0'),'f64'),
    constant('MIN_DURATION',number(limits[1])),
    constant('MAX_DURATION',number(limits[2])),
    'pub(super) fn next_delay(previous: u64, failed: bool, interval: u64, backoff: u64, jitter: f64, sample: f64) -> (u64, u64) {',
    '    let delay = if failed { previous.saturating_mul('+number(multiplier[1])+').min(backoff) } else { interval };',
    '    let lower = ('+number(floor[1])+'.0_f64).max(delay as f64 * (1.0 - jitter));',
    '    let upper = (backoff as f64).min(delay as f64 * (1.0 + jitter));',
    '    (delay, (lower + (upper - lower) * sample).round() as u64)',
    '}','',
  ].join('\n');
}
