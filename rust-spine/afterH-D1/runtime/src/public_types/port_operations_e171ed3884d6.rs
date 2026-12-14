#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RuntimeCompletion<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_result: crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>,
    f_exceptionDetails: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>>,
}
#[derive(Clone)] pub struct T_RuntimeCompletion<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeCompletion<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeCompletion<P_0> {
    pub fn new(f_result: crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>, f_exceptionDetails: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeCompletion{identity: std::rc::Rc::new(()), f_result, f_exceptionDetails})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_result(&self)->crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>{self.0.borrow().f_result.clone()}
    pub fn f_exceptionDetails(&self)->super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>>{self.0.borrow().f_exceptionDetails.clone()}
}

pub type G_c326947c4103490c993e4b503cf644df2ea40f277939f6a38c0515a073a317ae = crate::public_types::port_operations_e171ed3884d6::T_RuntimeCompletion<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

struct B_N_RuntimeExecutionContext_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d,
    f_id: f64,
}
#[derive(Clone)] pub struct N_RuntimeExecutionContext_1(std::rc::Rc<std::cell::RefCell<B_N_RuntimeExecutionContext_1>>);
impl N_RuntimeExecutionContext_1 {
    pub fn new(f_kind: crate::public_types::S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d, f_id: f64)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeExecutionContext_1{identity: std::rc::Rc::new(()), f_kind, f_id})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d{self.0.borrow().f_kind.clone()}
    pub fn f_id(&self)->f64{self.0.borrow().f_id.clone()}
}
pub struct Z_N_RuntimeExecutionContext_1 {
    f_kind: crate::public_types::S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d,
    f_id: f64,
}
impl Z_N_RuntimeExecutionContext_1 {
    pub fn new(f_kind: crate::public_types::S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d, f_id: f64)->Self{Self{f_kind, f_id}}
    pub fn f_kind(&self)->&crate::public_types::S_dd9b736eba005beb71603313599789be6795ccf411519d49c83e913f7a30951d{&self.f_kind}
    pub fn f_id(&self)->&f64{&self.f_id}
}

struct B_N_RuntimeExecutionContext_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e,
    f_id: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_RuntimeExecutionContext_2(std::rc::Rc<std::cell::RefCell<B_N_RuntimeExecutionContext_2>>);
impl N_RuntimeExecutionContext_2 {
    pub fn new(f_kind: crate::public_types::S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e, f_id: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeExecutionContext_2{identity: std::rc::Rc::new(()), f_kind, f_id})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e{self.0.borrow().f_kind.clone()}
    pub fn f_id(&self)->crate::wire::WireText{self.0.borrow().f_id.clone()}
}
pub struct Z_N_RuntimeExecutionContext_2 {
    f_kind: crate::public_types::S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e,
    f_id: crate::wire::WireText,
}
impl Z_N_RuntimeExecutionContext_2 {
    pub fn new(f_kind: crate::public_types::S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e, f_id: crate::wire::WireText)->Self{Self{f_kind, f_id}}
    pub fn f_kind(&self)->&crate::public_types::S_f01907aba60a697bfa0cec7897e516b1ef970316d34d92a3bf995927213fcb9e{&self.f_kind}
    pub fn f_id(&self)->&crate::wire::WireText{&self.f_id}
}

#[derive(Clone)] pub enum U_RuntimeExecutionContext_0 { V0(crate::public_types::port_operations_e171ed3884d6::N_RuntimeExecutionContext_1), V1(crate::public_types::port_operations_e171ed3884d6::N_RuntimeExecutionContext_2) }

pub enum R_U_RuntimeExecutionContext_0 { V0(super::Snapshot<crate::public_types::port_operations_e171ed3884d6::Z_N_RuntimeExecutionContext_1>), V1(super::Snapshot<crate::public_types::port_operations_e171ed3884d6::Z_N_RuntimeExecutionContext_2>) }

pub type T_RuntimeExecutionContext = crate::public_types::port_operations_e171ed3884d6::U_RuntimeExecutionContext_0;

