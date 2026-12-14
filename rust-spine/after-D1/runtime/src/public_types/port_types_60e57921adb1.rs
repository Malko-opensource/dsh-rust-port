#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_PluginOptions = super::ReadonlyDictionary<crate::public_types::port_types_60e57921adb1::T_PluginOptionValue>;

#[derive(Clone)] pub enum U_PluginOptionValue_0 { V0(crate::wire::WireText), V1(f64), V2(bool), V3(super::ReadonlyArray<crate::wire::WireText>) }

pub enum R_U_PluginOptionValue_0 { V0(crate::wire::WireText), V1(f64), V2(bool), V3(super::FrozenArray<crate::wire::WireText>) }

pub type T_PluginOptionValue = crate::public_types::port_types_60e57921adb1::U_PluginOptionValue_0;

#[derive(Clone)] pub enum U_SerializedElement_0 { V0(crate::wire::WireText), V1(f64), V2(bool) }

pub enum R_U_SerializedElement_0 { V0(crate::wire::WireText), V1(f64), V2(bool) }

struct D_SerializedElement {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861,
    f_props: super::ReadonlyDictionary<crate::public_types::port_types_60e57921adb1::U_SerializedElement_0>,
    f_children: super::ReadonlyArray<crate::public_types::port_types_60e57921adb1::T_SerializedNode>,
    f_actionId: super::MaybeMissing<crate::wire::WireText>,
}
#[derive(Clone)] pub struct T_SerializedElement(std::rc::Rc<std::cell::RefCell<D_SerializedElement>>);
impl T_SerializedElement {
    pub fn new(f_type: crate::public_types::S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861, f_props: super::ReadonlyDictionary<crate::public_types::port_types_60e57921adb1::U_SerializedElement_0>, f_children: super::ReadonlyArray<crate::public_types::port_types_60e57921adb1::T_SerializedNode>, f_actionId: super::MaybeMissing<crate::wire::WireText>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SerializedElement{identity: std::rc::Rc::new(()), f_type, f_props, f_children, f_actionId})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861{self.0.borrow().f_type.clone()}
    pub fn f_props(&self)->super::ReadonlyDictionary<crate::public_types::port_types_60e57921adb1::U_SerializedElement_0>{self.0.borrow().f_props.clone()}
    pub fn f_children(&self)->super::ReadonlyArray<crate::public_types::port_types_60e57921adb1::T_SerializedNode>{self.0.borrow().f_children.clone()}
    pub fn f_actionId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_actionId.clone()}
}

#[derive(Clone)] pub enum U_SerializedNode_0 { V0(crate::public_types::port_types_60e57921adb1::T_SerializedElement), V1(crate::wire::WireText) }

pub type T_SerializedNode = crate::public_types::port_types_60e57921adb1::U_SerializedNode_0;

struct D_SurfaceSnapshot {
    identity: std::rc::Rc<()>,
    f_generation: f64,
    f_tree: super::Nullable<super::ReadonlyArray<crate::public_types::port_types_60e57921adb1::T_SerializedNode>>,
}
#[derive(Clone)] pub struct T_SurfaceSnapshot(std::rc::Rc<std::cell::RefCell<D_SurfaceSnapshot>>);
impl T_SurfaceSnapshot {
    pub fn new(f_generation: f64, f_tree: super::Nullable<super::ReadonlyArray<crate::public_types::port_types_60e57921adb1::T_SerializedNode>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SurfaceSnapshot{identity: std::rc::Rc::new(()), f_generation, f_tree})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_generation(&self)->f64{self.0.borrow().f_generation.clone()}
    pub fn f_tree(&self)->super::Nullable<super::ReadonlyArray<crate::public_types::port_types_60e57921adb1::T_SerializedNode>>{self.0.borrow().f_tree.clone()}
}

