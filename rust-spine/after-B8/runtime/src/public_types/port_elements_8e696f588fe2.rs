#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_UiElement {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861,
    f_props: super::ReadonlyDictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_UiElement(std::rc::Rc<std::cell::RefCell<D_UiElement>>);
impl T_UiElement {
    pub fn new(f_type: crate::public_types::S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861, f_props: super::ReadonlyDictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_UiElement{identity: std::rc::Rc::new(()), f_type, f_props})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_cb8a280d1dd79da8a4a3493aff9f43441b4358f75776d7c5e963b79f648a6861{self.0.borrow().f_type.clone()}
    pub fn f_props(&self)->super::ReadonlyDictionary<super::Unknown>{self.0.borrow().f_props.clone()}
}

struct D_ButtonProps {
    identity: std::rc::Rc<()>,
    f_label: crate::wire::WireText,
    f_hotkey: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>,
    f_disabled: super::MaybeMissing<super::MaybeUndefined<bool>>,
    f_onPress: super::MaybeMissing<super::MaybeUndefined<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, super::Unknown>>>,
}
#[derive(Clone)] pub struct T_ButtonProps(std::rc::Rc<std::cell::RefCell<D_ButtonProps>>);
impl T_ButtonProps {
    pub fn new(f_label: crate::wire::WireText, f_hotkey: super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>, f_disabled: super::MaybeMissing<super::MaybeUndefined<bool>>, f_onPress: super::MaybeMissing<super::MaybeUndefined<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, super::Unknown>>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ButtonProps{identity: std::rc::Rc::new(()), f_label, f_hotkey, f_disabled, f_onPress})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_label(&self)->crate::wire::WireText{self.0.borrow().f_label.clone()}
    pub fn f_hotkey(&self)->super::MaybeMissing<super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_hotkey.clone()}
    pub fn f_disabled(&self)->super::MaybeMissing<super::MaybeUndefined<bool>>{self.0.borrow().f_disabled.clone()}
    pub fn f_onPress(&self)->super::MaybeMissing<super::MaybeUndefined<super::NativeCallable<super::Unknown, (), Vec<super::Unknown>, super::Unknown>>>{self.0.borrow().f_onPress.clone()}
}

pub use crate::public_types::port_types_60e57921adb1::T_SerializedElement as T_SerializedElement;

pub use crate::public_types::port_types_60e57921adb1::T_SerializedNode as T_SerializedNode;

