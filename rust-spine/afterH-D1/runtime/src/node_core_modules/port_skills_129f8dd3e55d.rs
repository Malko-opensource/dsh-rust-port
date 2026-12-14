#![allow(non_snake_case)]
use crate::data_values::Value;
use super::{FileUrlError, module_file_path};
use std::rc::Rc;
use url::Url;
mod literals {
#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_TMEET_SKILLS() -> Value {
    const LITERAL: D = D::Object(&[("repository", D::Text("TencentCloud/tencentmeeting-cli")),
("commit", D::Text("e631b355da2b001d24b82f453b65d96f39c59865")),
("directory", D::Text("skills/tmeet-skill")),
("exclude", D::Array(&[D::Text("skills/tmeet-skill/scripts/agent_init.py")])),
("license", D::Text("LICENSE")),
("bytes", D::Number(f64::from_bits(0x410625a800000000))),
("sha256", D::Text("9bbdf81af17a49e1610063acd2a29f274313411e64a91e028588e3feb55bb7db"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

}
pub struct Module {
    binding_ENTRY: Vec<u16>,
    binding_TMEET_SKILLS: Value,
}
#[derive(Default)]
pub struct Realm(std::collections::HashMap<Url,Result<Rc<Module>,Rc<FileUrlError>>>);
impl Realm {
    pub fn load(&mut self, module_url: &Url) -> Result<Rc<Module>,Rc<FileUrlError>> {
        self.0.entry(module_url.clone()).or_insert_with(|| {
            Ok(Rc::new(Module {
                binding_ENTRY: module_file_path(module_url, "../skills/tencent-meeting/SKILL.md")?,
                binding_TMEET_SKILLS: literals::init_TMEET_SKILLS(),
            }))
        }).clone()
    }
}
impl Module {
    pub fn get_ENTRY(&self) -> &[u16] { &self.binding_ENTRY }
    pub fn get_TMEET_SKILLS(&self) -> Value { self.binding_TMEET_SKILLS.clone() }
}
pub fn read_0_1779(module: &Module) -> &[u16] { module.get_ENTRY() }
pub fn read_1_1791(module: &Module) -> Value { module.get_TMEET_SKILLS() }
