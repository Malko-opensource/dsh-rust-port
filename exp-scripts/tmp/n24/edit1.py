import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import re,sys
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/hook_protocol/js_regexp.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:80],s.count(old))
    s=s.replace(old,new)
# backref: sequence of every group of the name, in index order
old=s[s.index('                Inst::BackRef { groups, ci, back } => {'):s.index('                Inst::NamedRef { .. } => false,')]
new='''                Inst::BackRef { groups, ci, back } => {
                    // V8 matches `\\k<name>` as one back reference per group of the name, in group order; an unset
                    // group matches empty. With disjoint duplicates this is the participating group.
                    pc += 1;
                    let mut at = pos;
                    let mut ok = true;
                    let order: Box<dyn Iterator<Item = &usize>> = if *back {
                        Box::new(groups.iter().rev())
                    } else {
                        Box::new(groups.iter())
                    };
                    for g in order {
                        let (s, e) = (m.caps[2 * g], m.caps[2 * g + 1]);
                        if s == UNSET || e == UNSET {
                            continue;
                        }
                        let len = e.saturating_sub(s);
                        let from = if *back {
                            at.checked_sub(len)
                        } else {
                            Some(at).filter(|p| p + len <= t.len())
                        };
                        match from {
                            Some(f) if (0..len).all(|k| same_unit(t[s + k], t[f + k], *ci)) => {
                                at = if *back { f } else { at + len };
                            }
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        pos = at;
                    }
                    ok
                }
'''
s=s.replace(old,new)
# one-byte rule
rep('''                        Some(c) if same_unit(*c, *unit, *ci) => {''','''                        Some(c) if !(m.one_byte && *unit > 0xFF) && same_unit(*c, *unit, *ci) => {''')
rep('''                        Some(c) if class_has(ranges, *c, *ci) != *negate => {''','''                        Some(c)
                            if !(m.one_byte && !*negate && ranges.iter().all(|(lo, _)| *lo > 0xFF))
                                && class_has(ranges, *c, *ci) != *negate =>
                        {''')
rep('''struct Machine {
    caps: Vec<usize>,''','''struct Machine {
    /// The subject has no unit above U+00FF: V8 13.6 (Node 24) compiles its one-byte matcher, which drops a
    /// character above U+00FF and a class whose members all lie above U+00FF before case folding, because a
    /// `(?i:)` modifier does not set the pattern-wide flag that check reads. Node 26 folds them (`(?i:Ÿ)` matches
    /// `ÿ`); the port follows Node 24, the original's CI runtime.
    one_byte: bool,
    caps: Vec<usize>,''')
rep('''        let mut machine = Machine::default();''','''        let mut machine = Machine {
            one_byte: units.iter().all(|u| *u <= 0xFF),
            ..Machine::default()
        };''')
open(p,'w').write(s)
