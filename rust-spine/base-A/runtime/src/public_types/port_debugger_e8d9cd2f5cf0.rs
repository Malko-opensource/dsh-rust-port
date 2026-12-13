#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_RuntimeDebuggerLocation {
    identity: std::rc::Rc<()>,
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_lineNumber: f64,
    f_columnNumber: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_RuntimeDebuggerLocation(std::rc::Rc<std::cell::RefCell<D_RuntimeDebuggerLocation>>);
impl T_RuntimeDebuggerLocation {
    pub fn new(f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_lineNumber: f64, f_columnNumber: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeDebuggerLocation{identity: std::rc::Rc::new(()), f_scriptKey, f_lineNumber, f_columnNumber})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_scriptKey(&self)->crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{self.0.borrow().f_scriptKey.clone()}
    pub fn f_lineNumber(&self)->f64{self.0.borrow().f_lineNumber.clone()}
    pub fn f_columnNumber(&self)->super::MaybeMissing<f64>{self.0.borrow().f_columnNumber.clone()}
}
pub struct F_RuntimeDebuggerLocation {
    f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey,
    f_lineNumber: f64,
    f_columnNumber: super::MaybeMissing<f64>,
}
impl F_RuntimeDebuggerLocation {
    pub fn new(f_scriptKey: crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey, f_lineNumber: f64, f_columnNumber: super::MaybeMissing<f64>)->Self{Self{f_scriptKey, f_lineNumber, f_columnNumber}}
    pub fn f_scriptKey(&self)->&crate::public_types::port_ids_3b62ccdb4536::T_RuntimeScriptKey{&self.f_scriptKey}
    pub fn f_lineNumber(&self)->&f64{&self.f_lineNumber}
    pub fn f_columnNumber(&self)->&super::MaybeMissing<f64>{&self.f_columnNumber}
}

struct D_RuntimeDebuggerScope<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_type: crate::wire::WireText,
    f_object: crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>,
    f_name: super::MaybeMissing<crate::wire::WireText>,
    f_startLocation: super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>,
    f_endLocation: super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>,
}
#[derive(Clone)] pub struct T_RuntimeDebuggerScope<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeDebuggerScope<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeDebuggerScope<P_0> {
    pub fn new(f_type: crate::wire::WireText, f_object: crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>, f_name: super::MaybeMissing<crate::wire::WireText>, f_startLocation: super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>, f_endLocation: super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeDebuggerScope{identity: std::rc::Rc::new(()), f_type, f_object, f_name, f_startLocation, f_endLocation})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::wire::WireText{self.0.borrow().f_type.clone()}
    pub fn f_object(&self)->crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>{self.0.borrow().f_object.clone()}
    pub fn f_name(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_name.clone()}
    pub fn f_startLocation(&self)->super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>{self.0.borrow().f_startLocation.clone()}
    pub fn f_endLocation(&self)->super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>{self.0.borrow().f_endLocation.clone()}
}

struct D_RuntimeDebuggerCallFrame<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_callFrameId: crate::wire::WireText,
    f_functionName: crate::wire::WireText,
    f_functionLocation: super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>,
    f_location: crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation,
    f_url: crate::wire::WireText,
    f_scopeChain: super::ReadonlyArray<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerScope<P_0>>,
    f_thisObject: crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>,
    f_returnValue: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>,
}
#[derive(Clone)] pub struct T_RuntimeDebuggerCallFrame<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<D_RuntimeDebuggerCallFrame<P_0>>>);
impl<P_0: super::StringValue> T_RuntimeDebuggerCallFrame<P_0> {
    pub fn new(f_callFrameId: crate::wire::WireText, f_functionName: crate::wire::WireText, f_functionLocation: super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>, f_location: crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation, f_url: crate::wire::WireText, f_scopeChain: super::ReadonlyArray<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerScope<P_0>>, f_thisObject: crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>, f_returnValue: super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeDebuggerCallFrame{identity: std::rc::Rc::new(()), f_callFrameId, f_functionName, f_functionLocation, f_location, f_url, f_scopeChain, f_thisObject, f_returnValue})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_callFrameId(&self)->crate::wire::WireText{self.0.borrow().f_callFrameId.clone()}
    pub fn f_functionName(&self)->crate::wire::WireText{self.0.borrow().f_functionName.clone()}
    pub fn f_functionLocation(&self)->super::MaybeMissing<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation>{self.0.borrow().f_functionLocation.clone()}
    pub fn f_location(&self)->crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation{self.0.borrow().f_location.clone()}
    pub fn f_url(&self)->crate::wire::WireText{self.0.borrow().f_url.clone()}
    pub fn f_scopeChain(&self)->super::ReadonlyArray<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerScope<P_0>>{self.0.borrow().f_scopeChain.clone()}
    pub fn f_thisObject(&self)->crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>{self.0.borrow().f_thisObject.clone()}
    pub fn f_returnValue(&self)->super::MaybeMissing<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<P_0>>{self.0.borrow().f_returnValue.clone()}
}

