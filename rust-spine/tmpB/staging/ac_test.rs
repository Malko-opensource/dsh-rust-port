
/// Ask 57 (action-cards index.ts `isPluginStopping`): the plugin refuses
/// new work while an ancestor fiber unloads, before its own effects run
/// (the parent's later effects are disposed first).
#[test]
fn an_unloading_ancestor_stops_the_plugin() {
    use crate::plugin_host::context::Scope;
    use crate::plugin_host::fiber::Plugin;
    use crate::plugin_host::registries::projections::SessionProjections;
    use crate::plugin_host::{Context, Root, RootFacts};
    use std::sync::{Arc, Mutex};
    type Seen = Arc<Mutex<Vec<bool>>>;
    struct Parent(Seen);
    impl Plugin for Parent {
        fn name(&self) -> &str {
            "parent"
        }
        fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
            let fiber = ctx.plugin(Arc::new(super::ActionCardsPlugin), json!({}), Scope::default())?;
            let service = ctx.for_fiber(fiber).get::<super::ActionCards>("actionCards").ok_or("no actionCards")?;
            self.0.lock().unwrap().push(service.is_stopping());
            let seen = self.0.clone();
            ctx.effect(move || seen.lock().unwrap().push(service.is_stopping()))?;
            Ok(())
        }
    }
    let ctx = Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/".into(),
        env: Default::default(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    ctx.provide("sessionProjections", Arc::new(SessionProjections::default()), None).unwrap();
    let seen: Seen = Arc::default();
    let parent = ctx.plugin(Arc::new(Parent(seen.clone())), Value::Null, Scope::default()).unwrap();
    parent.stop(&ctx);
    assert_eq!(*seen.lock().unwrap(), [false, true], "running, then stopping while the parent unloads");
}
