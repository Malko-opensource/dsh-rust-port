MUTANTS=[
 ('m7-no-unload-guard','plugin_host/loader.rs','if this.ctx.root().is_unloading() && !deferral.pending.is_empty() {','if false {','plugin_host::loader'),
 ('m8-flag-not-set','plugin_host/context.rs','        self.root.unloading.store(true, Ordering::SeqCst);\n','','plugin_host::loader'),
]
