import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/hook_protocol/js_regexp.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:90],s.count(old))
    s=s.replace(old,new)
rep('''    caps_before: usize,
    disjunction: usize,
}''','''    caps_before: usize,
    /// V8's `disjunction_capture_index`: the group's own index for a capture, else the captures started before it.
    cap_index: usize,
    /// V8 13.6's `non_participating_capture_group_interval`: captures that cannot take part in the current
    /// alternative, inherited from the enclosing group and widened at each `|`.
    interval: (usize, usize),
    /// The name of a named capture, declared when the group closes.
    name: Option<String>,
}''')
rep('''    next_disjunction: usize,
    /// Declared names with their group and the (disjunction, alternative) path to them.
    names: Vec<(String, usize, Vec<(usize, usize)>)>,''','''    /// Declared names with their group, in the order the groups closed.
    names: Vec<(String, usize)>,''')
rep('''    fn new(kind: Kind, flags: Flags, back: bool, caps_before: usize, disjunction: usize) -> Frame {
        Frame {
            kind,
            flags,
            back,
            alts: Vec::new(),
            terms: Vec::new(),
            caps_before,
            disjunction,
        }
    }''','''    fn new(
        kind: Kind,
        flags: Flags,
        back: bool,
        caps_before: usize,
        cap_index: usize,
        interval: (usize, usize),
    ) -> Frame {
        Frame {
            kind,
            flags,
            back,
            alts: Vec::new(),
            terms: Vec::new(),
            caps_before,
            cap_index,
            interval,
            name: None,
        }
    }''')
rep('''        self.next_disjunction = 1;
        let mut stack = vec![Frame::new(Kind::Root, Flags::default(), false, 0, 0)];''','''        let mut stack = vec![Frame::new(Kind::Root, Flags::default(), false, 0, 0, (0, 0))];''')
rep('''                    let top = stack.last_mut().ok_or("parser stack is empty")?;
                    let terms = std::mem::take(&mut top.terms);''','''                    let started = self.next_group;
                    let top = stack.last_mut().ok_or("parser stack is empty")?;
                    // V8 13.6 `RegExpParserState::NewAlternative`.
                    if top.interval.1 != 0 {
                        top.interval.1 = started;
                    } else {
                        top.interval = (top.cap_index, started);
                    }
                    let terms = std::mem::take(&mut top.terms);''')
rep('''                    let frame = stack.pop().ok_or("parser stack is empty")?;
                    let (kind, body, back, caps_before) = frame.finish();''','''                    let frame = stack.pop().ok_or("parser stack is empty")?;
                    if let Some(name) = &frame.name {
                        self.declare(name, frame.cap_index, frame.interval)?;
                    }
                    let (kind, body, back, caps_before) = frame.finish();''')
rep('''                    let top = stack.last().ok_or("parser stack is empty")?;
                    let (flags, back) = (top.flags, top.back);
                    // Only a named group needs its path (for the duplicate-name rule).
                    let named = self.at(1) == Some(0x3F)
                        && self.at(2) == Some(0x3C)
                        && !matches!(self.at(3), Some(0x3D) | Some(0x21));
                    let path: Vec<(usize, usize)> = if named {
                        stack
                            .iter()
                            .map(|f| (f.disjunction, f.alts.len()))
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let frame = self.open_group(flags, back, path)?;''','''                    let top = stack.last().ok_or("parser stack is empty")?;
                    let (flags, back, interval) = (top.flags, top.back, top.interval);
                    let frame = self.open_group(flags, back, interval)?;''')
rep('''        back: bool,
        path: Vec<(usize, usize)>,
    ) -> Result<Frame, String> {
        self.i += 1;
        let caps_before = self.next_group;
        let disjunction = self.next_disjunction;
        self.next_disjunction += 1;
        if !self.eat(b'?') {
            let g = self.new_group()?;
            return Ok(Frame::new(
                Kind::Group(Some(g)),
                flags,
                back,
                caps_before,
                disjunction,
            ));
        }''','''        back: bool,
        interval: (usize, usize),
    ) -> Result<Frame, String> {
        self.i += 1;
        let caps_before = self.next_group;
        if !self.eat(b'?') {
            let g = self.new_group()?;
            return Ok(Frame::new(
                Kind::Group(Some(g)),
                flags,
                back,
                caps_before,
                g,
                interval,
            ));
        }
        let mut name = None;''')
rep('''                let name = self.group_name()?;
                for (other, _, other_path) in &self.names {
                    if *other == name && !disjoint(other_path, &path) {
                        return err("Duplicate capture group name");
                    }
                }
                let g = self.new_group()?;
                self.names.push((name, g, path));
                (Kind::Group(Some(g)), flags, back)''','''                let g = self.new_group()?;
                name = Some(self.group_name()?);
                (Kind::Group(Some(g)), flags, back)''')
rep('''        Ok(Frame::new(kind, flags, back, caps_before, disjunction))
    }''','''        let cap_index = match kind {
            Kind::Group(Some(g)) => g,
            _ => self.next_group,
        };
        let mut frame = Frame::new(kind, flags, back, caps_before, cap_index, interval);
        frame.name = name;
        Ok(frame)
    }

    /// V8 13.6 `CreateNamedCaptureAtIndex`, run as the group closes, with the group's own state: every earlier
    /// group of the name must lie in the interval of captures that cannot take part. Node 24 therefore admits
    /// `(?<x>(?<x>a)|b)`, which Node 26 rejects.
    fn declare(&mut self, name: &str, g: usize, interval: (usize, usize)) -> Result<(), String> {
        for (other, index) in &self.names {
            if other == name && (*index < interval.0 || *index > interval.1) {
                return err("Duplicate capture group name");
            }
        }
        self.names.push((name.to_string(), g));
        Ok(())
    }''')
# remove disjoint fn
a=s.index('/// Two groups of one name may coexist only in different alternatives of a shared disjunction.')
b=s.index('// ---- Matcher ----')
s=s[:a]+s[b:]
rep('''            next_disjunction: 0,
''','')
rep('''                let groups: Vec<usize> = parser
                    .names
                    .iter()
                    .filter(|(n, _, _)| n == name)
                    .map(|(_, g, _)| *g)
                    .collect();''','''                let mut groups: Vec<usize> = parser
                    .names
                    .iter()
                    .filter(|(n, _)| n == name)
                    .map(|(_, g)| *g)
                    .collect();
                groups.sort_unstable();''')
open(p,'w').write(s)
