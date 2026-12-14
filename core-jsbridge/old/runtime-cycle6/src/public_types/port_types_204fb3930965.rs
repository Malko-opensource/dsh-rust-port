#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_MarketRepository {
    identity: std::rc::Rc<()>,
    f_url: crate::wire::WireText,
    f_directory: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_MarketRepository(std::rc::Rc<std::cell::RefCell<D_MarketRepository>>);
impl T_MarketRepository {
    pub fn new(f_url: crate::wire::WireText, f_directory: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketRepository{identity: std::rc::Rc::new(()), f_url, f_directory})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn f_directory(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_directory.clone()}
}
pub struct F_MarketRepository {
    f_url: crate::wire::WireText,
    f_directory: super::MaybeMissing<crate::wire::WireText>,
}
impl F_MarketRepository {
    pub fn new(f_url: crate::wire::WireText, f_directory: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_url, f_directory}}
    pub fn f_url(&self)->&crate::wire::WireText{&self.f_url}
    pub fn f_directory(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_directory}
}

struct D_MarketIndex {
    identity: std::rc::Rc<()>,
    f_format: super::LiteralNumber<0x3ff0000000000000>,
    f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_metadata: crate::public_types::port_types_204fb3930965::T_MarketIndexMetadata,
    f_plugins: super::ReadonlyArray<crate::public_types::port_types_204fb3930965::T_MarketPlugin>,
}
#[derive(Clone)] pub struct T_MarketIndex(std::rc::Rc<std::cell::RefCell<D_MarketIndex>>);
impl T_MarketIndex {
    pub fn new(f_format: super::LiteralNumber<0x3ff0000000000000>, f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_metadata: crate::public_types::port_types_204fb3930965::T_MarketIndexMetadata, f_plugins: super::ReadonlyArray<crate::public_types::port_types_204fb3930965::T_MarketPlugin>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketIndex{identity: std::rc::Rc::new(()), f_format, f_title, f_description, f_metadata, f_plugins})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_format(&self)->super::LiteralNumber<0x3ff0000000000000>{self.0.borrow().f_format.clone()}
    pub fn f_title(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_description.clone()}
    pub fn f_metadata(&self)->crate::public_types::port_types_204fb3930965::T_MarketIndexMetadata{self.0.borrow().f_metadata.clone()}
    pub fn f_plugins(&self)->super::ReadonlyArray<crate::public_types::port_types_204fb3930965::T_MarketPlugin>{self.0.borrow().f_plugins.clone()}
}

struct D_MarketIndexMetadata {
    identity: std::rc::Rc<()>,
    f_categories: super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketDeclaration>,
    f_labels: super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketDeclaration>,
    f_sortKeys: super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketSortKeyDeclaration>,
}
#[derive(Clone)] pub struct T_MarketIndexMetadata(std::rc::Rc<std::cell::RefCell<D_MarketIndexMetadata>>);
impl T_MarketIndexMetadata {
    pub fn new(f_categories: super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketDeclaration>, f_labels: super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketDeclaration>, f_sortKeys: super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketSortKeyDeclaration>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketIndexMetadata{identity: std::rc::Rc::new(()), f_categories, f_labels, f_sortKeys})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_categories(&self)->super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketDeclaration>{self.0.borrow().f_categories.clone()}
    pub fn f_labels(&self)->super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketDeclaration>{self.0.borrow().f_labels.clone()}
    pub fn f_sortKeys(&self)->super::ReadonlyDictionary<crate::public_types::port_types_204fb3930965::T_MarketSortKeyDeclaration>{self.0.borrow().f_sortKeys.clone()}
}

struct D_MarketDeclaration {
    identity: std::rc::Rc<()>,
    f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
}
#[derive(Clone)] pub struct T_MarketDeclaration(std::rc::Rc<std::cell::RefCell<D_MarketDeclaration>>);
impl T_MarketDeclaration {
    pub fn new(f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketDeclaration{identity: std::rc::Rc::new(()), f_title})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_title.clone()}
}

