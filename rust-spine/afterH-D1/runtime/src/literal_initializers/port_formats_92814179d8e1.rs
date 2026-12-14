#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FAMILIES() -> Value {
    const LITERAL: D = D::Object(&[("doc", D::Text("text")),
("docx", D::Text("text")),
("odt", D::Text("text")),
("xls", D::Text("spreadsheet")),
("xlsx", D::Text("spreadsheet")),
("ods", D::Text("spreadsheet")),
("ppt", D::Text("presentation")),
("pptx", D::Text("presentation")),
("odp", D::Text("presentation")),
("pdf", D::Text("pdf"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_CONVERSION_OUTPUTS() -> Value {
    const LITERAL: D = D::Object(&[("text", D::Array(&[D::Text("pdf"),
D::Text("docx"),
D::Text("odt"),
D::Text("txt")])),
("spreadsheet", D::Array(&[D::Text("pdf"),
D::Text("xlsx"),
D::Text("ods"),
D::Text("csv")])),
("presentation", D::Array(&[D::Text("pdf"),
D::Text("pptx"),
D::Text("odp")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_OUTPUT_FORMATS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("pdf"),
D::Text("docx"),
D::Text("odt"),
D::Text("txt"),
D::Text("xlsx"),
D::Text("ods"),
D::Text("csv"),
D::Text("pptx"),
D::Text("odp")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_RECALCULATION_FORMATS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("xlsx"),
D::Text("ods")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
