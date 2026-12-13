#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_METRIC_DECLARATIONS() -> Value {
    const LITERAL: D = D::Object(&[("github_stars", D::Object(&[("title", D::Object(&[("en", D::Text("GitHub stars")),
("zh", D::Text("GitHub 星标数"))])),
("order", D::Text("desc"))])),
("npm_weekly_downloads", D::Object(&[("title", D::Object(&[("en", D::Text("npm weekly downloads")),
("zh", D::Text("npm 周下载量"))])),
("order", D::Text("desc"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
