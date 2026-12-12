<<<<
    /// Chains by agent id, each tagged with the agent instance it belongs to
    /// (the original's `WeakMap<Agent, Chain>`): a later agent with the same
    /// id starts a fresh chain.
    chains: Mutex<HashMap<String, (usize, String, u64)>>,
====
    /// Chains keyed by agent id and agent instance (the original's
    /// `WeakMap<Agent, Chain>`): a later agent with the same id has its own
    /// chain, and a late result of the old instance never touches it.
    chains: Mutex<HashMap<(String, usize), (String, u64)>>,
>>>>
<<<<
    /// `observe(exec, result)`: advance the chain, returning the reminder text.
====
    /// `observe(exec, result)`: advance the chain, returning the reminder
    /// text and the chain count.
>>>>
<<<<
        is_error: bool,
    ) -> Option<String> {
====
        is_error: bool,
    ) -> Option<(String, u64)> {
>>>>
<<<<
            let count = match chains.get(agent) {
                Some((owner, previous, count)) if *owner == instance && *previous == key => count + 1,
                _ => 1,
            };
            chains.insert(agent.to_owned(), (instance, key, count));
====
            let chain = (agent.to_owned(), instance);
            let count = match chains.get(&chain) {
                Some((previous, count)) if *previous == key => count + 1,
                _ => 1,
            };
            chains.insert(chain, (key, count));
>>>>
<<<<
        Some(if count == self.thresholds[0] {
            GENTLE_REMINDER.to_owned()
        } else {
            detailed_reminder(name, count, &preview_arguments(&canonical, self.preview_chars))
        })
====
        let text = if count == self.thresholds[0] {
            GENTLE_REMINDER.to_owned()
        } else {
            detailed_reminder(name, count, &preview_arguments(&canonical, self.preview_chars))
        };
        Some((text, count))
>>>>
<<<<
        let text = self.observe_text(
====
        let (text, count) = self.observe_text(
>>>>
<<<<
        let count = self
            .chains
            .lock()
            .unwrap()
            .get(&exec.agent.id())
            .map_or(0, |chain| chain.2);
====
>>>>
<<<<
        let mut chains = self.chains.lock().unwrap();
        if chains.get(agent).is_some_and(|chain| chain.0 == instance) {
            chains.remove(agent);
        }
====
        self.chains.lock().unwrap().remove(&(agent.to_owned(), instance));
>>>>