struct D_RuntimeCallFrameEvaluationRequest {
    identity: std::rc::Rc<()>,
    f_callFrameId: crate::wire::WireText,
    f_expression: crate::wire::WireText,
    f_objectGroup: super::MaybeMissing<crate::wire::WireText>,
    f_includeCommandLineAPI: super::MaybeMissing<bool>,
    f_silent: super::MaybeMissing<bool>,
    f_returnByValue: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_throwOnSideEffect: super::MaybeMissing<bool>,
    f_timeoutMs: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_RuntimeCallFrameEvaluationRequest(std::rc::Rc<std::cell::RefCell<D_RuntimeCallFrameEvaluationRequest>>);
impl T_RuntimeCallFrameEvaluationRequest {
    pub fn new(f_callFrameId: crate::wire::WireText, f_expression: crate::wire::WireText, f_objectGroup: super::MaybeMissing<crate::wire::WireText>, f_includeCommandLineAPI: super::MaybeMissing<bool>, f_silent: super::MaybeMissing<bool>, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_throwOnSideEffect: super::MaybeMissing<bool>, f_timeoutMs: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeCallFrameEvaluationRequest{identity: std::rc::Rc::new(()), f_callFrameId, f_expression, f_objectGroup, f_includeCommandLineAPI, f_silent, f_returnByValue, f_generatePreview, f_throwOnSideEffect, f_timeoutMs})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_callFrameId(&self)->crate::wire::WireText{self.0.borrow().f_callFrameId.clone()}
    pub fn f_expression(&self)->crate::wire::WireText{self.0.borrow().f_expression.clone()}
    pub fn f_objectGroup(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_objectGroup.clone()}
    pub fn f_includeCommandLineAPI(&self)->super::MaybeMissing<bool>{self.0.borrow().f_includeCommandLineAPI.clone()}
    pub fn f_silent(&self)->super::MaybeMissing<bool>{self.0.borrow().f_silent.clone()}
    pub fn f_returnByValue(&self)->super::MaybeMissing<bool>{self.0.borrow().f_returnByValue.clone()}
    pub fn f_generatePreview(&self)->super::MaybeMissing<bool>{self.0.borrow().f_generatePreview.clone()}
    pub fn f_throwOnSideEffect(&self)->super::MaybeMissing<bool>{self.0.borrow().f_throwOnSideEffect.clone()}
    pub fn f_timeoutMs(&self)->super::MaybeMissing<f64>{self.0.borrow().f_timeoutMs.clone()}
}
pub struct F_RuntimeCallFrameEvaluationRequest {
    f_callFrameId: crate::wire::WireText,
    f_expression: crate::wire::WireText,
    f_objectGroup: super::MaybeMissing<crate::wire::WireText>,
    f_includeCommandLineAPI: super::MaybeMissing<bool>,
    f_silent: super::MaybeMissing<bool>,
    f_returnByValue: super::MaybeMissing<bool>,
    f_generatePreview: super::MaybeMissing<bool>,
    f_throwOnSideEffect: super::MaybeMissing<bool>,
    f_timeoutMs: super::MaybeMissing<f64>,
}
impl F_RuntimeCallFrameEvaluationRequest {
    pub fn new(f_callFrameId: crate::wire::WireText, f_expression: crate::wire::WireText, f_objectGroup: super::MaybeMissing<crate::wire::WireText>, f_includeCommandLineAPI: super::MaybeMissing<bool>, f_silent: super::MaybeMissing<bool>, f_returnByValue: super::MaybeMissing<bool>, f_generatePreview: super::MaybeMissing<bool>, f_throwOnSideEffect: super::MaybeMissing<bool>, f_timeoutMs: super::MaybeMissing<f64>)->Self{Self{f_callFrameId, f_expression, f_objectGroup, f_includeCommandLineAPI, f_silent, f_returnByValue, f_generatePreview, f_throwOnSideEffect, f_timeoutMs}}
    pub fn f_callFrameId(&self)->&crate::wire::WireText{&self.f_callFrameId}
    pub fn f_expression(&self)->&crate::wire::WireText{&self.f_expression}
    pub fn f_objectGroup(&self)->&super::MaybeMissing<crate::wire::WireText>{&self.f_objectGroup}
    pub fn f_includeCommandLineAPI(&self)->&super::MaybeMissing<bool>{&self.f_includeCommandLineAPI}
    pub fn f_silent(&self)->&super::MaybeMissing<bool>{&self.f_silent}
    pub fn f_returnByValue(&self)->&super::MaybeMissing<bool>{&self.f_returnByValue}
    pub fn f_generatePreview(&self)->&super::MaybeMissing<bool>{&self.f_generatePreview}
    pub fn f_throwOnSideEffect(&self)->&super::MaybeMissing<bool>{&self.f_throwOnSideEffect}
    pub fn f_timeoutMs(&self)->&super::MaybeMissing<f64>{&self.f_timeoutMs}
}

struct D_RuntimeDebuggerEnableRequest {
    identity: std::rc::Rc<()>,
    f_maxScriptsCacheSize: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_RuntimeDebuggerEnableRequest(std::rc::Rc<std::cell::RefCell<D_RuntimeDebuggerEnableRequest>>);
impl T_RuntimeDebuggerEnableRequest {
    pub fn new(f_maxScriptsCacheSize: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeDebuggerEnableRequest{identity: std::rc::Rc::new(()), f_maxScriptsCacheSize})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_maxScriptsCacheSize(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxScriptsCacheSize.clone()}
}
pub struct F_RuntimeDebuggerEnableRequest {
    f_maxScriptsCacheSize: super::MaybeMissing<f64>,
}
impl F_RuntimeDebuggerEnableRequest {
    pub fn new(f_maxScriptsCacheSize: super::MaybeMissing<f64>)->Self{Self{f_maxScriptsCacheSize}}
    pub fn f_maxScriptsCacheSize(&self)->&super::MaybeMissing<f64>{&self.f_maxScriptsCacheSize}
}

struct D_RuntimeDebuggerResumeRequest {
    identity: std::rc::Rc<()>,
    f_terminateOnResume: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct T_RuntimeDebuggerResumeRequest(std::rc::Rc<std::cell::RefCell<D_RuntimeDebuggerResumeRequest>>);
impl T_RuntimeDebuggerResumeRequest {
    pub fn new(f_terminateOnResume: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_RuntimeDebuggerResumeRequest{identity: std::rc::Rc::new(()), f_terminateOnResume})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_terminateOnResume(&self)->super::MaybeMissing<bool>{self.0.borrow().f_terminateOnResume.clone()}
}
pub struct F_RuntimeDebuggerResumeRequest {
    f_terminateOnResume: super::MaybeMissing<bool>,
}
impl F_RuntimeDebuggerResumeRequest {
    pub fn new(f_terminateOnResume: super::MaybeMissing<bool>)->Self{Self{f_terminateOnResume}}
    pub fn f_terminateOnResume(&self)->&super::MaybeMissing<bool>{&self.f_terminateOnResume}
}

struct B_N_RuntimeDebuggerEvent_1<P_0: super::StringValue> {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_ecc8f5973dc3b320251caea520d45fabe1b2b8d26caab4c7056381b647a26ed1,
    f_callFrames: super::ReadonlyArray<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerCallFrame<P_0>>,
    f_reason: crate::wire::WireText,
    f_data: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue>,
    f_hitBreakpoints: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>,
    f_asyncStackTrace: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>,
}
#[derive(Clone)] pub struct N_RuntimeDebuggerEvent_1<P_0: super::StringValue>(std::rc::Rc<std::cell::RefCell<B_N_RuntimeDebuggerEvent_1<P_0>>>);
impl<P_0: super::StringValue> N_RuntimeDebuggerEvent_1<P_0> {
    pub fn new(f_type: crate::public_types::S_ecc8f5973dc3b320251caea520d45fabe1b2b8d26caab4c7056381b647a26ed1, f_callFrames: super::ReadonlyArray<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerCallFrame<P_0>>, f_reason: crate::wire::WireText, f_data: super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue>, f_hitBreakpoints: super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>, f_asyncStackTrace: super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeDebuggerEvent_1{identity: std::rc::Rc::new(()), f_type, f_callFrames, f_reason, f_data, f_hitBreakpoints, f_asyncStackTrace})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_ecc8f5973dc3b320251caea520d45fabe1b2b8d26caab4c7056381b647a26ed1{self.0.borrow().f_type.clone()}
    pub fn f_callFrames(&self)->super::ReadonlyArray<crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerCallFrame<P_0>>{self.0.borrow().f_callFrames.clone()}
    pub fn f_reason(&self)->crate::wire::WireText{self.0.borrow().f_reason.clone()}
    pub fn f_data(&self)->super::MaybeMissing<crate::public_types::port_json_09a4a81a199a::T_InspectorJsonValue>{self.0.borrow().f_data.clone()}
    pub fn f_hitBreakpoints(&self)->super::MaybeMissing<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_hitBreakpoints.clone()}
    pub fn f_asyncStackTrace(&self)->super::MaybeMissing<crate::public_types::port_errors_4e5a8234812e::T_RuntimeStackTrace>{self.0.borrow().f_asyncStackTrace.clone()}
}

struct B_N_RuntimeDebuggerEvent_2 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313,
}
#[derive(Clone)] pub struct N_RuntimeDebuggerEvent_2(std::rc::Rc<std::cell::RefCell<B_N_RuntimeDebuggerEvent_2>>);
impl N_RuntimeDebuggerEvent_2 {
    pub fn new(f_type: crate::public_types::S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeDebuggerEvent_2{identity: std::rc::Rc::new(()), f_type})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313{self.0.borrow().f_type.clone()}
}
pub struct Z_N_RuntimeDebuggerEvent_2 {
    f_type: crate::public_types::S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313,
}
impl Z_N_RuntimeDebuggerEvent_2 {
    pub fn new(f_type: crate::public_types::S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313)->Self{Self{f_type}}
    pub fn f_type(&self)->&crate::public_types::S_3c564a42ab4d2438023e1b2fd97df6511a07d648c2961295290926efa532b313{&self.f_type}
}

struct B_N_RuntimeDebuggerEvent_3 {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022,
    f_breakpointId: crate::wire::WireText,
    f_location: crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation,
}
#[derive(Clone)] pub struct N_RuntimeDebuggerEvent_3(std::rc::Rc<std::cell::RefCell<B_N_RuntimeDebuggerEvent_3>>);
impl N_RuntimeDebuggerEvent_3 {
    pub fn new(f_type: crate::public_types::S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022, f_breakpointId: crate::wire::WireText, f_location: crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RuntimeDebuggerEvent_3{identity: std::rc::Rc::new(()), f_type, f_breakpointId, f_location})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022{self.0.borrow().f_type.clone()}
    pub fn f_breakpointId(&self)->crate::wire::WireText{self.0.borrow().f_breakpointId.clone()}
    pub fn f_location(&self)->crate::public_types::port_debugger_e8d9cd2f5cf0::T_RuntimeDebuggerLocation{self.0.borrow().f_location.clone()}
}
pub struct Z_N_RuntimeDebuggerEvent_3 {
    f_type: crate::public_types::S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022,
    f_breakpointId: crate::wire::WireText,
    f_location: super::Snapshot<crate::public_types::port_debugger_e8d9cd2f5cf0::F_RuntimeDebuggerLocation>,
}
impl Z_N_RuntimeDebuggerEvent_3 {
    pub fn new(f_type: crate::public_types::S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022, f_breakpointId: crate::wire::WireText, f_location: super::Snapshot<crate::public_types::port_debugger_e8d9cd2f5cf0::F_RuntimeDebuggerLocation>)->Self{Self{f_type, f_breakpointId, f_location}}
    pub fn f_type(&self)->&crate::public_types::S_3fcae673c2d91c41922ef3fb283b023a5ae0db92cd0e1dc0ede58a5c65c96022{&self.f_type}
    pub fn f_breakpointId(&self)->&crate::wire::WireText{&self.f_breakpointId}
    pub fn f_location(&self)->&super::Snapshot<crate::public_types::port_debugger_e8d9cd2f5cf0::F_RuntimeDebuggerLocation>{&self.f_location}
}

#[derive(Clone)] pub enum U_RuntimeDebuggerEvent_0<P_0: super::StringValue> { V0(crate::public_types::port_debugger_e8d9cd2f5cf0::N_RuntimeDebuggerEvent_1<P_0>), V1(crate::public_types::port_debugger_e8d9cd2f5cf0::N_RuntimeDebuggerEvent_2), V2(crate::public_types::port_debugger_e8d9cd2f5cf0::N_RuntimeDebuggerEvent_3) }

pub struct A_RuntimeDebuggerEvent<P_0: super::StringValue>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_RuntimeDebuggerEvent { type Output; }
impl<P_0: super::StringValue> Y_RuntimeDebuggerEvent for A_RuntimeDebuggerEvent<P_0> {type Output=crate::public_types::port_debugger_e8d9cd2f5cf0::U_RuntimeDebuggerEvent_0<P_0>;}
pub type T_RuntimeDebuggerEvent<P_0> = <A_RuntimeDebuggerEvent<P_0> as Y_RuntimeDebuggerEvent>::Output;

pub struct A_RuntimeCallFrameEvaluation<P_0: super::StringValue>(std::marker::PhantomData<fn()->(P_0,)>);
pub trait Y_RuntimeCallFrameEvaluation { type Output; }
impl<P_0: super::StringValue> Y_RuntimeCallFrameEvaluation for A_RuntimeCallFrameEvaluation<P_0> {type Output=crate::public_types::port_operations_e171ed3884d6::T_RuntimeCompletion<P_0>;}
pub type T_RuntimeCallFrameEvaluation<P_0> = <A_RuntimeCallFrameEvaluation<P_0> as Y_RuntimeCallFrameEvaluation>::Output;