struct D_MarketSortKeyDeclaration {
    identity: std::rc::Rc<()>,
    f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_order: crate::public_types::S_21fe9e67644c47e5b4ada921072592c8c39db9b498ceb8ee0f4f3e94a3353a0e,
}
#[derive(Clone)] pub struct T_MarketSortKeyDeclaration(std::rc::Rc<std::cell::RefCell<D_MarketSortKeyDeclaration>>);
impl T_MarketSortKeyDeclaration {
    pub fn new(f_title: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_order: crate::public_types::S_21fe9e67644c47e5b4ada921072592c8c39db9b498ceb8ee0f4f3e94a3353a0e)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketSortKeyDeclaration{identity: std::rc::Rc::new(()), f_title, f_order})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_title(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_title.clone()}
    pub fn f_order(&self)->crate::public_types::S_21fe9e67644c47e5b4ada921072592c8c39db9b498ceb8ee0f4f3e94a3353a0e{self.0.borrow().f_order.clone()}
}

struct D_MarketPlugin {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_title: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>,
    f_icon: super::MaybeMissing<crate::wire::WireText>,
    f_author: super::MaybeMissing<crate::wire::WireText>,
    f_homepage: super::MaybeMissing<crate::wire::WireText>,
    f_repository: super::MaybeMissing<crate::public_types::port_types_204fb3930965::T_MarketRepository>,
    f_metadata: crate::public_types::port_types_204fb3930965::T_MarketPluginMetadata,
    f_versions: super::ReadonlyArray<crate::public_types::port_types_204fb3930965::T_MarketVersion>,
}
#[derive(Clone)] pub struct T_MarketPlugin(std::rc::Rc<std::cell::RefCell<D_MarketPlugin>>);
impl T_MarketPlugin {
    pub fn new(f_name: crate::wire::WireText, f_title: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_description: super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>, f_icon: super::MaybeMissing<crate::wire::WireText>, f_author: super::MaybeMissing<crate::wire::WireText>, f_homepage: super::MaybeMissing<crate::wire::WireText>, f_repository: super::MaybeMissing<crate::public_types::port_types_204fb3930965::T_MarketRepository>, f_metadata: crate::public_types::port_types_204fb3930965::T_MarketPluginMetadata, f_versions: super::ReadonlyArray<crate::public_types::port_types_204fb3930965::T_MarketVersion>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketPlugin{identity: std::rc::Rc::new(()), f_name, f_title, f_description, f_icon, f_author, f_homepage, f_repository, f_metadata, f_versions})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn f_title(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_title.clone()}
    pub fn f_description(&self)->super::MaybeMissing<crate::public_types::port_types_7f323fe93dec::T_LocalizedText>{self.0.borrow().f_description.clone()}
    pub fn f_icon(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_icon.clone()}
    pub fn f_author(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_author.clone()}
    pub fn f_homepage(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_homepage.clone()}
    pub fn f_repository(&self)->super::MaybeMissing<crate::public_types::port_types_204fb3930965::T_MarketRepository>{self.0.borrow().f_repository.clone()}
    pub fn f_metadata(&self)->crate::public_types::port_types_204fb3930965::T_MarketPluginMetadata{self.0.borrow().f_metadata.clone()}
    pub fn f_versions(&self)->super::ReadonlyArray<crate::public_types::port_types_204fb3930965::T_MarketVersion>{self.0.borrow().f_versions.clone()}
}

