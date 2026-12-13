F='registries::connection plugin_manager::bundle_detail desktop_root'
C='plugin_host/registries/connection.rs'
MUTANTS=[
 ('m1-no-owner-check',C,'            Some(_) if !owner => Box::pin(async { Ok(FetchResponse::text(403, "forbidden")) }),\n','',F),
 ('m2-any-method',C,'                .and_then(|own| own.get(request.pathname()))\n                .filter(|route| route.methods.iter().any(|known| *known == request.method))\n','                .and_then(|own| own.get(request.pathname()))\n',F),
 ('m3-no-dup-check',C,'            if own.contains_key(&path) {','            if false {',F),
 ('m4-never-removed',C,'                    if own.get(&path).is_some_and(|known| known.id == id) {','                    if false {',F),
 ('m5-no-route-mount','plugins/plugin_manager/mod.rs','        ctx.plugin(Arc::new(DetailFileRoute(Arc::downgrade(&manager))), Value::Null, Default::default())?;\n','',F),
 ('m6-mode-any-method',C,'                .filter(|route| route.methods.iter().any(|known| known == method))\n','',F),
 ('m7-no-path-check',C,'    if endpoint_from_path(API_PATH, &route.path).is_none() {','    if false {',F),
 ('m8-no-query','plugins/plugin_manager/mod.rs','manager.serve_detail_file(request.query())','manager.serve_detail_file("")',F),
]
