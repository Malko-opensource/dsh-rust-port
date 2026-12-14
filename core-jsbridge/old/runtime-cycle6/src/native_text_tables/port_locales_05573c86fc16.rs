#![allow(non_snake_case, unused_variables)]
use super::support::*;
use crate::wire::WireText;
pub struct Module {
    v_en: Table,
    v_zh: Table,
    v_ja: Table,
    v_es: Table,
    v_fr: Table,
    v_de: Table,
    v_ru: Table,
    v_pt: Table,
}
impl Default for Module {
    fn default() -> Self {
        let v_en = Table::default();
        v_en.set(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], Value::Formatter(Formatter::new(|_, args| {
            let mut text = Vec::new();
            text.extend_from_slice(&[65, 108, 108, 111, 119, 32, 116, 104, 105, 115, 32, 111, 112, 101, 114, 97, 116, 105, 111, 110, 32, 119, 105, 116, 104, 32]);
            text.extend_from_slice(args.get(0).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            text.extend_from_slice(&[32, 112, 101, 114, 109, 105, 115, 115, 105, 111, 110, 115, 58, 32]);
            text.extend_from_slice(args.get(1).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            Ok(Value::Text(WireText(text)))
        })));
        let v_zh = Table::default();
        v_zh.set(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], Value::Formatter(Formatter::new(|_, args| {
            let mut text = Vec::new();
            text.extend_from_slice(&[20801, 35768, 26412, 27425, 25805, 20316, 20351, 29992, 32]);
            text.extend_from_slice(args.get(0).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            text.extend_from_slice(&[32, 26435, 38480, 65306]);
            text.extend_from_slice(args.get(1).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            Ok(Value::Text(WireText(text)))
        })));
        let v_ja = Table::default();
        v_ja.set(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], Value::Formatter(Formatter::new(|_, args| {
            let mut text = Vec::new();
            text.extend_from_slice(args.get(0).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            text.extend_from_slice(&[32, 27177, 38480, 12391, 12371, 12398, 25805, 20316, 12434, 35377, 21487, 12375, 12414, 12377, 65306]);
            text.extend_from_slice(args.get(1).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            Ok(Value::Text(WireText(text)))
        })));
        let v_es = Table::default();
        v_es.set(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], Value::Formatter(Formatter::new(|_, args| {
            let mut text = Vec::new();
            text.extend_from_slice(&[80, 101, 114, 109, 105, 116, 105, 114, 32, 101, 115, 116, 97, 32, 111, 112, 101, 114, 97, 99, 105, 243, 110, 32, 99, 111, 110, 32, 112, 101, 114, 109, 105, 115, 111, 115, 32]);
            text.extend_from_slice(args.get(0).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            text.extend_from_slice(&[58, 32]);
            text.extend_from_slice(args.get(1).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            Ok(Value::Text(WireText(text)))
        })));
        let v_fr = Table::default();
        v_fr.set(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], Value::Formatter(Formatter::new(|_, args| {
            let mut text = Vec::new();
            text.extend_from_slice(&[65, 117, 116, 111, 114, 105, 115, 101, 114, 32, 99, 101, 116, 116, 101, 32, 111, 112, 233, 114, 97, 116, 105, 111, 110, 32, 97, 118, 101, 99, 32, 108, 101, 115, 32, 112, 101, 114, 109, 105, 115, 115, 105, 111, 110, 115, 32]);
            text.extend_from_slice(args.get(0).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            text.extend_from_slice(&[32, 58, 32]);
            text.extend_from_slice(args.get(1).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            Ok(Value::Text(WireText(text)))
        })));
        let v_de = Table::default();
        v_de.set(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], Value::Formatter(Formatter::new(|_, args| {
            let mut text = Vec::new();
            text.extend_from_slice(&[68, 105, 101, 115, 101, 110, 32, 86, 111, 114, 103, 97, 110, 103, 32, 109, 105, 116, 32]);
            text.extend_from_slice(args.get(0).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            text.extend_from_slice(&[45, 66, 101, 114, 101, 99, 104, 116, 105, 103, 117, 110, 103, 101, 110, 32, 122, 117, 108, 97, 115, 115, 101, 110, 58, 32]);
            text.extend_from_slice(args.get(1).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            Ok(Value::Text(WireText(text)))
        })));
        let v_ru = Table::default();
        v_ru.set(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], Value::Formatter(Formatter::new(|_, args| {
            let mut text = Vec::new();
            text.extend_from_slice(&[1056, 1072, 1079, 1088, 1077, 1096, 1080, 1090, 1100, 32, 1101, 1090, 1091, 32, 1086, 1087, 1077, 1088, 1072, 1094, 1080, 1102, 32, 1089, 32, 1087, 1088, 1072, 1074, 1072, 1084, 1080, 32]);
            text.extend_from_slice(args.get(0).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            text.extend_from_slice(&[58, 32]);
            text.extend_from_slice(args.get(1).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            Ok(Value::Text(WireText(text)))
        })));
        let v_pt = Table::default();
        v_pt.set(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], Value::Formatter(Formatter::new(|_, args| {
            let mut text = Vec::new();
            text.extend_from_slice(&[80, 101, 114, 109, 105, 116, 105, 114, 32, 101, 115, 116, 97, 32, 111, 112, 101, 114, 97, 231, 227, 111, 32, 99, 111, 109, 32, 112, 101, 114, 109, 105, 115, 115, 245, 101, 115, 32]);
            text.extend_from_slice(args.get(0).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            text.extend_from_slice(&[58, 32]);
            text.extend_from_slice(args.get(1).copied().unwrap_or(&[117, 110, 100, 101, 102, 105, 110, 101, 100]));
            Ok(Value::Text(WireText(text)))
        })));
        Self { v_en, v_zh, v_ja, v_es, v_fr, v_de, v_ru, v_pt }
    }
}
impl Module {
    pub fn C_en(&self) -> Table { self.v_en.clone() }
    pub fn C_zh(&self) -> Table { self.v_zh.clone() }
    pub fn C_ja(&self) -> Table { self.v_ja.clone() }
    pub fn C_es(&self) -> Table { self.v_es.clone() }
    pub fn C_fr(&self) -> Table { self.v_fr.clone() }
    pub fn C_de(&self) -> Table { self.v_de.clone() }
    pub fn C_ru(&self) -> Table { self.v_ru.clone() }
    pub fn C_pt(&self) -> Table { self.v_pt.clone() }
    pub fn f_escalationDisplayReason(&self, a_mode: &[u16], a_justification: &[u16]) -> Result<Table> {
        let out = Table::default();
        out.set(&[101, 110], self.v_en.call(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], &[a_mode, a_justification], &[101, 110, 46, 101, 115, 99, 97, 108, 97, 116, 105, 111, 110])?);
        out.set(&[122, 104], self.v_zh.call(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], &[a_mode, a_justification], &[122, 104, 46, 101, 115, 99, 97, 108, 97, 116, 105, 111, 110])?);
        out.set(&[106, 97], self.v_ja.call(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], &[a_mode, a_justification], &[106, 97, 46, 101, 115, 99, 97, 108, 97, 116, 105, 111, 110])?);
        out.set(&[101, 115], self.v_es.call(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], &[a_mode, a_justification], &[101, 115, 46, 101, 115, 99, 97, 108, 97, 116, 105, 111, 110])?);
        out.set(&[102, 114], self.v_fr.call(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], &[a_mode, a_justification], &[102, 114, 46, 101, 115, 99, 97, 108, 97, 116, 105, 111, 110])?);
        out.set(&[100, 101], self.v_de.call(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], &[a_mode, a_justification], &[100, 101, 46, 101, 115, 99, 97, 108, 97, 116, 105, 111, 110])?);
        out.set(&[114, 117], self.v_ru.call(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], &[a_mode, a_justification], &[114, 117, 46, 101, 115, 99, 97, 108, 97, 116, 105, 111, 110])?);
        out.set(&[112, 116], self.v_pt.call(&[101, 115, 99, 97, 108, 97, 116, 105, 111, 110], &[a_mode, a_justification], &[112, 116, 46, 101, 115, 99, 97, 108, 97, 116, 105, 111, 110])?);
        Ok(out)
    }
}
