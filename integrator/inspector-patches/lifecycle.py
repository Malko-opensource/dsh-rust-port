import os, subprocess
from make import patch, ROOT

def new_file(rel, text, out):
    path = out + '.new'
    open(path, 'w').write(text)
    d = subprocess.run(['diff', '-u', '--label', '/dev/null', '--label', 'b/' + rel, '/dev/null', path],
                       capture_output=True, text=True).stdout
    os.remove(path)
    return d

PLUGIN = r'''//! `@deepseek-ai/dsh-experimental-inspector` Host face (host/plugin.ts `apply`): the
//! lifecycle owner of the inspector for every front end that mounts the plugin host. `apply`
//! starts the hub with the row's configuration (the original schema) and this plugin root as
//! the inspected Cordis root, provides the `inspector` service, and registers the effect that
//! stops the hub when the fiber unloads. The hub collects the root's fibers at start and again
//! after every `Root::fibers_changed`. A startup failure fails this fiber only, as the
//! original rejected its fiber and rolled back.
//!
//! Not here: the WebServer routes (`/api/experimental-inspector/bootstrap`,
//! `/inspector/devtools*`) and `webserver/index-inject`, because these front ends have no
//! WebServer; the hub serves `/inspector/devtools*` itself and answers 503 without a host
//! admission. The packaged desktop answers the Client bootstrap with its native
//! `experimental_inspector_bootstrap` command.
//! `--inspect` (open Chrome) is not ported.
use crate::experimental::inspector::{self, FiberSource, InspectorAdmission, InspectorHost};
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::Context;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == inspector::PACKAGE).then(|| Arc::new(InspectorPlugin) as Arc<dyn Plugin>)
}

struct InspectorPlugin;

struct PluginHost {
    config: Value,
    root: Weak<dyn FiberSource>,
}

impl InspectorHost for PluginHost {
    fn config(&self) -> Value {
        self.config.clone()
    }
    fn devtools_assets_dir(&self) -> Option<PathBuf> {
        // Packaging the mirrored frontend (`lib/devtools`) is not part of this build.
        None
    }
    fn admission(&self) -> Option<Arc<dyn InspectorAdmission>> {
        None
    }
    fn fiber_source(&self) -> Option<Weak<dyn FiberSource>> {
        Some(self.root.clone())
    }
}

impl Plugin for InspectorPlugin {
    fn name(&self) -> &str {
        inspector::PACKAGE
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let root = Arc::downgrade(ctx.root());
        let host = PluginHost { config, root };
        let handle = inspector::start_inspector(&host)?;
        let service = Arc::new(handle.service());
        let owner = Mutex::new(Some(handle));
        // Registered first so it runs last: the service is withdrawn before the hub stops.
        ctx.effect(move || {
            if let Some(handle) = owner.lock().unwrap().take() {
                if let Err(error) = handle.close() {
                    eprintln!("experimental-inspector: disposal failed: {error}");
                }
            }
        })?;
        ctx.provide("inspector", service, None)?;
        Ok(())
    }
}
'''

d = new_file('runtime/src/plugins/experimental_inspector.rs', PLUGIN, '07-plugin-inspector')
patch('runtime/src/plugins/mod.rs', [
('''pub mod agent_loop;
pub mod captured;
pub mod core;''', '''pub mod agent_loop;
pub mod captured;
pub mod core;
pub mod experimental_inspector;'''),
('''    if let Some(plugin) = llm_replay::plugin(name) {
        return Some(plugin);
    }''', '''    if let Some(plugin) = llm_replay::plugin(name) {
        return Some(plugin);
    }
    if let Some(plugin) = experimental_inspector::plugin(name) {
        return Some(plugin);
    }'''),
], '07-plugin-inspector.patch')
open('07-plugin-inspector.patch', 'a').write(d)
