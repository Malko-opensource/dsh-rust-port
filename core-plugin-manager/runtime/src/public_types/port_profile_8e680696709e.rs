#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RuntimeResolution {
    identity: std::rc::Rc<()>,
    f_profilesDir: crate::wire::WireText,
    f_profileDir: super::MaybeUndefined<crate::wire::WireText>,
    f_localPackageNames: super::ReadonlyArray<crate::wire::WireText>,
    f_entries: super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_RuntimeResolutionEntry>,
    f_bundlePlugins: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_BundlePlugin>>,
    f_linkedRoots: super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_LinkedRoot>,
}
#[derive(Clone)] pub struct T_RuntimeResolution(std::rc::Rc<std::cell::RefCell<D_RuntimeResolution>>);
impl T_RuntimeResolution {
    pub fn new(f_profilesDir: crate::wire::WireText, f_profileDir: super::MaybeUndefined<crate::wire::WireText>, f_localPackageNames: super::ReadonlyArray<crate::wire::WireText>, f_entries: super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_RuntimeResolutionEntry>, f_bundlePlugins: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_BundlePlugin>>, f_linkedRoots: super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_LinkedRoot>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeResolution{identity: std::rc::Rc::new(()), f_profilesDir, f_profileDir, f_localPackageNames, f_entries, f_bundlePlugins, f_linkedRoots})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_profilesDir(&self)->crate::wire::WireText{self.0.borrow().f_profilesDir.clone()}
    pub fn f_profileDir(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_profileDir.clone()}
    pub fn f_localPackageNames(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_localPackageNames.clone()}
    pub fn f_entries(&self)->super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_RuntimeResolutionEntry>{self.0.borrow().f_entries.clone()}
    pub fn f_bundlePlugins(&self)->super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_BundlePlugin>>{self.0.borrow().f_bundlePlugins.clone()}
    pub fn f_linkedRoots(&self)->super::ReadonlyArray<crate::public_types::port_profile_8e680696709e::T_LinkedRoot>{self.0.borrow().f_linkedRoots.clone()}
}
pub struct F_RuntimeResolution {
    f_profilesDir: crate::wire::WireText,
    f_profileDir: super::MaybeUndefined<crate::wire::WireText>,
    f_localPackageNames: super::FrozenArray<crate::wire::WireText>,
    f_entries: super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_RuntimeResolutionEntry>>,
    f_bundlePlugins: super::MaybeMissing<super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_BundlePlugin>>>,
    f_linkedRoots: super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_LinkedRoot>>,
}
impl F_RuntimeResolution {
    pub fn new(f_profilesDir: crate::wire::WireText, f_profileDir: super::MaybeUndefined<crate::wire::WireText>, f_localPackageNames: super::FrozenArray<crate::wire::WireText>, f_entries: super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_RuntimeResolutionEntry>>, f_bundlePlugins: super::MaybeMissing<super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_BundlePlugin>>>, f_linkedRoots: super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_LinkedRoot>>)->Self{Self{f_profilesDir, f_profileDir, f_localPackageNames, f_entries, f_bundlePlugins, f_linkedRoots}}
    pub fn f_profilesDir(&self)->&crate::wire::WireText{&self.f_profilesDir}
    pub fn f_profileDir(&self)->&super::MaybeUndefined<crate::wire::WireText>{&self.f_profileDir}
    pub fn f_localPackageNames(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_localPackageNames}
    pub fn f_entries(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_RuntimeResolutionEntry>>{&self.f_entries}
    pub fn f_bundlePlugins(&self)->&super::MaybeMissing<super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_BundlePlugin>>>{&self.f_bundlePlugins}
    pub fn f_linkedRoots(&self)->&super::FrozenArray<super::Snapshot<crate::public_types::port_profile_8e680696709e::F_LinkedRoot>>{&self.f_linkedRoots}
}

struct D_RuntimeResolutionEntry {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_packageDir: crate::wire::WireText,
    f_version: super::MaybeUndefined<crate::wire::WireText>,
    f_declarer: crate::wire::WireText,
    f_scope: crate::public_types::S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027,
}
#[derive(Clone)] pub struct T_RuntimeResolutionEntry(std::rc::Rc<std::cell::RefCell<D_RuntimeResolutionEntry>>);
impl T_RuntimeResolutionEntry {
    pub fn new(f_name: crate::wire::WireText, f_packageDir: crate::wire::WireText, f_version: super::MaybeUndefined<crate::wire::WireText>, f_declarer: crate::wire::WireText, f_scope: crate::public_types::S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeResolutionEntry{identity: std::rc::Rc::new(()), f_name, f_packageDir, f_version, f_declarer, f_scope})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_packageDir(&self)->crate::wire::WireText{self.0.borrow().f_packageDir.clone()}
    pub fn f_version(&self)->super::MaybeUndefined<crate::wire::WireText>{self.0.borrow().f_version.clone()}
    pub fn f_declarer(&self)->crate::wire::WireText{self.0.borrow().f_declarer.clone()}
    pub fn f_scope(&self)->crate::public_types::S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027{self.0.borrow().f_scope.clone()}
}
pub struct F_RuntimeResolutionEntry {
    f_name: crate::wire::WireText,
    f_packageDir: crate::wire::WireText,
    f_version: super::MaybeUndefined<crate::wire::WireText>,
    f_declarer: crate::wire::WireText,
    f_scope: crate::public_types::S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027,
}
impl F_RuntimeResolutionEntry {
    pub fn new(f_name: crate::wire::WireText, f_packageDir: crate::wire::WireText, f_version: super::MaybeUndefined<crate::wire::WireText>, f_declarer: crate::wire::WireText, f_scope: crate::public_types::S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027)->Self{Self{f_name, f_packageDir, f_version, f_declarer, f_scope}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_packageDir(&self)->&crate::wire::WireText{&self.f_packageDir}
    pub fn f_version(&self)->&super::MaybeUndefined<crate::wire::WireText>{&self.f_version}
    pub fn f_declarer(&self)->&crate::wire::WireText{&self.f_declarer}
    pub fn f_scope(&self)->&crate::public_types::S_f7a955ac9466f2058257d8165a35b892307068d9ec8cf5bd73a2ca7100b5e027{&self.f_scope}
}

struct D_BundlePlugin {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_bundleDir: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_BundlePlugin(std::rc::Rc<std::cell::RefCell<D_BundlePlugin>>);
impl T_BundlePlugin {
    pub fn new(f_name: crate::wire::WireText, f_bundleDir: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_BundlePlugin{identity: std::rc::Rc::new(()), f_name, f_bundleDir})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_bundleDir(&self)->crate::wire::WireText{self.0.borrow().f_bundleDir.clone()}
}
pub struct F_BundlePlugin {
    f_name: crate::wire::WireText,
    f_bundleDir: crate::wire::WireText,
}
impl F_BundlePlugin {
    pub fn new(f_name: crate::wire::WireText, f_bundleDir: crate::wire::WireText)->Self{Self{f_name, f_bundleDir}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_bundleDir(&self)->&crate::wire::WireText{&self.f_bundleDir}
}

struct D_LinkedRoot {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_realPath: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_LinkedRoot(std::rc::Rc<std::cell::RefCell<D_LinkedRoot>>);
impl T_LinkedRoot {
    pub fn new(f_name: crate::wire::WireText, f_realPath: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_LinkedRoot{identity: std::rc::Rc::new(()), f_name, f_realPath})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_realPath(&self)->crate::wire::WireText{self.0.borrow().f_realPath.clone()}
}
pub struct F_LinkedRoot {
    f_name: crate::wire::WireText,
    f_realPath: crate::wire::WireText,
}
impl F_LinkedRoot {
    pub fn new(f_name: crate::wire::WireText, f_realPath: crate::wire::WireText)->Self{Self{f_name, f_realPath}}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_realPath(&self)->&crate::wire::WireText{&self.f_realPath}
}

