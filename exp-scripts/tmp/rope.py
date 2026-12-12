import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import re
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/hook_protocol/js_regexp.rs'; s=open(p).read()
def rep(a,b):
    global s
    assert a in s, a[:80]
    s=s.replace(a,b,1)
rep("""/// A compiled pattern.
#[derive(Clone, Debug)]
pub struct JsRegExp {""","""/// Code under construction: a rope of instructions, so wrapping a group or a loop around a body moves it instead
/// of copying it, and deep nesting costs no more than flat code. Flattening and dropping are iterative.
struct Code {
    len: usize,
    parts: Vec<Part>,
}

enum Part {
    One(Inst),
    Many(Code),
}

impl Code {
    fn one(inst: Inst) -> Code {
        Code {
            len: 1,
            parts: vec![Part::One(inst)],
        }
    }

    fn empty() -> Code {
        Code {
            len: 0,
            parts: Vec::new(),
        }
    }

    fn push(&mut self, inst: Inst) {
        self.len += 1;
        self.parts.push(Part::One(inst));
    }

    fn append(&mut self, code: Code) {
        self.len += code.len;
        self.parts.push(Part::Many(code));
    }

    fn cat(items: Vec<Code>) -> Code {
        let mut out = Code::empty();
        for item in items {
            out.append(item);
        }
        out
    }

    fn flatten(mut self) -> Vec<Inst> {
        let mut out = Vec::with_capacity(self.len);
        let mut stack = vec![std::mem::take(&mut self.parts).into_iter()];
        while let Some(top) = stack.last_mut() {
            match top.next() {
                None => {
                    stack.pop();
                }
                Some(Part::One(inst)) => out.push(inst),
                Some(Part::Many(mut code)) => stack.push(std::mem::take(&mut code.parts).into_iter()),
            }
        }
        out
    }
}

impl Drop for Code {
    fn drop(&mut self) {
        let mut pending = std::mem::take(&mut self.parts);
        while let Some(part) = pending.pop() {
            if let Part::Many(mut code) = part {
                pending.append(&mut code.parts);
            }
        }
    }
}

/// A compiled pattern.
#[derive(Clone, Debug)]
pub struct JsRegExp {""")
rep("""    alts: Vec<Vec<Inst>>,
    terms: Vec<Vec<Inst>>,""","""    alts: Vec<Code>,
    terms: Vec<Code>,""")
rep("""fn sequence(mut terms: Vec<Vec<Inst>>, back: bool) -> Vec<Inst> {
    if back {
        terms.reverse();
    }
    terms.into_iter().flatten().collect()
}""","""fn sequence(mut terms: Vec<Code>, back: bool) -> Code {
    if back {
        terms.reverse();
    }
    Code::cat(terms)
}""")
start=s.index("/// `A1 | A2 | … | An` as splits and jumps.")
end=s.index("impl Frame {")
s=s[:start]+"""/// `A1 | A2 | … | An` as splits and jumps.
fn alternation(mut alts: Vec<Code>) -> Code {
    if alts.len() == 1 {
        return alts.pop().unwrap_or_else(Code::empty);
    }
    let count = alts.len();
    let total: usize = alts.iter().map(|a| a.len).sum::<usize>() + 2 * (count - 1);
    let mut out = Code::empty();
    for (index, alt) in alts.into_iter().enumerate() {
        let last = index + 1 == count;
        if !last {
            // Split, then the alternative, then a jump past the rest.
            out.push(Inst::Split {
                prefer: 1,
                other: alt.len as isize + 2,
            });
        }
        out.append(alt);
        if !last {
            let here = out.len;
            out.push(Inst::Jump((total - here) as isize));
        }
    }
    out
}

"""+s[end:]
rep("""    fn finish(mut self) -> (Kind, Vec<Inst>, bool, usize) {""","""    fn finish(mut self) -> (Kind, Code, bool, usize) {""")
rep("""    fn parse(&mut self) -> Result<Vec<Inst>, String> {""","""    fn parse(&mut self) -> Result<Vec<Inst>, String> {
        let code = self.parse_code()?;
        let mut program = code.flatten();
        program.push(Inst::Match);
        Ok(program)
    }

    fn parse_code(&mut self) -> Result<Code, String> {""")
