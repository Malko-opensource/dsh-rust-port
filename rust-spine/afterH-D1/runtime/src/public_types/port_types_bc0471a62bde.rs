#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_LlmModelBadge {
    identity: std::rc::Rc<()>,
    f_text: crate::public_types::port_types_7f323fe93dec::T_LocalizedText,
    f_tone: crate::contracts::port_types_bc0471a62bde::T_LlmModelBadgeTone,
}
#[derive(Clone)] pub struct T_LlmModelBadge(std::rc::Rc<std::cell::RefCell<D_LlmModelBadge>>);
impl T_LlmModelBadge {
    pub fn new(f_text: crate::public_types::port_types_7f323fe93dec::T_LocalizedText, f_tone: crate::contracts::port_types_bc0471a62bde::T_LlmModelBadgeTone)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_LlmModelBadge{identity: std::rc::Rc::new(()), f_text, f_tone})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_text(&self)->crate::public_types::port_types_7f323fe93dec::T_LocalizedText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::public_types::port_types_7f323fe93dec::T_LocalizedText){self.0.borrow_mut().f_text=value;}
    pub fn f_tone(&self)->crate::contracts::port_types_bc0471a62bde::T_LlmModelBadgeTone{self.0.borrow().f_tone.clone()}
    pub fn set_f_tone(&self,value:crate::contracts::port_types_bc0471a62bde::T_LlmModelBadgeTone){self.0.borrow_mut().f_tone=value;}
}

pub use crate::public_types::port_message_8794d8f04901::T_AssistantProviderMetadata as T_AssistantProviderMetadata;

pub use crate::public_types::port_message_8794d8f04901::T_ModelMessageSource as T_ModelMessageSource;

struct D_ToolAdditionBlock {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_c330456e5d61a21f2005f5d7321a9c895317606d3ce08a39297c02853148fca1,
    f_toolName: crate::wire::WireText,
    f_tool: super::MaybeMissing<std::convert::Infallible>,
}
#[derive(Clone)] pub struct T_ToolAdditionBlock(std::rc::Rc<std::cell::RefCell<D_ToolAdditionBlock>>);
impl T_ToolAdditionBlock {
    pub fn new(f_type: crate::public_types::S_c330456e5d61a21f2005f5d7321a9c895317606d3ce08a39297c02853148fca1, f_toolName: crate::wire::WireText, f_tool: super::MaybeMissing<std::convert::Infallible>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolAdditionBlock{identity: std::rc::Rc::new(()), f_type, f_toolName, f_tool})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_c330456e5d61a21f2005f5d7321a9c895317606d3ce08a39297c02853148fca1{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_c330456e5d61a21f2005f5d7321a9c895317606d3ce08a39297c02853148fca1){self.0.borrow_mut().f_type=value;}
    pub fn f_toolName(&self)->crate::wire::WireText{self.0.borrow().f_toolName.clone()}
    pub fn set_f_toolName(&self,value:crate::wire::WireText){self.0.borrow_mut().f_toolName=value;}
    pub fn f_tool(&self)->super::MaybeMissing<std::convert::Infallible>{self.0.borrow().f_tool.clone()}
    pub fn set_f_tool(&self,value:super::MaybeMissing<std::convert::Infallible>){self.0.borrow_mut().f_tool=value;}
}

