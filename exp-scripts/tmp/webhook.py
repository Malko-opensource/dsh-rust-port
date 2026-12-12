import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/webhook/runtime.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:80],s.count(old))
    s=s.replace(old,new)
rep('''#[derive(Default)]
struct State {''','''#[derive(Default)]
struct State {''')
rep('''/// `WebhookRuntime`.
pub struct WebhookRuntime {
    state: Mutex<State>,''','''/// The disposer `register` returns, bound to that registration (not to its id): it hides the rule, aborts its
/// signal with `webhook rule "<id>" was disposed` and waits until its active invocations settle. It is memoised: a
/// repeated or concurrent call waits for the same invocations, and it never touches a later rule that reuses the id.
#[derive(Clone)]
pub struct RuleDisposer {
    state: Arc<Mutex<State>>,
    registration: Arc<Registration>,
}

impl RuleDisposer {
    pub fn dispose(&self) {
        {
            let mut state = self.state.lock().expect("runtime lock");
            if let Some(index) = state
                .rules
                .iter()
                .position(|r| Arc::ptr_eq(r, &self.registration))
            {
                let registration = state.rules.remove(index);
                state.retired.push(registration);
            }
        }
        WebhookRuntime::abort(&self.registration);
        self.registration.active.wait();
        WebhookRuntime::prune(&self.state);
    }
}

/// `WebhookRuntime`.
pub struct WebhookRuntime {
    state: Arc<Mutex<State>>,''')
rep('''            state: Mutex::new(State::default()),''','''            state: Arc::new(Mutex::new(State::default())),''')
rep('''    /// `register(rule)`; [`Self::unregister`] is its disposer.
    pub fn register(&self, id: &str, kind: &str, run: RuleRun) -> Result<(), String> {''','''    /// `register(rule)`, returning the registration's disposer.
    pub fn register(&self, id: &str, kind: &str, run: RuleRun) -> Result<RuleDisposer, String> {''')
rep('''        state.rules.push(Arc::new(Registration {
            id: id.to_string(),
            kind: kind.to_string(),
            run,
            signal: AbortSignal::new(),
            active: Arc::new(Completion::default()),
        }));
        Ok(())
    }''','''        let registration = Arc::new(Registration {
            id: id.to_string(),
            kind: kind.to_string(),
            run,
            signal: AbortSignal::new(),
            active: Arc::new(Completion::default()),
        });
        state.rules.push(Arc::clone(&registration));
        Ok(RuleDisposer {
            state: Arc::clone(&self.state),
            registration,
        })
    }''')
a=s.index('    /// The registration disposer: stop routing to the rule')
b=s.index('    fn abort(registration: &Registration) {')
s=s[:a]+s[b:]
rep('''    /// Forget retired registrations whose invocations have all settled.
    fn prune(&self) {
        let mut state = self.state.lock().expect("runtime lock");''','''    /// Forget retired registrations whose invocations have all settled.
    fn prune(state: &Mutex<State>) {
        let mut state = state.lock().expect("runtime lock");''')
rep('''        for registration in &rules {
            registration.active.wait();
        }
        self.prune();''','''        for registration in &rules {
            registration.active.wait();
        }
        Self::prune(&self.state);''')
open(p,'w').write(s)

# mod.rs WebhookRules: token-bound disposal
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/webhook/mod.rs'
s=open(p).read()
rep('''#[derive(Debug, Default)]
pub struct WebhookRules {
    rules: Vec<(String, String)>,
    closing: bool,
}''','''#[derive(Debug, Default)]
pub struct WebhookRules {
    rules: Vec<(String, String, u64)>,
    next: u64,
    closing: bool,
}

/// Names one registration of [`WebhookRules`]; disposing it never removes a later rule that reuses the id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleToken(u64);''')
rep('''    pub fn register(&mut self, id: &str, kind: &str) -> Result<(), String> {''','''    pub fn register(&mut self, id: &str, kind: &str) -> Result<RuleToken, String> {''')
rep('''        if self.rules.iter().any(|(r, _)| r == id) {
            return Err(format!("webhook rule \\"{id}\\" is already registered"));
        }
        self.rules.push((id.to_string(), kind.to_string()));
        Ok(())
    }

    /// The disposer of a registration.
    pub fn unregister(&mut self, id: &str) {
        self.rules.retain(|(r, _)| r != id);
    }''','''        if self.rules.iter().any(|(r, _, _)| r == id) {
            return Err(format!("webhook rule \\"{id}\\" is already registered"));
        }
        self.next += 1;
        self.rules.push((id.to_string(), kind.to_string(), self.next));
        Ok(RuleToken(self.next))
    }

    /// The disposer of one registration.
    pub fn unregister(&mut self, token: RuleToken) {
        self.rules.retain(|(_, _, t)| *t != token.0);
    }''')
open(p,'w').write(s)