rep("""                            let mut out = Vec::with_capacity(body.len() + 2);
                            out.push(Inst::Save(first));
                            out.extend(body);
                            out.push(Inst::Save(last));""","""                            let mut out = Code::one(Inst::Save(first));
                            out.append(body);
                            out.push(Inst::Save(last));""")
rep("""                            let mut out = Vec::with_capacity(body.len() + 2);
                            out.push(Inst::LookStart {
                                negate,
                                end: body.len() as isize + 2,
                            });
                            out.extend(body);""","""                            let mut out = Code::one(Inst::LookStart {
                                negate,
                                end: body.len as isize + 2,
                            });
                            out.append(body);""")
rep("""                    let path: Vec<(usize, usize)> =
                        stack.iter().map(|f| (f.disjunction, f.alts.len())).collect();""","""                    // Only a named group needs its path (for the duplicate-name rule).
                    let named = self.at(1) == Some(0x3F)
                        && self.at(2) == Some(0x3C)
                        && !matches!(self.at(3), Some(0x3D) | Some(0x21));
                    let path: Vec<(usize, usize)> = if named {
                        stack.iter().map(|f| (f.disjunction, f.alts.len())).collect()
                    } else {
                        Vec::new()
                    };""")
rep("""        let (_, mut body, _, _) = root.finish();
        body.push(Inst::Match);
        Ok(body)""","""        let (_, body, _, _) = root.finish();
        Ok(body)""")
rep("""        chunk: Vec<Inst>,
        quantifiable: bool,
        caps_before: usize,
    ) -> Result<Vec<Inst>, String> {""","""        chunk: Code,
        quantifiable: bool,
        caps_before: usize,
    ) -> Result<Code, String> {""")
rep("""        let body_len = chunk.len() + usize::from(reset) + 1;
        let mut out = Vec::with_capacity(body_len + 3);
        out.push(Inst::RepStart(reg));""","""        let body_len = chunk.len + usize::from(reset) + 1;
        let mut out = Code::one(Inst::RepStart(reg));""")
rep("""        out.extend(chunk);
        let tail = out.len() as isize;""","""        out.append(chunk);
        let tail = out.len as isize;""")
rep("""    fn atom(&mut self, flags: Flags, back: bool) -> Result<(Vec<Inst>, bool), String> {""","""    fn atom(&mut self, flags: Flags, back: bool) -> Result<(Code, bool), String> {""")
a=s.index("    fn atom(&mut self, flags: Flags, back: bool)")
b=s.index("    /// Annex B legacy octal escape")
body=s[a:b]
body=body.replace("vec![Inst::Start {\n                        multi: flags.multi,\n                    }]","Code::one(Inst::Start {\n                        multi: flags.multi,\n                    })")
body=body.replace("vec![Inst::End {\n                        multi: flags.multi,\n                    }]","Code::one(Inst::End {\n                        multi: flags.multi,\n                    })")
body=body.replace("vec![Inst::WordBoundary(!negate)]","Code::one(Inst::WordBoundary(!negate))")
body=body.replace("vec![Inst::Set {\n                        ranges,\n                        negate,\n                        ci,\n                        back,\n                    }]","Code::one(Inst::Set {\n                        ranges,\n                        negate,\n                        ci,\n                        back,\n                    })")
body=body.replace("(vec![set], true)","(Code::one(set), true)")
body=body.replace("(vec![self.atom_escape(ci, back)?], true)","(Code::one(self.atom_escape(ci, back)?), true)")
body=body.replace("(vec![Inst::Unit { unit, ci, back }], true)","(Code::one(Inst::Unit { unit, ci, back }), true)")
s=s[:a]+body+s[b:]
open(p,'w').write(s)