struct D_ContentBlockMap {
    identity: std::rc::Rc<()>,
    f_text: crate::public_types::port_types_bc0471a62bde::T_TextBlock,
    f_reasoning: crate::public_types::port_types_bc0471a62bde::T_ReasoningBlock,
    f_image: crate::public_types::port_types_bc0471a62bde::T_ImageBlock,
    f_file: crate::public_types::port_types_bc0471a62bde::T_FileBlock,
    f_u_746f6f6c2d63616c6c: crate::public_types::port_types_bc0471a62bde::T_ToolCallBlock,
    f_u_746f6f6c2d6164646974696f6e: crate::public_types::port_types_bc0471a62bde::T_ToolAdditionBlock,
    f_u_746f6f6c2d72656d6f76616c: crate::public_types::port_types_bc0471a62bde::T_ToolRemovalBlock,
}
#[derive(Clone)] pub struct T_ContentBlockMap(std::rc::Rc<std::cell::RefCell<D_ContentBlockMap>>);
impl T_ContentBlockMap {
    pub fn new(f_text: crate::public_types::port_types_bc0471a62bde::T_TextBlock, f_reasoning: crate::public_types::port_types_bc0471a62bde::T_ReasoningBlock, f_image: crate::public_types::port_types_bc0471a62bde::T_ImageBlock, f_file: crate::public_types::port_types_bc0471a62bde::T_FileBlock, f_u_746f6f6c2d63616c6c: crate::public_types::port_types_bc0471a62bde::T_ToolCallBlock, f_u_746f6f6c2d6164646974696f6e: crate::public_types::port_types_bc0471a62bde::T_ToolAdditionBlock, f_u_746f6f6c2d72656d6f76616c: crate::public_types::port_types_bc0471a62bde::T_ToolRemovalBlock)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ContentBlockMap{identity: std::rc::Rc::new(()), f_text, f_reasoning, f_image, f_file, f_u_746f6f6c2d63616c6c, f_u_746f6f6c2d6164646974696f6e, f_u_746f6f6c2d72656d6f76616c})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_text(&self)->crate::public_types::port_types_bc0471a62bde::T_TextBlock{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::public_types::port_types_bc0471a62bde::T_TextBlock){self.0.borrow_mut().f_text=value;}
    pub fn f_reasoning(&self)->crate::public_types::port_types_bc0471a62bde::T_ReasoningBlock{self.0.borrow().f_reasoning.clone()}
    pub fn set_f_reasoning(&self,value:crate::public_types::port_types_bc0471a62bde::T_ReasoningBlock){self.0.borrow_mut().f_reasoning=value;}
    pub fn f_image(&self)->crate::public_types::port_types_bc0471a62bde::T_ImageBlock{self.0.borrow().f_image.clone()}
    pub fn set_f_image(&self,value:crate::public_types::port_types_bc0471a62bde::T_ImageBlock){self.0.borrow_mut().f_image=value;}
    pub fn f_file(&self)->crate::public_types::port_types_bc0471a62bde::T_FileBlock{self.0.borrow().f_file.clone()}
    pub fn set_f_file(&self,value:crate::public_types::port_types_bc0471a62bde::T_FileBlock){self.0.borrow_mut().f_file=value;}
    pub fn f_u_746f6f6c2d63616c6c(&self)->crate::public_types::port_types_bc0471a62bde::T_ToolCallBlock{self.0.borrow().f_u_746f6f6c2d63616c6c.clone()}
    pub fn set_f_u_746f6f6c2d63616c6c(&self,value:crate::public_types::port_types_bc0471a62bde::T_ToolCallBlock){self.0.borrow_mut().f_u_746f6f6c2d63616c6c=value;}
    pub fn f_u_746f6f6c2d6164646974696f6e(&self)->crate::public_types::port_types_bc0471a62bde::T_ToolAdditionBlock{self.0.borrow().f_u_746f6f6c2d6164646974696f6e.clone()}
    pub fn set_f_u_746f6f6c2d6164646974696f6e(&self,value:crate::public_types::port_types_bc0471a62bde::T_ToolAdditionBlock){self.0.borrow_mut().f_u_746f6f6c2d6164646974696f6e=value;}
    pub fn f_u_746f6f6c2d72656d6f76616c(&self)->crate::public_types::port_types_bc0471a62bde::T_ToolRemovalBlock{self.0.borrow().f_u_746f6f6c2d72656d6f76616c.clone()}
    pub fn set_f_u_746f6f6c2d72656d6f76616c(&self,value:crate::public_types::port_types_bc0471a62bde::T_ToolRemovalBlock){self.0.borrow_mut().f_u_746f6f6c2d72656d6f76616c=value;}
}

struct D_TextBlock {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_TextBlock(std::rc::Rc<std::cell::RefCell<D_TextBlock>>);
impl T_TextBlock {
    pub fn new(f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_TextBlock{identity: std::rc::Rc::new(()), f_type, f_text})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b){self.0.borrow_mut().f_type=value;}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
}
pub struct F_TextBlock {
    f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b,
    f_text: crate::wire::WireText,
}
impl F_TextBlock {
    pub fn new(f_type: crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b, f_text: crate::wire::WireText)->Self{Self{f_type, f_text}}
    pub fn f_type(&self)->&crate::public_types::S_3fe5850a7e2e9ae6b1f23c333f2ffbe21495fde945b6485d24fcf58169414f8b{&self.f_type}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
}

