import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/hook_protocol/tests.rs'
s=open(p).read()
def rep(old,new):
    global s
    assert s.count(old)==1,(old[:80],s.count(old))
    s=s.replace(old,new)
rep('''/// The generated corpus (`js_regexp_corpus.json`, from `exp-scripts/regexp/gen-corpus.mjs` with Node 26.13.1):
/// seeded random patterns over every construct of the grammar, targeted direction-sensitive captures, group names,
/// modifiers, duplicate names and Annex B escapes, each against a shared input list; `null` is a `SyntaxError` from
/// `new RegExp`. Long cases are concatenations of `[piece, repeat]`; V8's compile-time refusals at first `.test`
/// ("Stack overflow", "Regular expression too large") are a recorded divergence: the port matches them.''','''/// The generated corpus (`js_regexp_corpus.json`, from `exp-scripts/regexp/gen-corpus.mjs` with Node 24.22.3, the
/// original's CI runtime): seeded random patterns over every construct of the grammar, a seeded section of nested and
/// sibling duplicate names, and targeted direction-sensitive captures, group names, modifiers, one-byte `(?i:)`
/// folding, duplicate names and Annex B escapes, each against a shared input list; `null` is a `SyntaxError` from
/// `new RegExp`. Long cases are concatenations of `[piece, repeat]`, each recorded in its own Node process.
///
/// Known difference, not counted as parity: V8 refuses the deepest nestings at first `.test` ("Stack overflow") or
/// aborts the process in its compiler (`fatal: SIGABRT`); the port answers them. Exactly those rows may differ.
/// The same generator under Node 26.13.1 differs from Node 24 in 85 rows and 4 long cases (Unicode 18 names,
/// one-byte folding, the duplicate-name rule); the port follows Node 24.''')
rep('''    let mut mismatches = Vec::new();
    let mut pairs = 0;
    for case in corpus["cases"]''','''    assert_eq!(corpus["node"], "v24.22.3");
    let mut mismatches = Vec::new();
    let mut pairs = 0;
    for case in corpus["cases"]''')
rep('''    for case in corpus["long"].as_array().unwrap() {''','''    let mut refused = Vec::new();
    for (index, case) in corpus["long"].as_array().unwrap().iter().enumerate() {''')
rep('''            // V8 refused to compile it for the match; the port must still answer without crashing.
            Value::String(_) => {
                let _ = compiled.map(|re| re.test(&input));
            }
            other => panic!("unexpected result {other}"),
        }
        pairs += 1;
    }
    assert!(pairs > 90_000, "{pairs} pairs");''','''            // V8 refused the match; the port answers it (the known difference).
            Value::String(reason) => {
                refused.push((index, reason.clone()));
                match compiled {
                    Ok(re) => {
                        let _ = re.test(&input);
                    }
                    Err(error) => mismatches.push(format!(
                        "long {label:?}: V8 parsed it ({reason}), the port refused it: {error}"
                    )),
                }
                continue;
            }
            other => panic!("unexpected result {other}"),
        }
        pairs += 1;
    }
    let expected_refusals: Vec<(usize, String)> = [
        (10, "exec: Stack overflow"),
        (11, "exec: Stack overflow"),
        (13, "exec: Stack overflow"),
        (17, "fatal: SIGABRT"),
        (18, "fatal: SIGABRT"),
    ]
    .iter()
    .map(|(i, r)| (*i, r.to_string()))
    .collect();
    assert_eq!(refused, expected_refusals, "the known-difference rows");
    assert!(pairs > 115_000, "{pairs} pairs");''')
# fold test appended after corpus test
anchor='/// Parsing, matching and dropping use no native stack'
fold='''/// Case folding under `(?i:)` for every non-surrogate UTF-16 unit against the generated `Canonicalize` table
/// (Node 24.22.3, Unicode 17.0), as `exp-scripts/regexp/check-fold.mjs` checks V8: a unit matches each member of
/// its fold class, its neighbours and its ASCII case partner exactly when the canonical forms agree. That script
/// finds three exceptions on Node 24 (263,502 checks), all a one-byte subject against a non-Latin-1 pattern unit;
/// the port reproduces them.
#[test]
fn js_regexp_folds_like_node_24() {
    use super::js_regexp_tables::CANONICALIZE;
    let canon = |u: u16| {
        CANONICALIZE
            .binary_search_by_key(&u, |(a, _)| *a)
            .map_or(u, |i| CANONICALIZE[i].1)
    };
    let surrogate = |u: u16| (0xD800..=0xDFFF).contains(&u);
    let mut classes: std::collections::HashMap<u16, Vec<u16>> = std::collections::HashMap::new();
    for u in 0..=0xFFFFu16 {
        classes.entry(canon(u)).or_default().push(u);
    }
    let exceptions = [(0x178u16, 0xFFu16), (0x39C, 0xB5), (0x3BC, 0xB5)];
    let mut checked = 0;
    let mut bad = Vec::new();
    for u in (0..=0xFFFFu16).filter(|u| !surrogate(*u)) {
        let atom = js_regexp::JsRegExp::new(&format!("^(?i:\\\\u{:04x})$", u)).unwrap();
        let class = js_regexp::JsRegExp::new(&format!("^(?i:[\\\\u{:04x}])$", u)).unwrap();
        let mut candidates = classes[&canon(u)].clone();
        candidates.extend([u ^ 0x20, u.wrapping_add(1), u.wrapping_sub(1)]);
        candidates.sort_unstable();
        candidates.dedup();
        for v in candidates.into_iter().filter(|v| !surrogate(*v)) {
            let want = canon(u) == canon(v) && !exceptions.contains(&(u, v));
            let text = String::from_utf16(&[v]).unwrap();
            let (a, c) = (atom.test(&text), class.test(&text));
            checked += 1;
            if a != want || c != want {
                bad.push(format!("{u:04x} {v:04x}: atom {a}, class {c}, want {want}"));
            }
        }
    }
    assert!(checked > 130_000, "{checked} checks");
    assert!(bad.is_empty(), "{} mismatches:\\n{}", bad.len(), bad.join("\\n"));
}

'''
s=s.replace(anchor, fold+anchor,1)
open(p,'w').write(s)
