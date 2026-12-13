import ts from 'typescript';

export const policySource = 'apps/desktop/src/mandatory-update-policy.ts';
export const policyTarget = 'desktop/src/mandatory_policy_contract.rs';

export function desktopMandatoryPolicy(bytes) {
  const tree = ts.createSourceFile(policySource, bytes.toString(), ts.ScriptTarget.Latest, true);
  if (tree.parseDiagnostics.length) throw Error('Invalid desktop policy source');
  const named = name => tree.statements.find(node => node.name?.text === name);
  const read = (node, pattern) => {
    const match = node?.getText(tree).replace(/\s+/gu, ' ').match(pattern);
    if (!match) throw Error('Unsupported desktop policy expression: ' + pattern);
    return match.slice(1).map(value => /^[\d_.]+$/u.test(value) ? value.replaceAll('_', '') : value);
  };
  const config = named('resolveDesktopPolicyConfig');
  const parser = named('parsePolicy');
  const page = named('desktopPolicyPage');
  const check = named('DesktopMandatoryUpdatePolicy')?.members.find(member => member.name?.text === 'check');
  const [minimum, maximum] = read(config, /duration < ([\d_]+) \|\| duration > ([\d_]+)/u);
  const [interval] = read(config, /duration\('intervalMs', ([\d_]+)\)/u);
  const [timeout] = read(config, /duration\('timeoutMs', ([\d_]+)\)/u);
  const [backoff] = read(config, /duration\('maxBackoffMs', ([\d_]+)\)/u);
  const [jitter] = read(config, /const jitter = value\.jitter \?\? ([\d.]+)/u);
  const [urlLimit] = read(page, /value\.length > (\d+)/u);
  const [blocked] = read(parser, /root\?\.code === (\d+)/u);
  read(parser, /ok && root\?\.code === 0 && data\?\.biz_code === 0 && data\.biz_data === null/u);
  const [title] = read(parser, /text\(content\?\.title, ([\d_]+)\)/u);
  const [detail] = read(parser, /text\(content\?\.detail, ([\d_]+)\)/u);
  const [endpoint] = read(check, /new URL\('([^']+)', this\.config\.origin\)/u);
  const [exponent] = read(check, /intervalMs \* 2 \*\* Math\.min\(this\.failures, (\d+)\)/u);
  read(check, /Math\.round\(base \* \(1 \+ this\.random\(\) \* this\.config\.jitter\)\)/u);
  const values = {MIN_DURATION:minimum, MAX_DURATION:maximum, INTERVAL:interval, TIMEOUT:timeout, BACKOFF:backoff};
  return [
    '// Generated from the pinned desktop mandatory-update policy.',
    ...Object.entries(values).map(([key,value]) => `pub(super) const ${key}: u64 = ${value};`),
    `pub(super) const JITTER: f64 = ${jitter};`,
    `pub(super) const URL_LIMIT: usize = ${urlLimit};`,
    `pub(super) const BLOCKED_CODE: u64 = ${blocked};`,
    `pub(super) const TITLE_LIMIT: usize = ${title};`,
    `pub(super) const DETAIL_LIMIT: usize = ${detail};`,
    `pub(super) const ENDPOINT: &str = ${JSON.stringify(endpoint)};`,
    'pub(super) fn next_delay(interval: u64, backoff: u64, jitter: f64, failures: u32, sample: f64) -> u64 {',
    `    let base = interval.saturating_mul(1 << failures.min(${exponent})).min(backoff);`,
    '    ((base as f64 * (1.0 + sample * jitter)).round() as u64).min(backoff)',
    '}',
    '',
  ].join('\n');
}