struct D_ReasoningBlock {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498,
    f_text: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ReasoningBlock(std::rc::Rc<std::cell::RefCell<D_ReasoningBlock>>);
impl T_ReasoningBlock {
    pub fn new(f_type: crate::public_types::S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498, f_text: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ReasoningBlock{identity: std::rc::Rc::new(()), f_type, f_text})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498){self.0.borrow_mut().f_type=value;}
    pub fn f_text(&self)->crate::wire::WireText{self.0.borrow().f_text.clone()}
    pub fn set_f_text(&self,value:crate::wire::WireText){self.0.borrow_mut().f_text=value;}
}
pub struct F_ReasoningBlock {
    f_type: crate::public_types::S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498,
    f_text: crate::wire::WireText,
}
impl F_ReasoningBlock {
    pub fn new(f_type: crate::public_types::S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498, f_text: crate::wire::WireText)->Self{Self{f_type, f_text}}
    pub fn f_type(&self)->&crate::public_types::S_dd8c1b0ad3072c05649acf1a616f01d00a9d117a848f7476549c0602c0453498{&self.f_type}
    pub fn f_text(&self)->&crate::wire::WireText{&self.f_text}
}

struct D_ImageBlock {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_attachment: crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef,
    f_offloaded: super::MaybeMissing<crate::wire::LiteralBool<true>>,
}
#[derive(Clone)] pub struct T_ImageBlock(std::rc::Rc<std::cell::RefCell<D_ImageBlock>>);
impl T_ImageBlock {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_attachment: crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef, f_offloaded: super::MaybeMissing<crate::wire::LiteralBool<true>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ImageBlock{identity: std::rc::Rc::new(()), f_type, f_attachment, f_offloaded})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5){self.0.borrow_mut().f_type=value;}
    pub fn f_attachment(&self)->crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef{self.0.borrow().f_attachment.clone()}
    pub fn set_f_attachment(&self,value:crate::public_types::port_types_ab8501ad3776::T_ImageAttachmentRef){self.0.borrow_mut().f_attachment=value;}
    pub fn f_offloaded(&self)->super::MaybeMissing<crate::wire::LiteralBool<true>>{self.0.borrow().f_offloaded.clone()}
    pub fn set_f_offloaded(&self,value:super::MaybeMissing<crate::wire::LiteralBool<true>>){self.0.borrow_mut().f_offloaded=value;}
}
pub struct F_ImageBlock {
    f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5,
    f_attachment: super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_ImageAttachmentRef>,
    f_offloaded: super::MaybeMissing<crate::wire::LiteralBool<true>>,
}
impl F_ImageBlock {
    pub fn new(f_type: crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5, f_attachment: super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_ImageAttachmentRef>, f_offloaded: super::MaybeMissing<crate::wire::LiteralBool<true>>)->Self{Self{f_type, f_attachment, f_offloaded}}
    pub fn f_type(&self)->&crate::public_types::S_8e79b7dd85a286cfaddb27aa4478164bb57630a417092935ff4fcd84025de0b5{&self.f_type}
    pub fn f_attachment(&self)->&super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_ImageAttachmentRef>{&self.f_attachment}
    pub fn f_offloaded(&self)->&super::MaybeMissing<crate::wire::LiteralBool<true>>{&self.f_offloaded}
}

struct D_FileBlock {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_attachment: crate::public_types::port_types_ab8501ad3776::T_FileAttachmentRef,
}
#[derive(Clone)] pub struct T_FileBlock(std::rc::Rc<std::cell::RefCell<D_FileBlock>>);
impl T_FileBlock {
    pub fn new(f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_attachment: crate::public_types::port_types_ab8501ad3776::T_FileAttachmentRef)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_FileBlock{identity: std::rc::Rc::new(()), f_type, f_attachment})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2){self.0.borrow_mut().f_type=value;}
    pub fn f_attachment(&self)->crate::public_types::port_types_ab8501ad3776::T_FileAttachmentRef{self.0.borrow().f_attachment.clone()}
    pub fn set_f_attachment(&self,value:crate::public_types::port_types_ab8501ad3776::T_FileAttachmentRef){self.0.borrow_mut().f_attachment=value;}
}
pub struct F_FileBlock {
    f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2,
    f_attachment: super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_FileAttachmentRef>,
}
impl F_FileBlock {
    pub fn new(f_type: crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2, f_attachment: super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_FileAttachmentRef>)->Self{Self{f_type, f_attachment}}
    pub fn f_type(&self)->&crate::public_types::S_66a844ce6e5f9b5c99604c8d1a8ddebf2b7b2c55f1e50f91207bd118b51d7db2{&self.f_type}
    pub fn f_attachment(&self)->&super::Snapshot<crate::public_types::port_types_ab8501ad3776::F_FileAttachmentRef>{&self.f_attachment}
}

