#![allow(non_snake_case)]
use crate::data_values::Value;
use super::{FileUrlError, module_file_path};
use std::rc::Rc;
use url::Url;
mod literals {
#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_WECOM_SKILLS() -> Value {
    const LITERAL: D = D::Object(&[("repository", D::Text("WecomTeam/wecom-cli")),
("commit", D::Text("4c74ff28838d8fba267eaab5179d9d56f9ca61ae")),
("directory", D::Text("skills")),
("exclude", D::Array(&[])),
("license", D::Text("LICENSE")),
("bytes", D::Number(f64::from_bits(0x413ac63e00000000))),
("sha256", D::Text("c75045cc5297d5886c8a7ff01c993a782e50cbd4aa6f6559394b695157d52e10"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

}
pub struct Module {
    binding_ENTRY: Vec<u16>,
    binding_WECOM_SKILLS: Value,
}
#[derive(Default)]
pub struct Realm(std::collections::HashMap<Url,Result<Rc<Module>,Rc<FileUrlError>>>);
impl Realm {
    pub fn load(&mut self, module_url: &Url) -> Result<Rc<Module>,Rc<FileUrlError>> {
        self.0.entry(module_url.clone()).or_insert_with(|| {
            Ok(Rc::new(Module {
                binding_ENTRY: module_file_path(module_url, "../skills/wecom/SKILL.md")?,
                binding_WECOM_SKILLS: literals::init_WECOM_SKILLS(),
            }))
        }).clone()
    }
}
impl Module {
    pub fn get_ENTRY(&self) -> &[u16] { &self.binding_ENTRY }
    pub fn get_WECOM_SKILLS(&self) -> Value { self.binding_WECOM_SKILLS.clone() }
}
pub fn read_0_1722(module: &Module) -> &[u16] { module.get_ENTRY() }
pub fn read_1_1734(module: &Module) -> Value { module.get_WECOM_SKILLS() }
