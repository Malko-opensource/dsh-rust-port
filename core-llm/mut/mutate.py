#!/usr/bin/env python3
"""Apply each mutant alone, run its tests, restore the file byte for byte (cmp)."""
import os, shutil, subprocess, sys, filecmp
ROOT = os.path.expanduser('~/factory/dsh-rust-port-checks/core-llm')
SRC = ROOT + '/runtime/src/plugins/llm_deepseek/'
Q = ROOT + '/../integrator/cargo-q.sh'
MUTANTS = [
 ('M1', 'auth.rs', 'Some(AuthKind::Account) => vec![AuthKind::Account, AuthKind::ApiKey],', 'Some(AuthKind::Account) => vec![AuthKind::ApiKey, AuthKind::Account],', 'llm_deepseek::auth'),
 ('M2', 'auth.rs', 'if origin(&destination) != origin(&deployment)', 'if false', 'llm_deepseek::auth'),
 ('M3', 'auth.rs', 'format!("Bearer {value}")', 'value.clone()', 'llm_deepseek::auth'),
 ('M4', 'listing.rs', '_ => "leading-only".to_owned(),', '_ => value.as_str().unwrap_or("leading-only").to_owned(),', 'llm_deepseek::listing'),
 ('M5', 'listed_catalog.rs', 'Requirement::None => return (!known).then_some(Refusal::Unsupported),', 'Requirement::None => return None,', 'llm_deepseek::listing'),
 ('M6', 'listed_catalog.rs', 'route_max_tokens.min(limit)', 'route_max_tokens.max(limit)', 'llm_deepseek::listing'),
 ('M7', 'config.rs', 'if image_offload_byte_quantum > max_request_files_bytes {', 'if false {', 'llm_deepseek::config'),
 ('M8', 'listing_cache.rs', 'if let Some((_, done)) = &state.inflight {\n            return done.clone();\n        }', '', 'llm_deepseek::listing_cache'),
 ('M9', 'listing_cache.rs', 'if scope != state.scope {', 'if false {', 'llm_deepseek::listing_cache'),
 ('M10', 'provider.rs', 'Some(map) => map(error).await,', 'Some(_) => error,', 'llm_deepseek::account'),
 ('M11', 'provider.rs', 'if *options.signal.borrow() || auth.revoked.as_ref().is_some_and(|revoked| *revoked.borrow()) {', 'if *options.signal.borrow() {', 'llm_deepseek::account'),
 ('M12', 'account.rs', '                        if signed_out() {\n                            cancel_account_tasks(&ctx, PROVIDER);\n                        }', '', 'llm_deepseek::account'),
 ('M13', 'api_key.rs', 'api_key_headers: Some(vec!["x-api-key".into()]),', 'api_key_headers: None,', 'llm_deepseek::api_key'),
 ('M14', 'retry.rs', 'if !policy.always && previous_retry >= policy.max_retries {', 'if !policy.always && previous_retry > policy.max_retries {', 'llm_deepseek::retry'),
 ('M15', 'retry.rs', 'if *listener.lifetime.borrow() {', 'if false {', 'llm_deepseek::retry'),
 ('M16', 'retry.rs', 'Some(delay) if delay > policy.max_delay_ms => {', 'Some(delay) if false && delay > policy.max_delay_ms => {', 'llm_deepseek::retry'),
 ('M17', 'provider.rs', '                            if let Some(acceptance) = accept.take() {\n                                acceptance.run().await;\n                            }', '', 'llm_deepseek::provider'),
 ('M18', 'account.rs', '} else if error.code == "QUOTA" {', '} else if error.code == "QUOTA_X" {', 'llm_deepseek::account'),
 ('M20', 'retry.rs', 'let _guard = guard;', 'std::mem::forget(guard);', 'llm_deepseek::retry'),
 ('M21', 'provider.rs', 'if *caller.borrow() && !idle_timeout(&error) {', 'if *caller.borrow() && error.code != "TIMEOUT" {', 'llm_deepseek::provider'),
 ('M22', 'provider.rs', 'match tokio::time::timeout(idle, request).await {\n            Ok(outcome) => outcome,\n            Err(_) => Err(Failed::Request(LlmError::new(IDLE_TIMEOUT, "TIMEOUT"), None)),\n        }', 'request.await', 'llm_deepseek::provider::tests::a_stalled'),
 ('M23', 'listing_cache.rs', 'state.pending.push(refresh);', 'drop(refresh);', 'llm_deepseek::listing_cache'),
 ('M19', 'retry.rs', 'Some("step/start" | "turn/end") => state.clear(),', 'Some("turn/end") => state.clear(),', 'llm_deepseek::retry'),
]
only = set(sys.argv[1:])
env = dict(os.environ, PATH=os.path.expanduser('~/.cargo/bin') + ':' + os.environ['PATH'])
for name, file, old, new, filt in MUTANTS:
    if only and name not in only:
        continue
    path = SRC + file
    orig = path + '.mutorig'
    shutil.copyfile(path, orig)
    text = open(path).read()
    assert text.count(old) == 1, (name, text.count(old))
    open(path, 'w').write(text.replace(old, new))
    try:
        r = subprocess.run(['perl', '-e', 'alarm 900; exec @ARGV', Q, 'test', '--offline', '--manifest-path', 'runtime/Cargo.toml', '--lib', '--', 'plugins::' + filt],
                           cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        compiled = 'error[' not in out
        failed = [l for l in out.splitlines() if l.startswith('test ') and l.endswith('FAILED')]
        verdict = 'caught' if compiled and failed else ('COMPILE-ERROR' if not compiled else 'SURVIVED')
        print(name, file, verdict, [l.split(' ')[1] for l in failed][:3], flush=True)
    finally:
        shutil.copyfile(orig, path)
        os.remove(orig)
        assert filecmp.cmp(path, path, shallow=False)
    # Restored byte for byte against the pre-mutation text.
    assert open(path).read() == text, name
print('all restored')