struct D_RuntimeGetPropertiesRequest<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_handle: P_0,
    f_ownProperties: super::MaybeMissing<bool>,
    f_accessorPropertiesOnly: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_nonIndexedPropertiesOnly: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct T_RuntimeGetPropertiesRequest<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeGetPropertiesRequest<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeGetPropertiesRequest<P_0> {
    pub fn new(f_handle: P_0, f_ownProperties: super::MaybeMissing<bool>, f_accessorPropertiesOnly: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_nonIndexedPropertiesOnly: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeGetPropertiesRequest{identity: std::rc::Rc::new(()), f_handle, f_ownProperties, f_accessorPropertiesOnly, f_generatePreview, f_nonIndexedPropertiesOnly})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_handle(&self)->P_0{self.0.borrow().f_handle.clone()}
    pub fn f_ownProperties(&self)->super::MaybeMissing<bool>{self.0.borrow().f_ownProperties.clone()}
    pub fn f_accessorPropertiesOnly(&self)->super::MaybeMissing<bool>{self.0.borrow().f_accessorPropertiesOnly.clone()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.0.borrow().f_generatePreview.clone()}
    pub fn f_nonIndexedPropertiesOnly(&self)->super::MaybeMissing<bool>{self.0.borrow().f_nonIndexedPropertiesOnly.clone()}
}
pub struct F_RuntimeGetPropertiesRequest<P_0: super::StringValue> {
    f_handle: P_0,
    f_ownProperties: super::MaybeMissing<bool>,
    f_accessorPropertiesOnly: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_nonIndexedPropertiesOnly: super::MaybeMissing<bool>,
}
impl<P_0: super::StringValue> F_RuntimeGetPropertiesRequest<P_0> {
    pub fn new(f_handle: P_0, f_ownProperties: super::MaybeMissing<bool>, f_accessorPropertiesOnly: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_nonIndexedPropertiesOnly: super::MaybeMissing<bool>)->Self{Self{f_handle, f_ownProperties, f_accessorPropertiesOnly, f_generatePreview, f_nonIndexedPropertiesOnly}}
    pub fn f_handle(&self)->&P_0{&self.f_handle}
    pub fn f_ownProperties(&self)->&super::MaybeMissing<bool>{&self.f_ownProperties}
    pub fn f_accessorPropertiesOnly(&self)->&super::MaybeMissing<bool>{&self.f_accessorPropertiesOnly}
    pub fn f_generatePreview(&self)->&super::MaybeMissing<bool>{&self.f_generatePreview}
    pub fn f_nonIndexedPropertiesOnly(&self)->&super::MaybeMissing<bool>{&self.f_nonIndexedPropertiesOnly}
}

pub type G_52dfb7da236a6dbab12b0d84c9135de89c81494fbbc05d6b829bdb75855aef21 = crate::public_types::port_operations_e171ed3884d6::T_RuntimeGetPropertiesRequest<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

struct D_RuntimeCallFunctionRequest<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_functionDeclaration: crate::wire::WireText,
    f_context: super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>,
    f_receiver: super::MaybeMissing<P_0>,
    f_arguments: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_operations_e171ed3884d6::T_RuntimeCallArgument<P_0>>>,
    f_objectGroup: super::MaybeMissing<crate::wire::WireText>,
    f_silent: super::MaybeMissing<bool>,
    f_returnByValue: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_userGesture: super::MaybeMissing<bool>,
    f_awaitPromise: super::MaybeMissing<bool>,
    f_throwOnSideEffect: super::MaybeMissing<bool>,
    f_serializationOptions: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>,
}
#[derive(Clone)] pub struct T_RuntimeCallFunctionRequest<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeCallFunctionRequest<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeCallFunctionRequest<P_0> {
    pub fn new(f_functionDeclaration: crate::wire::WireText, f_context: super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>, f_receiver: super::MaybeMissing<P_0>, f_arguments: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_operations_e171ed3884d6::T_RuntimeCallArgument<P_0>>>, f_objectGroup: super::MaybeMissing<crate::wire::WireText>, f_silent: super::MaybeMissing<bool>, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_userGesture: super::MaybeMissing<bool>, f_awaitPromise: super::MaybeMissing<bool>, f_throwOnSideEffect: super::MaybeMissing<bool>, f_serializationOptions: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeCallFunctionRequest{identity: std::rc::Rc::new(()), f_functionDeclaration, f_context, f_receiver, f_arguments, f_objectGroup, f_silent, f_returnByValue, f_generatePreview, f_userGesture, f_awaitPromise, f_throwOnSideEffect, f_serializationOptions})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_functionDeclaration(&self)->crate::wire::WireText{self.0.borrow().f_functionDeclaration.clone()}
    pub fn f_context(&self)->super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>{self.0.borrow().f_context.clone()}
    pub fn f_receiver(&self)->super::MaybeMissing<P_0>{self.0.borrow().f_receiver.clone()}
    pub fn f_arguments(&self)->super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_operations_e171ed3884d6::T_RuntimeCallArgument<P_0>>>{self.0.borrow().f_arguments.clone()}
    pub fn f_objectGroup(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_objectGroup.clone()}
    pub fn f_silent(&self)->super::MaybeMissing<bool>{self.0.borrow().f_silent.clone()}
    pub fn f_returnByValue(&self)->super::MaybeMissing<bool>{self.0.borrow().f_returnByValue.clone()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.0.borrow().f_generatePreview.clone()}
    pub fn f_userGesture(&self)->super::MaybeMissing<bool>{self.0.borrow().f_userGesture.clone()}
    pub fn f_awaitPromise(&self)->super::MaybeMissing<bool>{self.0.borrow().f_awaitPromise.clone()}
    pub fn f_throwOnSideEffect(&self)->super::MaybeMissing<bool>{self.0.borrow().f_throwOnSideEffect.clone()}
    pub fn f_serializationOptions(&self)->super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>{self.0.borrow().f_serializationOptions.clone()}
}