struct D_MarketPluginMetadata {
    identity: std::rc::Rc<()>,
    f_category: super::MaybeMissing<crate::wire::WireText>,
    f_keywords: super::ReadonlyArray<crate::wire::WireText>,
    f_labels: super::ReadonlyArray<crate::wire::WireText>,
    f_sortKeys: super::ReadonlyDictionary<f64>,
}
#[derive(Clone)] pub struct T_MarketPluginMetadata(std::rc::Rc<std::cell::RefCell<D_MarketPluginMetadata>>);
impl T_MarketPluginMetadata {
    pub fn new(f_category: super::MaybeMissing<crate::wire::WireText>, f_keywords: super::ReadonlyArray<crate::wire::WireText>, f_labels: super::ReadonlyArray<crate::wire::WireText>, f_sortKeys: super::ReadonlyDictionary<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketPluginMetadata{identity: std::rc::Rc::new(()), f_category, f_keywords, f_labels, f_sortKeys})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_category(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_category.clone()}
    pub fn f_keywords(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_keywords.clone()}
    pub fn f_labels(&self)->super::ReadonlyArray<crate::wire::WireText>{self.0.borrow().f_labels.clone()}
    pub fn f_sortKeys(&self)->super::ReadonlyDictionary<f64>{self.0.borrow().f_sortKeys.clone()}
}

struct D_MarketVersion {
    identity: std::rc::Rc<()>,
    f_version: crate::wire::WireText,
    f_publishTimestamp: f64,
    f_source: crate::public_types::port_types_204fb3930965::T_MarketSource,
    f_engines: crate::public_types::port_types_204fb3930965::T_MarketEngines,
}
#[derive(Clone)] pub struct T_MarketVersion(std::rc::Rc<std::cell::RefCell<D_MarketVersion>>);
impl T_MarketVersion {
    pub fn new(f_version: crate::wire::WireText, f_publishTimestamp: f64, f_source: crate::public_types::port_types_204fb3930965::T_MarketSource, f_engines: crate::public_types::port_types_204fb3930965::T_MarketEngines)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketVersion{identity: std::rc::Rc::new(()), f_version, f_publishTimestamp, f_source, f_engines})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_version(&self)->crate::wire::WireText{self.0.borrow().f_version.clone()}
    pub fn f_publishTimestamp(&self)->f64{self.0.borrow().f_publishTimestamp.clone()}
    pub fn f_source(&self)->crate::public_types::port_types_204fb3930965::T_MarketSource{self.0.borrow().f_source.clone()}
    pub fn f_engines(&self)->crate::public_types::port_types_204fb3930965::T_MarketEngines{self.0.borrow().f_engines.clone()}
}
pub struct F_MarketVersion {
    f_version: crate::wire::WireText,
    f_publishTimestamp: f64,
    f_source: crate::public_types::port_types_204fb3930965::R_U_MarketSource_0,
    f_engines: super::Snapshot<crate::public_types::port_types_204fb3930965::F_MarketEngines>,
}
impl F_MarketVersion {
    pub fn new(f_version: crate::wire::WireText, f_publishTimestamp: f64, f_source: crate::public_types::port_types_204fb3930965::R_U_MarketSource_0, f_engines: super::Snapshot<crate::public_types::port_types_204fb3930965::F_MarketEngines>)->Self{Self{f_version, f_publishTimestamp, f_source, f_engines}}
    pub fn f_version(&self)->&crate::wire::WireText{&self.f_version}
    pub fn f_publishTimestamp(&self)->&f64{&self.f_publishTimestamp}
    pub fn f_source(&self)->&crate::public_types::port_types_204fb3930965::R_U_MarketSource_0{&self.f_source}
    pub fn f_engines(&self)->&super::Snapshot<crate::public_types::port_types_204fb3930965::F_MarketEngines>{&self.f_engines}
}

struct B_N_MarketSource_1 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58,
    f_registry: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_MarketSource_1(std::rc::Rc<std::cell::RefCell<B_N_MarketSource_1>>);
impl N_MarketSource_1 {
    pub fn new(f_type: crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58, f_registry: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_MarketSource_1{identity: std::rc::Rc::new(()), f_type, f_registry})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58{self.0.borrow().f_type.clone()}
    pub fn f_registry(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_registry.clone()}
}
pub struct Z_N_MarketSource_1 {
    f_type: crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58,
    f_registry: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_MarketSource_1 {
    pub fn new(f_type: crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58, f_registry: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_type, f_registry}}
    pub fn f_type(&self)->&crate::public_types::S_eb7aa3a98be56e31d18ef2402fc3db511971f8ca5bf8bab2b80ad81af8ca2b58{&self.f_type}
    pub fn f_registry(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_registry}
}