struct D_ToolCallBlock {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2,
    f_id: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    f_name: crate::wire::WireText,
    f_arguments: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ToolCallBlock(std::rc::Rc<std::cell::RefCell<D_ToolCallBlock>>);
impl T_ToolCallBlock {
    pub fn new(f_type: crate::public_types::S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2, f_id: crate::brands::port_brand_11ab5567af1f::T_ToolCallId, f_name: crate::wire::WireText, f_arguments: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolCallBlock{identity: std::rc::Rc::new(()), f_type, f_id, f_name, f_arguments})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2){self.0.borrow_mut().f_type=value;}
    pub fn f_id(&self)->crate::brands::port_brand_11ab5567af1f::T_ToolCallId{self.0.borrow().f_id.clone()}
    pub fn set_f_id(&self,value:crate::brands::port_brand_11ab5567af1f::T_ToolCallId){self.0.borrow_mut().f_id=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_arguments(&self)->crate::wire::WireText{self.0.borrow().f_arguments.clone()}
    pub fn set_f_arguments(&self,value:crate::wire::WireText){self.0.borrow_mut().f_arguments=value;}
}
pub struct F_ToolCallBlock {
    f_type: crate::public_types::S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2,
    f_id: crate::brands::port_brand_11ab5567af1f::T_ToolCallId,
    f_name: crate::wire::WireText,
    f_arguments: crate::wire::WireText,
}
impl F_ToolCallBlock {
    pub fn new(f_type: crate::public_types::S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2, f_id: crate::brands::port_brand_11ab5567af1f::T_ToolCallId, f_name: crate::wire::WireText, f_arguments: crate::wire::WireText)->Self{Self{f_type, f_id, f_name, f_arguments}}
    pub fn f_type(&self)->&crate::public_types::S_89504f646710aa27cb000d1d7f5ec883b14fe84cc14262f5928a613a31f238a2{&self.f_type}
    pub fn f_id(&self)->&crate::brands::port_brand_11ab5567af1f::T_ToolCallId{&self.f_id}
    pub fn f_name(&self)->&crate::wire::WireText{&self.f_name}
    pub fn f_arguments(&self)->&crate::wire::WireText{&self.f_arguments}
}

struct D_ToolRemovalBlock {
    identity: std::rc::Rc<()>,
    f_type: crate::public_types::S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4,
    f_toolName: crate::wire::WireText,
}
#[derive(Clone)] pub struct T_ToolRemovalBlock(std::rc::Rc<std::cell::RefCell<D_ToolRemovalBlock>>);
impl T_ToolRemovalBlock {
    pub fn new(f_type: crate::public_types::S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4, f_toolName: crate::wire::WireText)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolRemovalBlock{identity: std::rc::Rc::new(()), f_type, f_toolName})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_type(&self)->crate::public_types::S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4{self.0.borrow().f_type.clone()}
    pub fn set_f_type(&self,value:crate::public_types::S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4){self.0.borrow_mut().f_type=value;}
    pub fn f_toolName(&self)->crate::wire::WireText{self.0.borrow().f_toolName.clone()}
    pub fn set_f_toolName(&self,value:crate::wire::WireText){self.0.borrow_mut().f_toolName=value;}
}
pub struct F_ToolRemovalBlock {
    f_type: crate::public_types::S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4,
    f_toolName: crate::wire::WireText,
}
impl F_ToolRemovalBlock {
    pub fn new(f_type: crate::public_types::S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4, f_toolName: crate::wire::WireText)->Self{Self{f_type, f_toolName}}
    pub fn f_type(&self)->&crate::public_types::S_f6abf0bd02e60872820b6da842fbfbc3fa243a1373672a372b3de2f9016a18f4{&self.f_type}
    pub fn f_toolName(&self)->&crate::wire::WireText{&self.f_toolName}
}

