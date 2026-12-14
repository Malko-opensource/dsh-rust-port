#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_JsonSchemaNode {
    identity: std::rc::Rc<()>,
    f_type: super::MaybeMissing<crate::contracts::port_json_schema_826b97b88ad2::T_JsonSchemaType>,
    f_oneOf: super::MaybeMissing<super::NativeArray<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>>,
    f_properties: super::MaybeMissing<super::Dictionary<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>>,
    f_required: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>,
    f_additionalProperties: super::MaybeMissing<bool>,
    f_items: super::MaybeMissing<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>,
    f_enum: super::MaybeMissing<super::NativeArray<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaScalar>>,
    f_const: super::MaybeMissing<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaScalar>,
    f_description: super::MaybeMissing<crate::wire::WireText>,
    f_title: super::MaybeMissing<crate::wire::WireText>,
    f_default: super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>,
    f_examples: super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>,
}
#[derive(Clone)] pub struct T_JsonSchemaNode(std::rc::Rc<std::cell::RefCell<D_JsonSchemaNode>>);
impl T_JsonSchemaNode {
    pub fn new(f_type: super::MaybeMissing<crate::contracts::port_json_schema_826b97b88ad2::T_JsonSchemaType>, f_oneOf: super::MaybeMissing<super::NativeArray<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>>, f_properties: super::MaybeMissing<super::Dictionary<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>>, f_required: super::MaybeMissing<super::NativeArray<crate::wire::WireText>>, f_additionalProperties: super::MaybeMissing<bool>, f_items: super::MaybeMissing<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>, f_enum: super::MaybeMissing<super::NativeArray<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaScalar>>, f_const: super::MaybeMissing<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaScalar>, f_description: super::MaybeMissing<crate::wire::WireText>, f_title: super::MaybeMissing<crate::wire::WireText>, f_default: super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>, f_examples: super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_JsonSchemaNode{identity: std::rc::Rc::new(()), f_type, f_oneOf, f_properties, f_required, f_additionalProperties, f_items, f_enum, f_const, f_description, f_title, f_default, f_examples})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->super::MaybeMissing<crate::contracts::port_json_schema_826b97b88ad2::T_JsonSchemaType>{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:super::MaybeMissing<crate::contracts::port_json_schema_826b97b88ad2::T_JsonSchemaType>){self.0.borrow_mut().f_type=value;}
    pub fn f_oneOf(&self)->super::MaybeMissing<super::NativeArray<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>>{self.0.borrow().f_oneOf.clone()}
    pub fn set_f_oneOf(&self,value:super::MaybeMissing<super::NativeArray<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>>){self.0.borrow_mut().f_oneOf=value;}
    pub fn f_properties(&self)->super::MaybeMissing<super::Dictionary<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>>{self.0.borrow().f_properties.clone()}
    pub fn set_f_properties(&self,value:super::MaybeMissing<super::Dictionary<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>>){self.0.borrow_mut().f_properties=value;}
    pub fn f_required(&self)->super::MaybeMissing<super::NativeArray<crate::wire::WireText>>{self.0.borrow().f_required.clone()}
    pub fn set_f_required(&self,value:super::MaybeMissing<super::NativeArray<crate::wire::WireText>>){self.0.borrow_mut().f_required=value;}
    pub fn f_additionalProperties(&self)->super::MaybeMissing<bool>{self.0.borrow().f_additionalProperties.clone()}
    pub fn set_f_additionalProperties(&self,value:super::MaybeMissing<bool>){self.0.borrow_mut().f_additionalProperties=value;}
    pub fn f_items(&self)->super::MaybeMissing<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>{self.0.borrow().f_items.clone()}
    pub fn set_f_items(&self,value:super::MaybeMissing<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaNode>){self.0.borrow_mut().f_items=value;}
    pub fn f_enum(&self)->super::MaybeMissing<super::NativeArray<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaScalar>>{self.0.borrow().f_enum.clone()}
    pub fn set_f_enum(&self,value:super::MaybeMissing<super::NativeArray<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaScalar>>){self.0.borrow_mut().f_enum=value;}
    pub fn f_const(&self)->super::MaybeMissing<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaScalar>{self.0.borrow().f_const.clone()}
    pub fn set_f_const(&self,value:super::MaybeMissing<crate::public_types::port_json_schema_826b97b88ad2::T_JsonSchemaScalar>){self.0.borrow_mut().f_const=value;}
    pub fn f_description(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_description=value;}
    pub fn f_title(&self)->super::MaybeMissing<crate::wire::WireText>{self.0.borrow().f_title.clone()}
    pub fn set_f_title(&self,value:super::MaybeMissing<crate::wire::WireText>){self.0.borrow_mut().f_title=value;}
    pub fn f_default(&self)->super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>{self.0.borrow().f_default.clone()}
    pub fn set_f_default(&self,value:super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>){self.0.borrow_mut().f_default=value;}
    pub fn f_examples(&self)->super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>{self.0.borrow().f_examples.clone()}
    pub fn set_f_examples(&self,value:super::MaybeMissing<crate::public_types::port_index_a7bd09005718::T_JsonValue>){self.0.borrow_mut().f_examples=value;}
}

pub type T_JsonSchemaScalar = super::JsonPrimitive;

