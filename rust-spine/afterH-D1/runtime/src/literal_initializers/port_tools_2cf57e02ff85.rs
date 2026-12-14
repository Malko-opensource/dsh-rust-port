#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_ERROR_STEPS() -> Value {
    const LITERAL: D = D::Object(&[("management-required", D::Text("This entry belongs to plugin management itself and cannot be changed.")),
("unaddressable", D::Text("This entry has no unique profile patch target; tell the user to edit the profile patch file directly.")),
("unknown-plugin", D::Text("Call list_plugins and retry with an exact entryId.")),
("invalid-spec", D::Text("Retry with an npm package name, a git URL, a tarball URL, or an absolute local directory.")),
("already-installed", D::Text("The package is already installed. To reload its files after an in-place change, call set_plugin with enabled true on its entry from list_plugins; to install another version, call remove_bundle first, then install_bundle again.")),
("ambiguous-install", D::Text("The dependency change named no single package; call list_bundles to see what was installed.")),
("not-bundle", D::Text("The package declares no dsh.bundle and cannot be managed as a plugin; install a DSH plugin bundle instead.")),
("not-removable", D::Text("Call list_bundles; only bundles marked removable can be removed.")),
("stop-profile", D::Text("This profile runs without HMR; tell the user to stop DSH and run `dsh plugin --profile <profile> remove <bundle>`.")),
("bundle-in-use", D::Text("Call list_plugins, disable the entries from other layers that still use this bundle, then retry.")),
("stale-approval", D::Text("Call install_bundle again without approvedBuilds to read the current pendingBuilds.")),
("incompatible-version", D::Text("Install a version compatible with the running DSH. A version exemption needs the user's explicit acceptance of crash and data-loss risk.")),
("unsupported-platform", D::Text("This bundle cannot run on the current Host platform; ask the user to use a supported Host.")),
("unexpected-package", D::Text("The source installed another package or version than requested and was rolled back; report this to the user.")),
("operation-error", D::Text("Report the diagnostic to the user; retry only after its cause is addressed."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_FAILURE_STEPS() -> Value {
    const LITERAL: D = D::Object(&[("pnpm-missing", D::Text("pnpm is not available to DSH; tell the user to install pnpm.")),
("timeout", D::Text("Retry, or retry with another registry.")),
("not-found", D::Text("Check the package name and version with the user, then retry.")),
("no-matching-version", D::Text("Retry with a published version.")),
("network", D::Text("Retry later or pass another registry.")),
("disk-full", D::Text("Tell the user to free disk space, then retry.")),
("permission", D::Text("Tell the user DSH cannot write the profile directory; retry after they fix its permissions.")),
("build-blocked", D::Text("Ask the user whether to allow the install scripts of the packages in pendingBuilds; if they approve, retry with approvedBuilds."))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_RESTART_STEPS() -> Value {
    const LITERAL: D = D::Object(&[("no-hmr", D::Text("this profile applies changes only at startup")),
("package-moved", D::Text("an installed package now resolves to another directory, or the change replaces a package the DSH installation provides; remove a package before installing it from another location")),
("host-module", D::Text("the change reaches modules DSH itself loaded")),
("unmanaged-plugin", D::Text("the change reaches a plugin running outside the plugin list")),
("module-comparison", D::Text("DSH could not compare loaded plugins with their files"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("tools"),
D::Text("pluginManager"),
D::Text("sandboxPolicy")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