struct B_N_MarketSource_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428,
    f_url: crate::wire::WireText,
    f_commit: crate::wire::WireText,
    f_path: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct N_MarketSource_2(std::rc::Rc<std::cell::RefCell<B_N_MarketSource_2>>);
impl N_MarketSource_2 {
    pub fn new(f_type: crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428, f_url: crate::wire::WireText, f_commit: crate::wire::WireText, f_path: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_MarketSource_2{identity: std::rc::Rc::new(()), f_type, f_url, f_commit, f_path})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428{self.0.borrow().f_type.clone()}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn f_commit(&self)->crate::wire::WireText{self.0.borrow().f_commit.clone()}
    pub fn f_path(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_path.clone()}
}
pub struct Z_N_MarketSource_2 {
    f_type: crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428,
    f_url: crate::wire::WireText,
    f_commit: crate::wire::WireText,
    f_path: super::MaybeMissing<crate::wire::WireText>,
}
impl Z_N_MarketSource_2 {
    pub fn new(f_type: crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428, f_url: crate::wire::WireText, f_commit: crate::wire::WireText, f_path: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_type, f_url, f_commit, f_path}}
    pub fn f_type(&self)->&crate::public_types::S_8edd9f9a2f1953f1f0c9a70cdc501b339f79401f0e94f893f41e0146ae997428{&self.f_type}
    pub fn f_url(&self)->&crate::wire::WireText{&self.f_url}
    pub fn f_commit(&self)->&crate::wire::WireText{&self.f_commit}
    pub fn f_path(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_path}
}

#[derive(Clone)] pub enum U_MarketSource_0 { V0(crate::public_types::port_types_204fb3930965::N_MarketSource_1), V1(crate::public_types::port_types_204fb3930965::N_MarketSource_2) }

pub enum R_U_MarketSource_0 { V0(super::Snapshot<crate::public_types::port_types_204fb3930965::Z_N_MarketSource_1>), V1(super::Snapshot<crate::public_types::port_types_204fb3930965::Z_N_MarketSource_2>) }

pub type T_MarketSource = crate::public_types::port_types_204fb3930965::U_MarketSource_0;

struct D_MarketEngines {
    identity: std::rc::Rc<()>,
    f_dsh: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_MarketEngines(std::rc::Rc<std::cell::RefCell<D_MarketEngines>>);
impl T_MarketEngines {
    pub fn new(f_dsh: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketEngines{identity: std::rc::Rc::new(()), f_dsh})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_dsh(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_dsh.clone()}
}
pub struct F_MarketEngines {
    f_dsh: super::MaybeMissing<crate::wire::WireText>,
}
impl F_MarketEngines {
    pub fn new(f_dsh: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_dsh}}
    pub fn f_dsh(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_dsh}
}

struct D_MarketInstallTarget {
    identity: std::rc::Rc<()>,
    f_spec: crate::wire::WireText,
    f_registry: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_MarketInstallTarget(std::rc::Rc<std::cell::RefCell<D_MarketInstallTarget>>);
impl T_MarketInstallTarget {
    pub fn new(f_spec: crate::wire::WireText, f_registry: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MarketInstallTarget{identity: std::rc::Rc::new(()), f_spec, f_registry})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_spec(&self)->crate::wire::WireText{self.0.borrow().f_spec.clone()}
    pub fn f_registry(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_registry.clone()}
}
pub struct F_MarketInstallTarget {
    f_spec: crate::wire::WireText,
    f_registry: super::MaybeMissing<crate::wire::WireText>,
}
impl F_MarketInstallTarget {
    pub fn new(f_spec: crate::wire::WireText, f_registry: super::MaybeMissing<crate::wire::WireText>)->Self{Self{f_spec, f_registry}}
    pub fn f_spec(&self)->&crate::wire::WireText{&self.f_spec}
    pub fn f_registry(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_registry}
}

