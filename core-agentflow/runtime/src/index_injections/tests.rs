use super::*;
use serde_json::json;
fn plugin(name: &str) -> Value {
    json!({"name":name})
}
fn graph() -> Value {
    json!({"rev":"1234","entries":[],"batches":[{"phase":"bootstrap","url":"plugins/??bootstrap"},
    {"phase":"application","url":"plugins/??application"}]})
}
#[test]
fn prepended_theme_deferred_remote_and_module_batch_order() {
    let selected = [
        plugin(REMOTE_ACCESS),
        plugin(CONTACT),
        plugin(WEB),
        plugin(MODULES),
        plugin(THEME),
    ];
    let rows = collect_desktop_owner(&selected, &graph()).unwrap();
    assert!(matches!(&rows[0],IndexInjection::Style{text} if text==contract::SYSTEM_CSS));
    assert!(matches!(
        &rows[1],
        IndexInjection::Script {
            placement: Placement::Body,
            ..
        }
    ));
    assert!(matches!(&rows[2],IndexInjection::Global{name,..} if name==contract::CONTACT_GLOBAL));
    assert!(
        matches!(&rows[3],IndexInjection::Global{name,value:Some(value)} if name==contract::REMOTE_GLOBAL&&value==&json!({"type":"baseline","owner":true}))
    );
    assert!(
        matches!(&rows[4],IndexInjection::Script{placement:Placement::Head,text} if text==contract::QUEUE)
    );
    assert!(matches!(&rows[5],IndexInjection::ScriptPreload{src} if src.ends_with("application")));
    assert!(
        matches!(&rows[6],IndexInjection::ScriptSrc{placement:Placement::Head,src} if src.ends_with("bootstrap"))
    );
    assert!(
        matches!(&rows[7],IndexInjection::Global{name,value:Some(value)} if name=="__DSH_BOOT__"&&value==&graph())
    );
}
#[test]
fn plugin_selection_is_scoped_and_conditional() {
    let rows = [
        plugin(WEB),
        json!({"group":true,"disabled":true,"config":[plugin(CONTACT)]}),
        json!({"group":true,"isolate":{"webServer":"other"},"config":[plugin(REMOTE_ACCESS)]}),
        json!({"name":MODULES,"disabled":{"__jsExpr":"ctx.get('profileContext')?.name !== 'desktop'"}}),
    ];
    assert_eq!(
        collect_desktop_owner(&rows, &graph()).unwrap(),
        module_rows(&graph()).unwrap()
    );
    assert!(collect_desktop_owner(&[plugin(CONTACT)], &graph()).is_err());
    assert!(collect_desktop_owner(
        &[
            plugin(WEB),
            json!({"name":CONTACT,"disabled":{"__jsExpr":"custom()"}})
        ],
        &graph()
    )
    .is_err());
}
#[test]
fn stream_owner_requires_root_providers_and_declared_remotes() {
    let mut rows = vec![plugin(TYPERT), plugin(REMOTE_ACCESS), plugin(GATEWAY)];
    assert_eq!(gateway_stream_services(&rows).unwrap(), (true, false));
    rows.push(plugin(REMOTES));
    assert_eq!(gateway_stream_services(&rows).unwrap(), (true, true));
    rows[3]["isolate"] = json!({"typertGateway":"other"});
    assert_eq!(gateway_stream_services(&rows).unwrap(), (true, false));
    rows[0]["disabled"] = json!(true);
    assert_eq!(gateway_stream_services(&rows).unwrap(), (false, false));
}
#[test]
fn public_table_preserves_prepend_and_distinguishes_absent_and_null_globals() {
    let mut listeners = IndexListeners::default();
    listeners.register(false, |out| {
        out.push(IndexInjection::Global {
            name: "first".into(),
            value: None,
        });
        Ok(())
    });
    listeners.register(true, |out| {
        out.push(global("before", Value::Null));
        Ok(())
    });
    listeners.register(false, |out| {
        out.push(IndexInjection::Html {
            placement: Placement::Body,
            html: "<main></main>".into(),
        });
        Ok(())
    });
    let value = serde_json::to_value(listeners.collect().unwrap()).unwrap();
    assert_eq!(
        value,
        json!([{"kind":"global","name":"before","value":null},{"kind":"global","name":"first"},{"kind":"html","placement":"body","html":"<main></main>"}])
    );
}

#[test]
fn service_identity_follows_labeled_and_private_realms_but_not_intercept_metadata() {
    let provider = json!({"group":true,"isolate":{"typert":"same"},"config":[plugin(TYPERT)]});
    let client = json!({"name":GATEWAY,"isolate":{"typert":"same"},"intercept":{"typertGateway":{"log":true}}});
    let mut rows = vec![provider, client, plugin(REMOTE_ACCESS), plugin(REMOTES)];
    assert_eq!(gateway_stream_services(&rows).unwrap(), (true, true));
    rows[0]["isolate"]["typert"] = json!(true);
    rows[1]["isolate"]["typert"] = json!(true);
    assert_eq!(gateway_stream_services(&rows).unwrap(), (false, false));
    let isolated_access = json!({"name":REMOTE_ACCESS,"isolate":{"remoteAccess":"other"}});
    let intercepted_theme = json!({"name":THEME,"intercept":{"webServer":{"option":true}}});
    assert_eq!(
        collect_desktop_owner(&[plugin(WEB), intercepted_theme, isolated_access], &graph())
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn default_webserver_needs_the_selected_web_startup_provider() {
    let web = json!({"name":WEB,"inject":["webStartup"]});
    assert!(collect_desktop_owner(&[web.clone()], &graph()).is_err());
    assert!(
        collect_desktop_owner(&[web.clone(), plugin(STARTUP)], &graph())
            .unwrap()
            .is_empty()
    );
    let outside = json!({"name":STARTUP,"isolate":{"webStartup":true}});
    assert!(collect_desktop_owner(&[web, outside], &graph()).is_err());
}