struct B_N_RuntimeCallArgument_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_7f9c352fcf30fb536f10b56edf3e276c33b828a000d9fcd4bc9ec58d6fa11586,
    f_value: crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue,
}
#[derive(Clone)] pub struct N_RuntimeCallArgument_1(std::rc::Rc<std::cell::RefCell<B_N_RuntimeCallArgument_1>>);
impl N_RuntimeCallArgument_1 {
    pub fn new(f_kind: crate::public_types::S_7f9c352fcf30fb536f10b56edf3e276c33b828a000d9fcd4bc9ec58d6fa11586, f_value: crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeCallArgument_1{identity: std::rc::Rc::new(()), f_kind, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_7f9c352fcf30fb536f10b56edf3e276c33b828a000d9fcd4bc9ec58d6fa11586{self.0.borrow().f_kind.clone()}
    pub fn f_value(&self)->crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue{self.0.borrow().f_value.clone()}
}

struct B_N_RuntimeCallArgument_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053,
    f_value: crate::wire::WireText,
}
#[derive(Clone)] pub struct N_RuntimeCallArgument_2(std::rc::Rc<std::cell::RefCell<B_N_RuntimeCallArgument_2>>);
impl N_RuntimeCallArgument_2 {
    pub fn new(f_kind: crate::public_types::S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053, f_value: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeCallArgument_2{identity: std::rc::Rc::new(()), f_kind, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053{self.0.borrow().f_kind.clone()}
    pub fn f_value(&self)->crate::wire::WireText{self.0.borrow().f_value.clone()}
}
pub struct Z_N_RuntimeCallArgument_2 {
    f_kind: crate::public_types::S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053,
    f_value: crate::wire::WireText,
}
impl Z_N_RuntimeCallArgument_2 {
    pub fn new(f_kind: crate::public_types::S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053, f_value: crate::wire::WireText)->Self{Self{f_kind, f_value}}
    pub fn f_kind(&self)->&crate::public_types::S_59f65ab3c960bc2442b0dbbc786406b913eab6e88cd30874d69f4ddffb43a053{&self.f_kind}
    pub fn f_value(&self)->&crate::wire::WireText{&self.f_value}
}

struct B_N_RuntimeCallArgument_3<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e,
    f_handle: P_0,
}
#[derive(Clone)] pub struct N_RuntimeCallArgument_3<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<B_N_RuntimeCallArgument_3<P_0>>>);
impl<P_0: super::StringValue> N_RuntimeCallArgument_3<P_0> {
    pub fn new(f_kind: crate::public_types::S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e, f_handle: P_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeCallArgument_3{identity: std::rc::Rc::new(()), f_kind, f_handle})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e{self.0.borrow().f_kind.clone()}
    pub fn f_handle(&self)->P_0{self.0.borrow().f_handle.clone()}
}
pub struct Z_N_RuntimeCallArgument_3<P_0: super::StringValue> {
    f_kind: crate::public_types::S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e,
    f_handle: P_0,
}
impl<P_0: super::StringValue> Z_N_RuntimeCallArgument_3<P_0> {
    pub fn new(f_kind: crate::public_types::S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e, f_handle: P_0)->Self{Self{f_kind, f_handle}}
    pub fn f_kind(&self)->&crate::public_types::S_8f964bf1d3200a2973262ed274457d7cc379c9314a2dd51f22fc435898fe2d7e{&self.f_kind}
    pub fn f_handle(&self)->&P_0{&self.f_handle}
}

struct B_N_RuntimeCallArgument_4 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c,
}
#[derive(Clone)] pub struct N_RuntimeCallArgument_4(std::rc::Rc<std::cell::RefCell<B_N_RuntimeCallArgument_4>>);
impl N_RuntimeCallArgument_4 {
    pub fn new(f_kind: crate::public_types::S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeCallArgument_4{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c{self.0.borrow().f_kind.clone()}
}
pub struct Z_N_RuntimeCallArgument_4 {
    f_kind: crate::public_types::S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c,
}
impl Z_N_RuntimeCallArgument_4 {
    pub fn new(f_kind: crate::public_types::S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_660b96a3639b8562f6c34e81b90d7ac6b6fde3df6cc3374d63e9bf03b110b00c{&self.f_kind}
}

#[derive(Clone)] pub enum U_RuntimeCallArgument_0<P_0: super::StringValue> { V0(crate::public_types::port_operations_e171ed3884d6::N_RuntimeCallArgument_1), V1(crate::public_types::port_operations_e171ed3884d6::N_RuntimeCallArgument_2), V2(crate::public_types::port_operations_e171ed3884d6::N_RuntimeCallArgument_3<P_0>), V3(crate::public_types::port_operations_e171ed3884d6::N_RuntimeCallArgument_4) }

pub struct A_RuntimeCallArgument<P_0: super::StringValue>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_RuntimeCallArgument { type Output; }
impl<P_0: super::StringValue> Y_RuntimeCallArgument for A_RuntimeCallArgument<P_0> {type Output=crate::public_types::port_operations_e171ed3884d6::U_RuntimeCallArgument_0<P_0>;}
pub type T_RuntimeCallArgument<P_0> = <A_RuntimeCallArgument<P_0> as Y_RuntimeCallArgument>::Output;

pub type G_121ef1706e76cd017493d25066f910138ae97ab1c7ce6f34a6d33094c565641d = crate::public_types::port_operations_e171ed3884d6::T_RuntimeCallFunctionRequest<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

struct D_RuntimeAwaitPromiseRequest<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_promise: P_0,
    f_returnByValue: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct T_RuntimeAwaitPromiseRequest<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeAwaitPromiseRequest<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeAwaitPromiseRequest<P_0> {
    pub fn new(f_promise: P_0, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeAwaitPromiseRequest{identity: std::rc::Rc::new(()), f_promise, f_returnByValue, f_generatePreview})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_promise(&self)->P_0{self.0.borrow().f_promise.clone()}
    pub fn f_returnByValue(&self)->super::MaybeMissing<bool>{self.0.borrow().f_returnByValue.clone()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.0.borrow().f_generatePreview.clone()}
}
pub struct F_RuntimeAwaitPromiseRequest<P_0: super::StringValue> {
    f_promise: P_0,
    f_returnByValue: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
}
impl<P_0: super::StringValue> F_RuntimeAwaitPromiseRequest<P_0> {
    pub fn new(f_promise: P_0, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>)->Self{Self{f_promise, f_returnByValue, f_generatePreview}}
    pub fn f_promise(&self)->&P_0{&self.f_promise}
    pub fn f_returnByValue(&self)->&super::MaybeMissing<bool>{&self.f_returnByValue}
    pub fn f_generatePreview(&self)->&super::MaybeMissing<bool>{&self.f_generatePreview}
}

pub type G_f8d7528fc5e44c04640edadf24702d519c69261b3ece4757a5dc93f40317f73a = crate::public_types::port_operations_e171ed3884d6::T_RuntimeAwaitPromiseRequest<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

pub type G_4858eae4a4fdc1ae515d963268516baacb663d7ab03d35298fb1055e9c1c1b53 = crate::public_types::port_operations_e171ed3884d6::T_RuntimeCallArgument<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>;

struct D_RuntimeEvaluateRequest {
    identity: std::rc::Rc<()>,
    f_expression: crate::wire::WireText,
    f_context: super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>,
    f_objectGroup: super::MaybeMissing<crate::wire::WireText>,
    f_includeCommandLineAPI: super::MaybeMissing<bool>,
    f_silent: super::MaybeMissing<bool>,
    f_returnByValue: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_userGesture: super::MaybeMissing<bool>,
    f_awaitPromise: super::MaybeMissing<bool>,
    f_disableBreaks: super::MaybeMissing<bool>,
    f_replMode: super::MaybeMissing<bool>,
    f_allowUnsafeEvalBlockedByCSP: super::MaybeMissing<bool>,
    f_throwOnSideEffect: super::MaybeMissing<bool>,
    f_serializationOptions: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>,
    f_timeoutMs: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_RuntimeEvaluateRequest(std::rc::Rc<std::cell::RefCell<D_RuntimeEvaluateRequest>>);
impl T_RuntimeEvaluateRequest {
    pub fn new(f_expression: crate::wire::WireText, f_context: super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>, f_objectGroup: super::MaybeMissing<crate::wire::WireText>, f_includeCommandLineAPI: super::MaybeMissing<bool>, f_silent: super::MaybeMissing<bool>, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_userGesture: super::MaybeMissing<bool>, f_awaitPromise: super::MaybeMissing<bool>, f_disableBreaks: super::MaybeMissing<bool>, f_replMode: super::MaybeMissing<bool>, f_allowUnsafeEvalBlockedByCSP: super::MaybeMissing<bool>, f_throwOnSideEffect: super::MaybeMissing<bool>, f_serializationOptions: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>, f_timeoutMs: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeEvaluateRequest{identity: std::rc::Rc::new(()), f_expression, f_context, f_objectGroup, f_includeCommandLineAPI, f_silent, f_returnByValue, f_generatePreview, f_userGesture, f_awaitPromise, f_disableBreaks, f_replMode, f_allowUnsafeEvalBlockedByCSP, f_throwOnSideEffect, f_serializationOptions, f_timeoutMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_expression(&self)->crate::wire::WireText{self.0.borrow().f_expression.clone()}
    pub fn f_context(&self)->super::MaybeMissing<crate::public_types::port_operations_e171ed3884d6::T_RuntimeExecutionContext>{self.0.borrow().f_context.clone()}
    pub fn f_objectGroup(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_objectGroup.clone()}
    pub fn f_includeCommandLineAPI(&self)->super::MaybeMissing<bool>{self.0.borrow().f_includeCommandLineAPI.clone()}
    pub fn f_silent(&self)->super::MaybeMissing<bool>{self.0.borrow().f_silent.clone()}
    pub fn f_returnByValue(&self)->super::MaybeMissing<bool>{self.0.borrow().f_returnByValue.clone()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.0.borrow().f_generatePreview.clone()}
    pub fn f_userGesture(&self)->super::MaybeMissing<bool>{self.0.borrow().f_userGesture.clone()}
    pub fn f_awaitPromise(&self)->super::MaybeMissing<bool>{self.0.borrow().f_awaitPromise.clone()}
    pub fn f_disableBreaks(&self)->super::MaybeMissing<bool>{self.0.borrow().f_disableBreaks.clone()}
    pub fn f_replMode(&self)->super::MaybeMissing<bool>{self.0.borrow().f_replMode.clone()}
    pub fn f_allowUnsafeEvalBlockedByCSP(&self)->super::MaybeMissing<bool>{self.0.borrow().f_allowUnsafeEvalBlockedByCSP.clone()}
    pub fn f_throwOnSideEffect(&self)->super::MaybeMissing<bool>{self.0.borrow().f_throwOnSideEffect.clone()}
    pub fn f_serializationOptions(&self)->super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonObject>{self.0.borrow().f_serializationOptions.clone()}
    pub fn f_timeoutMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_timeoutMs.clone()}
}

struct D_RuntimeProperties<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_properties: super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimePropertyDescriptor<P_0>>,
    f_internalProperties: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimeInternalPropertyDescriptor<P_0>>>,
    f_privateProperties: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimePrivatePropertyDescriptor<P_0>>>,
    f_exceptionDetails: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>>,
}
#[derive(Clone)] pub struct T_RuntimeProperties<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeProperties<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeProperties<P_0> {
    pub fn new(f_properties: super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimePropertyDescriptor<P_0>>, f_internalProperties: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimeInternalPropertyDescriptor<P_0>>>, f_privateProperties: super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimePrivatePropertyDescriptor<P_0>>>, f_exceptionDetails: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeProperties{identity: std::rc::Rc::new(()), f_properties, f_internalProperties, f_privateProperties, f_exceptionDetails})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_properties(&self)->super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimePropertyDescriptor<P_0>>{self.0.borrow().f_properties.clone()}
    pub fn f_internalProperties(&self)->super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimeInternalPropertyDescriptor<P_0>>>{self.0.borrow().f_internalProperties.clone()}
    pub fn f_privateProperties(&self)->super::MaybeMissing<super::ReadonlyArray<crate::public_types::port_property_fee607f1b131::T_RuntimePrivatePropertyDescriptor<P_0>>>{self.0.borrow().f_privateProperties.clone()}
    pub fn f_exceptionDetails(&self)->super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeExceptionDetails<P_0>>{self.0.borrow().f_exceptionDetails.clone()}
}

