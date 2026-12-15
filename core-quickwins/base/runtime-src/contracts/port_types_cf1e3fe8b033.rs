#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ReadOnlyReason {
    #[serde(rename = "management-required")] V_management_required,
    #[serde(rename = "unaddressable")] V_unaddressable,
}
impl T_ReadOnlyReason {
    pub const ALL: &'static [Self] = &[Self::V_management_required, Self::V_unaddressable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_management_required => "management-required",
            Self::V_unaddressable => "unaddressable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RestartReason {
    #[serde(rename = "no-hmr")] V_no_hmr,
    #[serde(rename = "package-moved")] V_package_moved,
    #[serde(rename = "host-module")] V_host_module,
    #[serde(rename = "unmanaged-plugin")] V_unmanaged_plugin,
    #[serde(rename = "module-comparison")] V_module_comparison,
}
impl T_RestartReason {
    pub const ALL: &'static [Self] = &[Self::V_no_hmr, Self::V_package_moved, Self::V_host_module, Self::V_unmanaged_plugin, Self::V_module_comparison];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_no_hmr => "no-hmr",
            Self::V_package_moved => "package-moved",
            Self::V_host_module => "host-module",
            Self::V_unmanaged_plugin => "unmanaged-plugin",
            Self::V_module_comparison => "module-comparison",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PluginInstallFailureKind {
    #[serde(rename = "pnpm-missing")] V_pnpm_missing,
    #[serde(rename = "timeout")] V_timeout,
    #[serde(rename = "not-found")] V_not_found,
    #[serde(rename = "no-matching-version")] V_no_matching_version,
    #[serde(rename = "network")] V_network,
    #[serde(rename = "disk-full")] V_disk_full,
    #[serde(rename = "permission")] V_permission,
    #[serde(rename = "build-blocked")] V_build_blocked,
    #[serde(rename = "integrity")] V_integrity,
    #[serde(rename = "unknown")] V_unknown,
}
impl T_PluginInstallFailureKind {
    pub const ALL: &'static [Self] = &[Self::V_pnpm_missing, Self::V_timeout, Self::V_not_found, Self::V_no_matching_version, Self::V_network, Self::V_disk_full, Self::V_permission, Self::V_build_blocked, Self::V_integrity, Self::V_unknown];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pnpm_missing => "pnpm-missing",
            Self::V_timeout => "timeout",
            Self::V_not_found => "not-found",
            Self::V_no_matching_version => "no-matching-version",
            Self::V_network => "network",
            Self::V_disk_full => "disk-full",
            Self::V_permission => "permission",
            Self::V_build_blocked => "build-blocked",
            Self::V_integrity => "integrity",
            Self::V_unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_InstallSpecKind {
    #[serde(rename = "registry")] V_registry,
    #[serde(rename = "path")] V_path,
    #[serde(rename = "git")] V_git,
    #[serde(rename = "tarball")] V_tarball,
}
impl T_InstallSpecKind {
    pub const ALL: &'static [Self] = &[Self::V_registry, Self::V_path, Self::V_git, Self::V_tarball];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_registry => "registry",
            Self::V_path => "path",
            Self::V_git => "git",
            Self::V_tarball => "tarball",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PluginInspectProblem {
    #[serde(rename = "invalid-spec")] V_invalid_spec,
    #[serde(rename = "already-installed")] V_already_installed,
    #[serde(rename = "not-found")] V_not_found,
    #[serde(rename = "not-a-package")] V_not_a_package,
    #[serde(rename = "not-a-bundle")] V_not_a_bundle,
    #[serde(rename = "network")] V_network,
    #[serde(rename = "unknown")] V_unknown,
}
impl T_PluginInspectProblem {
    pub const ALL: &'static [Self] = &[Self::V_invalid_spec, Self::V_already_installed, Self::V_not_found, Self::V_not_a_package, Self::V_not_a_bundle, Self::V_network, Self::V_unknown];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_invalid_spec => "invalid-spec",
            Self::V_already_installed => "already-installed",
            Self::V_not_found => "not-found",
            Self::V_not_a_package => "not-a-package",
            Self::V_not_a_bundle => "not-a-bundle",
            Self::V_network => "network",
            Self::V_unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PluginUpdateStep {
    #[serde(rename = "checking")] V_checking,
    #[serde(rename = "removing")] V_removing,
    #[serde(rename = "installing")] V_installing,
    #[serde(rename = "restoring")] V_restoring,
}
impl T_PluginUpdateStep {
    pub const ALL: &'static [Self] = &[Self::V_checking, Self::V_removing, Self::V_installing, Self::V_restoring];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_checking => "checking",
            Self::V_removing => "removing",
            Self::V_installing => "installing",
            Self::V_restoring => "restoring",
        }
    }
}
