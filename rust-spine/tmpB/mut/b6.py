MUTANTS=[
 ('m1-no-closing-check','plugins/hmr/mod.rs','if started && !closing.load(Ordering::SeqCst) {','if started {','plugins::hmr'),
 ('m2-no-early-effect','plugins/hmr/mod.rs','                hmr.inner.closing.store(true, Ordering::SeqCst);\n                hmr.decide_ready(false);\n            })?;','            })?;','plugins::hmr'),
 ('m3-no-ready-false','plugins/hmr/mod.rs','                hmr.inner.closing.store(true, Ordering::SeqCst);\n                hmr.decide_ready(false);\n','                hmr.inner.closing.store(true, Ordering::SeqCst);\n','plugins::hmr'),
 ('m4-new-mounts-now','plugin_host/loader.rs','            deferral.pending.push(Pending {\n                ctx: ctx.clone(),\n                row: row.clone(),\n                tree: tree.to_owned(),\n                at: report.entries.len(),\n            });\n        }','            if previous.is_some() { deferral.pending.push(Pending { ctx: ctx.clone(), row: row.clone(), tree: tree.to_owned(), at: report.entries.len() }); } else { mount_tree(ctx, std::slice::from_ref(row), self.catalog.as_ref(), base_url, report, tree); }\n        }','plugin_host::loader'),
 ('m5-reverse-order','plugin_host/loader.rs','for pending in deferral.pending {','for pending in deferral.pending.into_iter().rev() {','plugin_host::loader'),
 ('m6-no-shift','plugin_host/loader.rs','shift += mounted.entries.len();','shift += 0;','plugin_host::loader'),
]