struct B_N_UiRenderInput_0 {
    identity: std::rc::Rc<()>,
    f_columns: f64,
    f_rows: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct N_UiRenderInput_0(std::rc::Rc<std::cell::RefCell<B_N_UiRenderInput_0>>);
impl N_UiRenderInput_0 {
    pub fn new(f_columns: f64, f_rows: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_UiRenderInput_0{identity: std::rc::Rc::new(()), f_columns, f_rows})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_columns(&self)->f64{self.0.borrow().f_columns.clone()}
    pub fn f_rows(&self)->super::MaybeMissing<f64>{self.0.borrow().f_rows.clone()}
}
pub struct Z_N_UiRenderInput_0 {
    f_columns: f64,
    f_rows: super::MaybeMissing<f64>,
}
impl Z_N_UiRenderInput_0 {
    pub fn new(f_columns: f64, f_rows: super::MaybeMissing<f64>)->Self{Self{f_columns, f_rows}}
    pub fn f_columns(&self)->&f64{&self.f_columns}
    pub fn f_rows(&self)->&super::MaybeMissing<f64>{&self.f_rows}
}

struct D_UiRenderInput {
    identity: std::rc::Rc<()>,
    f_component: crate::public_types::S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0,
    f_surface: crate::wire::WireText,
    f_requestId: super::MaybeMissing<crate::wire::WireText>,
    f_props: super::ReadonlyDictionary<super::Unknown>,
    f_viewport: crate::public_types::port_types_60e57921adb1::N_UiRenderInput_0,
}
#[derive(Clone)] pub struct T_UiRenderInput(std::rc::Rc<std::cell::RefCell<D_UiRenderInput>>);
impl T_UiRenderInput {
    pub fn new(f_component: crate::public_types::S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0, f_surface: crate::wire::WireText, f_requestId: super::MaybeMissing<crate::wire::WireText>, f_props: super::ReadonlyDictionary<super::Unknown>, f_viewport: crate::public_types::port_types_60e57921adb1::N_UiRenderInput_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_UiRenderInput{identity: std::rc::Rc::new(()), f_component, f_surface, f_requestId, f_props, f_viewport})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_component(&self)->crate::public_types::S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0{self.0.borrow().f_component.clone()}
    pub fn set_f_component(&self,value:crate::public_types::S_4e286c0bd9e208be39219b3cf3f1639a3409df79fcafc4f9c1554543350b2dd0){self.0.borrow_mut().f_component=value;}
    pub fn f_surface(&self)->crate::wire::WireText{self.0.borrow().f_surface.clone()}
    pub fn set_f_surface(&self,value:crate::wire::WireText){self.0.borrow_mut().f_surface=value;}
    pub fn f_requestId(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_requestId.clone()}
    pub fn set_f_requestId(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_requestId=value;}
    pub fn f_props(&self)->super::ReadonlyDictionary<super::Unknown>{self.0.borrow().f_props.clone()}
    pub fn set_f_props(&self,value:super::ReadonlyDictionary<super::Unknown>){self.0.borrow_mut().f_props=value;}
    pub fn f_viewport(&self)->crate::public_types::port_types_60e57921adb1::N_UiRenderInput_0{self.0.borrow().f_viewport.clone()}
    pub fn set_f_viewport(&self,value:crate::public_types::port_types_60e57921adb1::N_UiRenderInput_0){self.0.borrow_mut().f_viewport=value;}
}

struct D_ToolSpec {
    identity: std::rc::Rc<()>,
    f_name: crate::wire::WireText,
    f_description: crate::wire::WireText,
    f_inputSchema: super::MaybeMissing<super::Dictionary<super::Unknown>>,
}
#[derive(Clone)] pub struct T_ToolSpec(std::rc::Rc<std::cell::RefCell<D_ToolSpec>>);
impl T_ToolSpec {
    pub fn new(f_name: crate::wire::WireText, f_description: crate::wire::WireText, f_inputSchema: super::MaybeMissing<super::Dictionary<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolSpec{identity: std::rc::Rc::new(()), f_name, f_description, f_inputSchema})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_description(&self)->crate::wire::WireText{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:crate::wire::WireText){self.0.borrow_mut().f_description=value;}
    pub fn f_inputSchema(&self)->super::MaybeMissing<super::Dictionary<super::Unknown>>{self.0.borrow().f_inputSchema.clone()}
    pub fn set_f_inputSchema(&self,value:super::MaybeMissing<super::Dictionary<super::Unknown>>){self.0.borrow_mut().f_inputSchema=value;}
}

struct D_SessionMessage {
    identity: std::rc::Rc<()>,
    f_role: crate::public_types::S_30e744ee0f3879d4038b3c2c1e4c9306b2fe31bd725fe6b1582cc93dcf6233fe,
    f_text: crate::wire::WireText,
    f_toolUses: super::NativeArray<crate::public_types::port_types_60e57921adb1::T_ToolUseSummary>,
}
#[derive(Clone)] pub struct T_SessionMessage(std::rc::Rc<std::cell::RefCell<D_SessionMessage>>);
impl T_SessionMessage {
    pub fn new(f_role: crate::public_types::S_30e744ee0f3879d4038b3c2c1e4c9306b2fe31bd725fe6b1582cc93dcf6233fe, f_text: crate::wire::WireText, f_toolUses: super::NativeArray<crate::public_types::port_types_60e57921adb1::T_ToolUseSummary>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionMessage{identity: std::rc::Rc::new(()), f_role, f_text, f_toolUses})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_role(&self)->crate::public_types::S_30e744ee0f3879d4038b3c2c1e4c9306b2fe31bd725fe6b1582cc93dcf6233fe{self.0.borrow().f_role.clone()}
    pub fn set_f_role(&self,value:crate::public_types::S_30e744ee0f3879d4038b3c2c1e4c9306b2fe31bd725fe6b1582cc93dcf6233fe){self.0.borrow_mut().f_role=value;}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
    pub fn f_toolUses(&self)->super::NativeArray<crate::public_types::port_types_60e57921adb1::T_ToolUseSummary>{self.0.borrow().f_toolUses.clone()}
    pub fn set_f_toolUses(&self,value:super::NativeArray<crate::public_types::port_types_60e57921adb1::T_ToolUseSummary>){self.0.borrow_mut().f_toolUses=value;}
}

struct D_ToolUseSummary {
    identity: std::rc::Rc<()>,
    f_tool_use_id: crate::wire::WireText,
    f_tool: crate::wire::WireText,
    f_input: super::Dictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_ToolUseSummary(std::rc::Rc<std::cell::RefCell<D_ToolUseSummary>>);
impl T_ToolUseSummary {
    pub fn new(f_tool_use_id: crate::wire::WireText, f_tool: crate::wire::WireText, f_input: super::Dictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolUseSummary{identity: std::rc::Rc::new(()), f_tool_use_id, f_tool, f_input})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_tool_use_id(&self)->crate::wire::WireText{self.0.borrow().f_tool_use_id.clone()}
    pub fn set_f_tool_use_id(&self,value:crate::wire::WireText){self.0.borrow_mut().f_tool_use_id=value;}
    pub fn f_tool(&self)->crate::wire::WireText{self.0.borrow().f_tool.clone()}
    pub fn set_f_tool(&self,value:crate::wire::WireText){self.0.borrow_mut().f_tool=value;}
    pub fn f_input(&self)->super::Dictionary<super::Unknown>{self.0.borrow().f_input.clone()}
    pub fn set_f_input(&self,value:super::Dictionary<super::Unknown>){self.0.borrow_mut().f_input=value;}
}

struct B_N_SessionUsage_0 {
    identity: std::rc::Rc<()>,
    f_tokens: super::MaybeMissing<f64>,
    f_window: f64,
    f_percent: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct N_SessionUsage_0(std::rc::Rc<std::cell::RefCell<B_N_SessionUsage_0>>);
impl N_SessionUsage_0 {
    pub fn new(f_tokens: super::MaybeMissing<f64>, f_window: f64, f_percent: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_SessionUsage_0{identity: std::rc::Rc::new(()), f_tokens, f_window, f_percent})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_tokens(&self)->super::MaybeMissing<f64>{self.0.borrow().f_tokens.clone()}
    pub fn set_f_tokens(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_tokens=value;}
    pub fn f_window(&self)->f64{self.0.borrow().f_window.clone()}
    pub fn set_f_window(&self,value:f64){self.0.borrow_mut().f_window=value;}
    pub fn f_percent(&self)->super::MaybeMissing<f64>{self.0.borrow().f_percent.clone()}
    pub fn set_f_percent(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_percent=value;}
}
pub struct Z_N_SessionUsage_0 {
    f_tokens: super::MaybeMissing<f64>,
    f_window: f64,
    f_percent: super::MaybeMissing<f64>,
}
impl Z_N_SessionUsage_0 {
    pub fn new(f_tokens: super::MaybeMissing<f64>, f_window: f64, f_percent: super::MaybeMissing<f64>)->Self{Self{f_tokens, f_window, f_percent}}
    pub fn f_tokens(&self)->&super::MaybeMissing<f64>{&self.f_tokens}
    pub fn f_window(&self)->&f64{&self.f_window}
    pub fn f_percent(&self)->&super::MaybeMissing<f64>{&self.f_percent}
}

struct D_SessionUsage {
    identity: std::rc::Rc<()>,
    f_startedAt: f64,
    f_context: crate::public_types::port_types_60e57921adb1::N_SessionUsage_0,
    f_rateLimits: super::NativeArray<std::convert::Infallible>,
}
#[derive(Clone)] pub struct T_SessionUsage(std::rc::Rc<std::cell::RefCell<D_SessionUsage>>);
impl T_SessionUsage {
    pub fn new(f_startedAt: f64, f_context: crate::public_types::port_types_60e57921adb1::N_SessionUsage_0, f_rateLimits: super::NativeArray<std::convert::Infallible>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_SessionUsage{identity: std::rc::Rc::new(()), f_startedAt, f_context, f_rateLimits})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_startedAt(&self)->f64{self.0.borrow().f_startedAt.clone()}
    pub fn set_f_startedAt(&self,value:f64){self.0.borrow_mut().f_startedAt=value;}
    pub fn f_context(&self)->crate::public_types::port_types_60e57921adb1::N_SessionUsage_0{self.0.borrow().f_context.clone()}
    pub fn set_f_context(&self,value:crate::public_types::port_types_60e57921adb1::N_SessionUsage_0){self.0.borrow_mut().f_context=value;}
    pub fn f_rateLimits(&self)->super::NativeArray<std::convert::Infallible>{self.0.borrow().f_rateLimits.clone()}
    pub fn set_f_rateLimits(&self,value:super::NativeArray<std::convert::Infallible>){self.0.borrow_mut().f_rateLimits=value;}
}

