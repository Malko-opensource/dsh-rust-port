#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ConnectionConfig {
    identity: std::rc::Rc<()>,
    f_recovery: super::MaybeMissing<super::Reader<super::M_get, super::Snapshot<crate::public_types::port_recovery_config_ea88b32a1ae1::F_ConnectionRecoveryConfig>>>,
    f_trustedHosts: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
    f_maxRequestBodyBytes: super::MaybeMissing<f64>,
}
#[derive(Clone)] pub struct T_ConnectionConfig(std::rc::Rc<std::cell::RefCell<D_ConnectionConfig>>);
impl T_ConnectionConfig {
    pub fn new(f_recovery: super::MaybeMissing<super::Reader<super::M_get, super::Snapshot<crate::public_types::port_recovery_config_ea88b32a1ae1::F_ConnectionRecoveryConfig>>>, f_trustedHosts: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>, f_maxRequestBodyBytes: super::MaybeMissing<f64>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ConnectionConfig{identity: std::rc::Rc::new(()), f_recovery, f_trustedHosts, f_maxRequestBodyBytes})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_recovery(&self)->super::MaybeMissing<super::Reader<super::M_get, super::Snapshot<crate::public_types::port_recovery_config_ea88b32a1ae1::F_ConnectionRecoveryConfig>>>{self.0.borrow().f_recovery.clone()}
    pub fn set_f_recovery(&self,value:super::MaybeMissing<super::Reader<super::M_get, super::Snapshot<crate::public_types::port_recovery_config_ea88b32a1ae1::F_ConnectionRecoveryConfig>>>){self.0.borrow_mut().f_recovery=value;}
    pub fn f_trustedHosts(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_trustedHosts.clone()}
    pub fn set_f_trustedHosts(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_trustedHosts=value;}
    pub fn f_maxRequestBodyBytes(&self)->super::MaybeMissing<f64>{self.0.borrow().f_maxRequestBodyBytes.clone()}
    pub fn set_f_maxRequestBodyBytes(&self,value:super::MaybeMissing<f64>){self.0.borrow_mut().f_maxRequestBodyBytes=value;}
}