struct D_ReplayEnvelope {
    identity: std::rc::Rc<()>,
    f_response: super::Unknown,
    f_blocks: super::MaybeMissing<super::ReadonlyArray<super::Unknown>>,
}
#[derive(Clone)] pub struct T_ReplayEnvelope(std::rc::Rc<std::cell::RefCell<D_ReplayEnvelope>>);
impl T_ReplayEnvelope {
    pub fn new(f_response: super::Unknown, f_blocks: super::MaybeMissing<super::ReadonlyArray<super::Unknown>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ReplayEnvelope{identity: std::rc::Rc::new(()), f_response, f_blocks})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_response(&self)->super::Unknown{self.0.borrow().f_response.clone()}
    pub fn set_f_response(&self,value:super::Unknown){self.0.borrow_mut().f_response=value;}
    pub fn f_blocks(&self)->super::MaybeMissing<super::ReadonlyArray<super::Unknown>>{self.0.borrow().f_blocks.clone()}
    pub fn set_f_blocks(&self,value:super::MaybeMissing<super::ReadonlyArray<super::Unknown>>){self.0.borrow_mut().f_blocks=value;}
}

struct D_ToolSchema {
    identity: std::rc::Rc<()>,
    f_deferLoading: super::MaybeMissing<crate::wire::LiteralBool<true>>,
    f_name: crate::wire::WireText,
    f_description: crate::wire::WireText,
    f_parameters: super::Dictionary<super::Unknown>,
}
#[derive(Clone)] pub struct T_ToolSchema(std::rc::Rc<std::cell::RefCell<D_ToolSchema>>);
impl T_ToolSchema {
    pub fn new(f_deferLoading: super::MaybeMissing<crate::wire::LiteralBool<true>>, f_name: crate::wire::WireText, f_description: crate::wire::WireText, f_parameters: super::Dictionary<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolSchema{identity: std::rc::Rc::new(()), f_deferLoading, f_name, f_description, f_parameters})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_deferLoading(&self)->super::MaybeMissing<crate::wire::LiteralBool<true>>{self.0.borrow().f_deferLoading.clone()}
    pub fn set_f_deferLoading(&self,value:super::MaybeMissing<crate::wire::LiteralBool<true>>){self.0.borrow_mut().f_deferLoading=value;}
    pub fn f_name(&self)->crate::wire::WireText{self.0.borrow().f_name.clone()}
    pub fn set_f_name(&self,value:crate::wire::WireText){self.0.borrow_mut().f_name=value;}
    pub fn f_description(&self)->crate::wire::WireText{self.0.borrow().f_description.clone()}
    pub fn set_f_description(&self,value:crate::wire::WireText){self.0.borrow_mut().f_description=value;}
    pub fn f_parameters(&self)->super::Dictionary<super::Unknown>{self.0.borrow().f_parameters.clone()}
    pub fn set_f_parameters(&self,value:super::Dictionary<super::Unknown>){self.0.borrow_mut().f_parameters=value;}
}

struct B_N_ToolHistory_0 {
    identity: std::rc::Rc<()>,
    f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    f_additions: super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>,
}
#[derive(Clone)] pub struct N_ToolHistory_0(std::rc::Rc<std::cell::RefCell<B_N_ToolHistory_0>>);
impl N_ToolHistory_0 {
    pub fn new(f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId, f_additions: super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_ToolHistory_0{identity: std::rc::Rc::new(()), f_messageId, f_additions})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_messageId(&self)->crate::brands::port_brand_11ab5567af1f::T_MessageId{self.0.borrow().f_messageId.clone()}
    pub fn f_additions(&self)->super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>{self.0.borrow().f_additions.clone()}
}

struct D_ToolHistory {
    identity: std::rc::Rc<()>,
    f_tools: super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>,
    f_updates: super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::N_ToolHistory_0>,
}
#[derive(Clone)] pub struct T_ToolHistory(std::rc::Rc<std::cell::RefCell<D_ToolHistory>>);
impl T_ToolHistory {
    pub fn new(f_tools: super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>, f_updates: super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::N_ToolHistory_0>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ToolHistory{identity: std::rc::Rc::new(()), f_tools, f_updates})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_tools(&self)->super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::T_ToolSchema>{self.0.borrow().f_tools.clone()}
    pub fn f_updates(&self)->super::ReadonlyArray<crate::public_types::port_types_bc0471a62bde::N_ToolHistory_0>{self.0.borrow().f_updates.clone()}
}

