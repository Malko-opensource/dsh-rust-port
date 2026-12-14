// Generated from the pinned job event routing rules.
impl Hub {
    fn emit(&self, owner: Option<&WireText>, scope: Option<&Scope>, event: &JobEvent) {
        self.deliver_in(event, |filter| match filter {
            EventFilter::All => true,
            EventFilter::Owner(target) => owner.is_none_or(|owner| owner == target),
            EventFilter::Scope(_) => false,
        });
        self.deliver_in(event, |filter| matches!(filter, EventFilter::Scope(None)));
        if let Some(scope) = scope.filter(|_| owner.is_some()) {
            let subscribed: Vec<_> = {
                let state = self.0.lock().unwrap();
                scope.chain().into_iter().filter(|ancestor| {
                    state.entries.values().any(|(filter, _)| {
                        matches!(filter, EventFilter::Scope(Some(scope)) if scope.same(ancestor))
                    })
                }).collect()
            };
            for ancestor in subscribed {
                self.deliver_in(event, |filter| {
                    matches!(filter, EventFilter::Scope(Some(scope)) if scope.same(&ancestor))
                });
            }
        }
    }
}
